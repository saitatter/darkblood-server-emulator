// SPDX-License-Identifier: AGPL-3.0-only
//! ProudNet P2P relay listener (`:9401`): group membership, P2P key exchange, and forwarding.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};

use darkblood_protocol::jser::varuint;
use darkblood_protocol::proudnet::{
    FAST_KEY_BITS, ProtocolError, SQUARE_UID_MASK, blob, read_scalar, scalar,
};
use parking_lot::Mutex;
use rand::RngCore;

use crate::state::{ServerState, SessionHandle};

pub const RMI_JOIN_GROUP: u16 = 1001;
pub const RMI_LEAVE_GROUP: u16 = 1002;
pub const RMI_JOIN_GROUP_ACK: u16 = 3001;
pub const P2P_GROUP_MEMBER_JOIN: u16 = 0xf619;
pub const P2P_GROUP_MEMBER_LEAVE: u16 = 0xf61e;

pub const RELIABLE_RELAY1: u8 = 0x15;
pub const RELIABLE_RELAY2: u8 = 0x19;
pub const UNRELIABLE_RELAY1: u8 = 0x16;
pub const UNRELIABLE_RELAY2: u8 = 0x1a;

const RELAY_GROUP_HOST_ID_BASE: u32 = 0x10000;

pub type GroupKey = (u32, i64, i64);

#[derive(Clone)]
struct RelayMember {
    host_id: u32,
    char_id: i64,
    handle: SessionHandle,
}

struct RelayGroup {
    host_id: u32,
    members: HashMap<u32, RelayMember>,
}

/// Manages relay groups and peer-to-peer packet forwarding.
pub struct RelayGroups {
    groups: Mutex<HashMap<GroupKey, RelayGroup>>,
    memberships: Mutex<HashMap<u32, (GroupKey, i64)>>,
    next_group_id: AtomicU32,
}

impl Default for RelayGroups {
    fn default() -> Self {
        Self::new()
    }
}

impl RelayGroups {
    pub fn new() -> Self {
        Self {
            groups: Mutex::new(HashMap::new()),
            memberships: Mutex::new(HashMap::new()),
            next_group_id: AtomicU32::new(RELAY_GROUP_HOST_ID_BASE),
        }
    }

