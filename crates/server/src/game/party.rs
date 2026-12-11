// SPDX-License-Identifier: AGPL-3.0-only
//! Player parties, rosters and invitations (`PartyManager`, one per server).

use std::collections::{HashMap, HashSet};

use darkblood_protocol::results;

/// Active member of a party.
#[derive(Clone, Debug)]
pub struct PartyMember {
    pub char_id: i64,
    pub char_name: String,
    pub char_class: u8,
    pub level: u16,
    pub is_leader: bool,
}

/// Co-op party of up to `max_members` characters (members in join order).
#[derive(Clone, Debug)]
pub struct Party {
    pub party_id: i64,
    pub leader_id: i64,
    pub members: Vec<PartyMember>,
    pub pending_invites: HashSet<i64>,
    pub max_members: usize,
    /// `5099` looting mode chosen by the leader.
    pub looting_mode: u8,
}

impl Party {
    pub fn is_full(&self) -> bool {
        self.members.len() >= self.max_members
    }

    pub fn member_ids(&self) -> Vec<i64> {
        self.members.iter().map(|m| m.char_id).collect()
    }

    pub fn has_member(&self, char_id: i64) -> bool {
        self.members.iter().any(|m| m.char_id == char_id)
    }
}

/// Identity of a character joining or creating a party.
#[derive(Clone, Debug, Default)]
pub struct MemberInfo {
    pub name: String,
    pub char_class: u8,
    pub level: u16,
}

#[derive(Debug)]
pub struct PartyManager {
    pub parties: HashMap<i64, Party>,
    pub player_party: HashMap<i64, i64>,
    next_party_id: i64,
}

impl Default for PartyManager {
    fn default() -> Self {
        Self {
            parties: HashMap::new(),
            player_party: HashMap::new(),
            next_party_id: 1,
        }
    }
}

impl PartyManager {
    /// Create a party led by `leader_id` (leaving any previous one).
    pub fn create_party(&mut self, leader_id: i64, info: &MemberInfo) -> i64 {
        self.leave_party(leader_id);
        let party_id = self.next_party_id;
        self.next_party_id += 1;
        self.parties.insert(
            party_id,
            Party {
                party_id,
                leader_id,
                members: vec![PartyMember {
                    char_id: leader_id,
                    char_name: info.name.clone(),
                    char_class: info.char_class,
                    level: info.level,
                    is_leader: true,
                }],
                pending_invites: HashSet::new(),
                max_members: 4,
                looting_mode: 0,
            },
        );
        self.player_party.insert(leader_id, party_id);
        party_id
    }

    pub fn get_player_party(&self, char_id: i64) -> Option<&Party> {
        self.player_party
            .get(&char_id)
            .and_then(|pid| self.parties.get(pid))
    }

    pub fn get_player_party_mut(&mut self, char_id: i64) -> Option<&mut Party> {
        let pid = *self.player_party.get(&char_id)?;
        self.parties.get_mut(&pid)
    }

    /// Invite `target_id` to the inviter's party; returns `(JERI result, party id)`.
    pub fn invite_player(
        &mut self,
        inviter_id: i64,
        target_id: i64,
        inviter: &MemberInfo,
    ) -> (i32, Option<i64>) {
        if target_id == 0 || target_id == inviter_id {
            return (results::NO_EXIST_CHAR, None);
        }
        if let Some(existing) = self.get_player_party(target_id) {
            // A one-member party is only an unaccepted outgoing invite: dissolve it.
            if existing.members.len() <= 1 {
                self.leave_party(target_id);
            } else {
                return (results::ALREADY_JOIN_CHAR, None);
            }
        }
        let party_id = match self.get_player_party(inviter_id) {
            None => self.create_party(inviter_id, inviter),
            Some(p) if p.leader_id != inviter_id => {
                return (results::INVALID_STATE, Some(p.party_id));
            }
            Some(p) if p.is_full() => return (results::JOIN_FAIL_ROOM_FULL, Some(p.party_id)),
            Some(p) => p.party_id,
        };
        if let Some(p) = self.parties.get_mut(&party_id) {
            p.pending_invites.insert(target_id);
        }
        (0, Some(party_id))
    }

