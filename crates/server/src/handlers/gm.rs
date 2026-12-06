// SPDX-License-Identifier: AGPL-3.0-only
//! GM command processor shared by the TCP GM bridge (`:9402`) and in-game `/gm` chat.

use std::sync::Arc;

use darkblood_database::ItemRecord;
use darkblood_protocol::messages::inventory::DragItemAck;
use darkblood_protocol::messages::system::ChangeExpNot;
use darkblood_protocol::types::UPDATE_OWNER;

use crate::state::ServerState;

/// Execute a GM command against `target_name` (or the sole online player if empty).
pub fn execute_gm_command(
    state: &Arc<ServerState>,
    target_name: &str,
    cmd: &str,
) -> (bool, String) {
    let tokens: Vec<&str> = cmd.split_whitespace().collect();
    if tokens.is_empty() {
        return (false, "Empty GM command".to_owned());
    }

    let resolved_name = if !target_name.is_empty() {
        target_name.to_owned()
    } else {
        let online = state.online.read();
        if let Some(p) = online.values().next() {
            p.name.clone()
        } else {
            return (false, "No online character targeted".to_owned());
        }
    };

    let Some(mut ch) = state
        .db
        .find_character_by_name(&resolved_name)
        .ok()
        .flatten()
    else {
        return (false, format!("Character not found: {resolved_name}"));
    };

    match tokens[0].to_ascii_lowercase().as_str() {
        "gold" | "ar" => {
            let amount: i64 = tokens.get(1).and_then(|s| s.parse().ok()).unwrap_or(10_000);
            ch.gold = (ch.gold + amount).max(0);
            let _ = state.db.save_character(&ch);
            (true, format!("{} now has {} AR", ch.name, ch.gold))
        }
        "exp" => {
            let amount: i64 = tokens.get(1).and_then(|s| s.parse().ok()).unwrap_or(1000);
            ch.exp = (ch.exp + amount).max(0);
            let (lv, _, _, _) = state
                .game_data
                .character
                .level_for_exp(ch.char_class, ch.exp);
            ch.level = lv;
            let _ = state.db.save_character(&ch);
            let not = ChangeExpNot {
                exp_total: ch.exp as i32,
                basic_exp: amount as i32,
                total_gain_exp: amount as i32,
                ..Default::default()
            };
            state.send_to_char(ch.id, ChangeExpNot::OPCODE, &not.to_bytes());
            (
                true,
                format!(
                    "{} gained {} EXP (Lv {}, total {})",
                    ch.name, amount, ch.level, ch.exp
                ),
            )
        }
        "level" | "lv" => {
            let lv: u16 = tokens
                .get(1)
                .and_then(|s| s.parse().ok())
                .unwrap_or(ch.level + 1);
            ch.level = lv.clamp(1, 60);
            let _ = state.db.save_character(&ch);
            (true, format!("{} set to Lv {}", ch.name, ch.level))
        }
        "item" | "give" => {
            let Some(code) = tokens.get(1) else {
                return (false, "Usage: item <item_code> [count]".to_owned());
            };
            let count: u16 = tokens.get(2).and_then(|s| s.parse().ok()).unwrap_or(1);
            let slot = (0u8..24)
                .find(|&s| !ch.items.iter().any(|i| i.container == 3 && i.slot == s))
                .unwrap_or(0);
            let uid = ch.alloc_item_uid();
            let rec = ItemRecord {
                uid,
                code: (*code).to_owned(),
                container: 3,
                slot,
                count,
                durability: state.game_data.items.max_durability(code),
                upgrade: 0xffff,
                quality: 0,
                rand_attrs: Vec::new(),
                dyes: Vec::new(),
            };
            let wire = rec.to_wire(UPDATE_OWNER);
            ch.items.push(rec);
            let _ = state.db.save_character(&ch);
            let ack = DragItemAck {
                result: 0,
                items: vec![wire],
            };
            state.send_to_char(ch.id, DragItemAck::OPCODE, &ack.to_bytes());
            (true, format!("Granted {} x{} to {}", code, count, ch.name))
        }
        "clear_tutorial" => {
            ch.tutorial_cleared = true;
            let _ = state.db.save_character(&ch);
            (true, format!("Tutorial cleared for {}", ch.name))
        }
        "info" => (
            true,
            format!(
                "{} (id={}, class={}, lv={}, exp={}, gold={}, items={})",
                ch.name,
                ch.id,
                ch.char_class,
                ch.level,
                ch.exp,
                ch.gold,
                ch.items.len()
            ),
        ),
        other => (false, format!("Unknown GM command: {other}")),
    }
}