    pub fn handle_rmi(
        &self,
        state: &Arc<ServerState>,
        handle: &SessionHandle,
        rmi_id: u16,
        args: &[u8],
    ) -> Result<(), ProtocolError> {
        if args.len() != 28 {
            return Err(ProtocolError::InvalidFrameLength(args.len() as i64));
        }
        let kind = u32::from_le_bytes(args[0..4].try_into().expect("4"));
        let mut scope_uid = i64::from_le_bytes(args[4..12].try_into().expect("8"));
        let layer_uid = i64::from_le_bytes(args[12..20].try_into().expect("8"));
        let char_id = i64::from_le_bytes(args[20..28].try_into().expect("8"));
        if char_id <= 0 {
            return Err(ProtocolError::InvalidFrameLength(char_id));
        }

        if kind == 0 && scope_uid == -1 {
            scope_uid = state.square_id_for_char(char_id);
        } else if kind == 0 {
            scope_uid &= SQUARE_UID_MASK as i64;
        }
        let key = (kind, scope_uid, layer_uid);

        match rmi_id {
            RMI_JOIN_GROUP => self.join(handle, char_id, key),
            RMI_LEAVE_GROUP => {
                let current = self.memberships.lock().get(&handle.host_id).copied();
                if current == Some((key, char_id)) {
                    self.leave(handle.host_id)
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn join(&self, handle: &SessionHandle, char_id: i64, key: GroupKey) {
        let prev = self.memberships.lock().get(&handle.host_id).cloned();
        let newcomer = prev != Some((key, char_id));
        if newcomer {
            self.leave(handle.host_id);
        }

        let mut groups = self.groups.lock();
        let group = groups.entry(key).or_insert_with(|| RelayGroup {
            host_id: self.next_group_id.fetch_add(1, Ordering::Relaxed),
            members: HashMap::new(),
        });

        if newcomer {
            let mut rng = rand::thread_rng();
            for other in group.members.values() {
                let mut aes_key = [0u8; 16];
                let mut fast_key = vec![0u8; (FAST_KEY_BITS / 8) as usize];
                rng.fill_bytes(&mut aes_key);
                rng.fill_bytes(&mut fast_key);
                handle.send_payload(&p2p_member_join(
                    group.host_id,
                    other.host_id,
                    &aes_key,
                    &fast_key,
                ));
                other.handle.send_payload(&p2p_member_join(
                    group.host_id,
                    handle.host_id,
                    &aes_key,
                    &fast_key,
                ));
            }
            group.members.insert(
                handle.host_id,
                RelayMember {
                    host_id: handle.host_id,
                    char_id,
                    handle: handle.clone(),
                },
            );
            self.memberships
                .lock()
                .insert(handle.host_id, (key, char_id));
        }

        let mut roster: Vec<(u64, u32)> = group
            .members
            .values()
            .map(|m| (m.char_id as u64, m.host_id))
            .collect();
        roster.sort_unstable();
        let ack = join_group_ack(group.host_id, &roster);
        for member in group.members.values() {
            if member.host_id == handle.host_id || newcomer {
                member.handle.send_payload(&ack);
            }
        }
    }

    pub fn leave(&self, host_id: u32) {
        let Some((key, _)) = self.memberships.lock().remove(&host_id) else {
            return;
        };
        let mut groups = self.groups.lock();
        let Some(group) = groups.get_mut(&key) else {
            return;
        };
        let departing = group.members.remove(&host_id);
        let group_host_id = group.host_id;
        for other in group.members.values() {
            other
                .handle
                .send_payload(&p2p_member_leave(group_host_id, host_id));
            if let Some(ref dep) = departing {
                dep.handle
                    .send_payload(&p2p_member_leave(group_host_id, other.host_id));
            }
        }
        if group.members.is_empty() {
            groups.remove(&key);
        }
    }

    /// Forward `0x15` (ReliableRelay1 -> `0x19`) or `0x16` (UnreliableRelay1 -> `0x1A`) within the sender's group.
    pub fn forward(&self, sender_host_id: u32, payload: &[u8]) {
        let Some((key, _)) = self.memberships.lock().get(&sender_host_id).cloned() else {
            return;
        };
        let groups = self.groups.lock();
        let Some(group) = groups.get(&key) else {
            return;
        };
        if payload.is_empty() {
            return;
        }
        match payload[0] {
            RELIABLE_RELAY1 => {
                // scalar count, per dest {i32 host_id, u32 frame_num}, scalar len + bytes
                let Ok(Some((count, mut off))) = read_scalar(payload, 1) else {
                    return;
                };
                if count <= 0 || count > 256 {
                    return;
                }
                let mut dests = Vec::with_capacity(count as usize);
                for _ in 0..count {
                    if off + 8 > payload.len() {
                        return;
                    }
                    let dst = u32::from_le_bytes(payload[off..off + 4].try_into().expect("4"));
                    let frame_no =
                        u32::from_le_bytes(payload[off + 4..off + 8].try_into().expect("4"));
                    off += 8;
                    dests.push((dst, frame_no));
                }
                let Ok(Some((body_len, body_start))) = read_scalar(payload, off) else {
                    return;
                };
                if body_len < 0 || body_start + body_len as usize > payload.len() {
                    return;
                }
                let body = &payload[body_start..body_start + body_len as usize];
                for (dst, frame_no) in dests {
                    if let Some(target) = group.members.get(&dst) {
                        let mut out = Vec::with_capacity(1 + 4 + 4 + 5 + body.len());
                        out.push(RELIABLE_RELAY2);
                        out.extend_from_slice(&sender_host_id.to_le_bytes());
                        out.extend_from_slice(&frame_no.to_le_bytes());
                        out.extend_from_slice(&blob(body));
                        target.handle.send_payload(&out);
                    }
                }
            }
            UNRELIABLE_RELAY1 => {
                // u8 priority, scalar unique_id, scalar count, i32 dests..., blob body
                if payload.len() < 2 {
                    return;
                }
                let Ok(Some((_unique_id, off))) = read_scalar(payload, 2) else {
                    return;
                };
                let Ok(Some((count, mut off))) = read_scalar(payload, off) else {
                    return;
                };
                if count <= 0 || count > 256 {
                    return;
                }
                let mut dests = Vec::with_capacity(count as usize);
                for _ in 0..count {
                    if off + 4 > payload.len() {
                        return;
                    }
                    let dst = u32::from_le_bytes(payload[off..off + 4].try_into().expect("4"));
                    off += 4;
                    dests.push(dst);
                }
                let Ok(Some((body_len, body_start))) = read_scalar(payload, off) else {
                    return;
                };
                if body_len < 0 || body_start + body_len as usize > payload.len() {
                    return;
                }
                let body = &payload[body_start..body_start + body_len as usize];
                let mut out = Vec::with_capacity(1 + 4 + 5 + body.len());
                out.push(UNRELIABLE_RELAY2);
                out.extend_from_slice(&sender_host_id.to_le_bytes());
                out.extend_from_slice(&blob(body));
                for dst in dests {
                    if let Some(target) = group.members.get(&dst) {
                        target.handle.send_payload(&out);
                    }
                }
            }
            _ => {}
        }
    }
}

pub fn join_group_ack(group_host_id: u32, members: &[(u64, u32)]) -> Vec<u8> {
    let mut body = Vec::with_capacity(1 + 5 + members.len() * 12);
    body.push(0x10);
    body.extend_from_slice(&varuint(members.len() as u32));
    for &(char_uid, host_id) in members {
        body.extend_from_slice(&char_uid.to_le_bytes());
        body.extend_from_slice(&host_id.to_le_bytes());
    }
    let mut out = Vec::with_capacity(1 + 2 + 4 + 5 + body.len());
    out.push(0x01);
    out.extend_from_slice(&RMI_JOIN_GROUP_ACK.to_le_bytes());
    out.extend_from_slice(&group_host_id.to_le_bytes());
    out.extend_from_slice(&scalar(body.len() as i64));
    out.extend_from_slice(&body);
    out
}

pub fn p2p_member_join(
    group_host_id: u32,
    member_host_id: u32,
    aes_key: &[u8],
    fast_key: &[u8],
) -> Vec<u8> {
    let mut out = Vec::with_capacity(128);
    out.push(0x01);
    out.extend_from_slice(&P2P_GROUP_MEMBER_JOIN.to_le_bytes());
    out.extend_from_slice(&(group_host_id as i32).to_le_bytes());
    out.extend_from_slice(&(member_host_id as i32).to_le_bytes());
    out.extend_from_slice(&blob(&[]));
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&blob(aes_key));
    out.extend_from_slice(&blob(fast_key));
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&[0u8; 16]);
    out.push(0u8);
    out.extend_from_slice(&0u32.to_le_bytes());
    out
}

pub fn p2p_member_leave(group_host_id: u32, member_host_id: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity(11);
    out.push(0x01);
    out.extend_from_slice(&P2P_GROUP_MEMBER_LEAVE.to_le_bytes());
    out.extend_from_slice(&(group_host_id as i32).to_le_bytes());
    out.extend_from_slice(&(member_host_id as i32).to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::mpsc::unbounded_channel;

    #[test]
    fn town_relay_replaces_character_on_same_connection_and_isolates_layers() {
        let relay = RelayGroups::new();
        let (tx, mut rx) = unbounded_channel();
        let first = SessionHandle { host_id: 10, tx };
        let (tx, mut other) = unbounded_channel();
        let second = SessionHandle { host_id: 11, tx };
        let town = (0, 1, 1);
        relay.join(&first, 100, town);
        relay.join(&second, 101, town);
        relay.join(&first, 102, town);
        assert_eq!(relay.groups.lock()[&town].members[&10].char_id, 102);
        while rx.try_recv().is_ok() {}
        while other.try_recv().is_ok() {}
        let mut payload = vec![UNRELIABLE_RELAY1, 0];
        payload.extend(scalar(1));
        payload.extend(scalar(1));
        payload.extend(11u32.to_le_bytes());
        payload.extend(blob(b"movement"));
        relay.forward(10, &payload);
        assert!(other.try_recv().unwrap().ends_with(b"movement"));
        assert!(rx.try_recv().is_err());
        relay.join(&second, 101, (0, 1, 2));
        while other.try_recv().is_ok() {}
        relay.forward(10, &payload);
        assert!(other.try_recv().is_err());
    }
}