    /// Consume a pending invitation: `0` ok, `1` no party, `2` full, `3` no usable invitation.
    pub fn accept_invite(&mut self, target_id: i64, party_id: i64, info: &MemberInfo) -> i32 {
        let Some(party) = self.parties.get(&party_id) else {
            return 1;
        };
        if target_id <= 0 || !party.pending_invites.contains(&target_id) {
            return 3;
        }
        if let Some(existing) = self.get_player_party(target_id) {
            if existing.members.len() <= 1 && existing.party_id != party_id {
                self.leave_party(target_id);
            } else {
                return 3;
            }
        }
        let Some(party) = self.parties.get_mut(&party_id) else {
            return 1;
        };
        if party.is_full() {
            party.pending_invites.remove(&target_id);
            return 2;
        }
        party.pending_invites.remove(&target_id);
        party.members.push(PartyMember {
            char_id: target_id,
            char_name: if info.name.is_empty() {
                format!("Player_{target_id}")
            } else {
                info.name.clone()
            },
            char_class: info.char_class,
            level: info.level,
            is_leader: false,
        });
        self.player_party.insert(target_id, party_id);
        0
    }

    /// Leave the current party; a departing leader promotes the next member.
    /// Returns `(result, remaining party id)` (`1` when not in a party).
    pub fn leave_party(&mut self, char_id: i64) -> (i32, Option<i64>) {
        let Some(party_id) = self.player_party.remove(&char_id) else {
            return (1, None);
        };
        let Some(party) = self.parties.get_mut(&party_id) else {
            return (1, None);
        };
        party.members.retain(|m| m.char_id != char_id);
        if party.members.is_empty() {
            self.parties.remove(&party_id);
            return (0, None);
        }
        if party.leader_id == char_id {
            party.leader_id = party.members[0].char_id;
            party.members[0].is_leader = true;
        }
        (0, Some(party_id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(name: &str) -> MemberInfo {
        MemberInfo {
            name: name.into(),
            char_class: 0,
            level: 1,
        }
    }

    #[test]
    fn invite_accept_and_leader_promotion() {
        let mut pm = PartyManager::default();
        assert_eq!(pm.invite_player(1, 1, &info("A")).0, results::NO_EXIST_CHAR);
        let (r, pid) = pm.invite_player(1, 2, &info("A"));
        assert_eq!(r, 0);
        let pid = pid.unwrap();
        assert_eq!(pm.accept_invite(3, pid, &info("C")), 3, "no invitation");
        assert_eq!(pm.accept_invite(2, pid, &info("B")), 0);
        assert_eq!(pm.invite_player(2, 3, &info("B")).0, results::INVALID_STATE);
        assert_eq!(
            pm.invite_player(4, 2, &info("D")).0,
            results::ALREADY_JOIN_CHAR
        );
        assert_eq!(pm.leave_party(1), (0, Some(pid)));
        assert_eq!(pm.get_player_party(2).unwrap().leader_id, 2);
        assert_eq!(pm.leave_party(2), (0, None));
        assert!(pm.parties.is_empty());
    }

    #[test]
    fn full_party_refuses_and_drops_invite() {
        let mut pm = PartyManager::default();
        let pid = pm.invite_player(1, 2, &info("A")).1.unwrap();
        for t in 2..=4 {
            pm.invite_player(1, t, &info("A"));
            assert_eq!(pm.accept_invite(t, pid, &info("X")), 0);
        }
        assert_eq!(
            pm.invite_player(1, 5, &info("A")).0,
            results::JOIN_FAIL_ROOM_FULL
        );
    }
}
