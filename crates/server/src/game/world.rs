// SPDX-License-Identifier: AGPL-3.0-only
//! World presence of the connected players: town spawns, layer changes and departures.

use darkblood_database::CharacterRecord;
use darkblood_protocol::messages::lobby::{JoinLayerNot, LeaveLayerNot};

use super::character::{page_char_temp, update_char_info_not};
use crate::state::{OnlinePlayer, ServerState};
use crate::transport::GameSession;

/// Register the session's character in channel `sess.square_id` on its stored town layer.
/// A previous registration of the same character is replaced (party membership is kept).
pub fn register_player(
    state: &ServerState,
    sess: &GameSession,
    ch: &CharacterRecord,
    loading: bool,
) -> OnlinePlayer {
    let player = OnlinePlayer {
        char_id: ch.id,
        account: sess.account_name().to_owned(),
        name: ch.name.clone(),
        char_class: ch.char_class,
        level: ch.level,
        square_id: sess.square_id,
        layer_id: ch.join_layer_net_id,
        x: 0.0,
        y: 0.0,
        z: 0.0,
        loading,
        client_port: sess.client_port,
        handle: sess.handle.clone(),
    };
    state.online.write().insert(ch.id, player.clone());
    player
}

/// The session's own registration, if it still owns one.
pub fn session_player(state: &ServerState, sess: &GameSession) -> Option<OnlinePlayer> {
    let char_id = sess.char_id?;
    state
        .online_player(char_id)
        .filter(|p| p.handle.host_id == sess.handle.host_id)
}

fn spawn_records(state: &ServerState, player: &OnlinePlayer) -> Option<(Vec<u8>, Vec<u8>)> {
    let ch = state.db.get_character(player.char_id).ok().flatten()?;
    let join = JoinLayerNot {
        players: vec![page_char_temp(
            state,
            &ch,
            player.square_id,
            (player.x, player.y, player.z),
        )],
        duels: Vec::new(),
    };
    let info = update_char_info_not(state, &ch, player.layer_id);
    Some((join.to_bytes(), info.to_bytes()))
}

/// `5027 JoinLayerNot` + `5096 UpdateCharInfoNot` both ways between `player` and its layer.
/// Nothing is sent while the player is still loading (see [`player_ready`]).
pub fn broadcast_player_spawn(state: &ServerState, player: &OnlinePlayer) {
    if player.loading {
        return;
    }
    if let Some((join, info)) = spawn_records(state, player) {
        let layer = Some(player.layer_id);
        let exclude = Some(player.char_id);
        state.broadcast_square(
            player.square_id,
            layer,
            JoinLayerNot::OPCODE,
            &join,
            exclude,
        );
        state.broadcast_square(
            player.square_id,
            layer,
            darkblood_protocol::messages::system::UpdateCharInfoNot::OPCODE,
            &info,
            exclude,
        );
    }
    send_existing_players(state, player);
}

/// The players already on the newcomer's layer, in one `5027` followed by one `5096` each.
pub fn send_existing_players(state: &ServerState, player: &OnlinePlayer) {
    if player.loading {
        return;
    }
    let mut temps = Vec::new();
    let mut infos = Vec::new();
    for other in state.players_in_square(player.square_id, Some(player.layer_id)) {
        if other.char_id == player.char_id || other.loading {
            continue;
        }
        let Some(ch) = state.db.get_character(other.char_id).ok().flatten() else {
            continue;
        };
        temps.push(page_char_temp(
            state,
            &ch,
            other.square_id,
            (other.x, other.y, other.z),
        ));
        infos.push(update_char_info_not(state, &ch, other.layer_id));
    }
    if temps.is_empty() {
        return;
    }
    player.handle.send(&JoinLayerNot {
        players: temps,
        duels: Vec::new(),
    });
    for info in &infos {
        player.handle.send(info);
    }
}

/// The client finished loading town (`2131`, fallback `5124`): announce it both ways once.
pub fn player_ready(state: &ServerState, sess: &GameSession) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let ready = {
        let mut online = state.online.write();
        match online.get_mut(&char_id) {
            Some(p) if p.handle.host_id == sess.handle.host_id && p.loading => {
                p.loading = false;
                Some(p.clone())
            }
            _ => None,
        }
    };
    if let Some(player) = ready {
        broadcast_player_spawn(state, &player);
    }
}

/// Move the session's player to `layer_id`; returns `(player, previous layer)`.
pub fn change_layer(
    state: &ServerState,
    sess: &GameSession,
    layer_id: u64,
) -> Option<(OnlinePlayer, u64)> {
    let char_id = sess.char_id?;
    let mut online = state.online.write();
    let p = online.get_mut(&char_id)?;
    if p.handle.host_id != sess.handle.host_id {
        return None;
    }
    let previous = p.layer_id;
    p.layer_id = layer_id;
    Some((p.clone(), previous))
}

/// `5039 LeaveLayerNot` to the players of `layer_id`.
pub fn broadcast_layer_leave(state: &ServerState, player: &OnlinePlayer, layer_id: u64) {
    state.broadcast_square_msg(
        player.square_id,
        Some(layer_id),
        &LeaveLayerNot {
            result: 0,
            char_uid: player.char_id,
        },
        Some(player.char_id),
    );
}

/// Remove the session's registration (leaving its party) and announce the departure once.
pub fn remove_session_player(state: &ServerState, sess: &GameSession) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let player = {
        let mut online = state.online.write();
        match online.get(&char_id) {
            Some(p) if p.handle.host_id == sess.handle.host_id => online.remove(&char_id),
            _ => None,
        }
    };
    let Some(player) = player else {
        return;
    };
    state.parties.lock().leave_party(char_id);
    crate::handlers::commerce::cancel_world_trade(state, char_id, true);
    crate::handlers::guild::send_guild_departure(state, char_id);
    broadcast_layer_leave(state, &player, player.layer_id);
}
