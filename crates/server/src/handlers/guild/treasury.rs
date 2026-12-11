// SPDX-License-Identifier: AGPL-3.0-only
use super::*;

/// `2179`/`2181` guild funds deposit / withdrawal.
pub(super) fn handle_money(
    state: &ServerState,
    sess: &GameSession,
    amount: i64,
    deposit: bool,
) -> (i32, i64) {
    let ch = current(state, sess);
    let guild = ch.as_ref().and_then(|c| guild_of(state, c));
    let (Some(mut ch), Some(mut guild)) = (ch, guild) else {
        return (results::INVALID_STATE, 0);
    };
    if amount <= 0 {
        return (results::INVALID_STATE, 0);
    }
    if deposit {
        if guild.money.checked_add(amount).is_none() {
            return (results::INVALID_STATE, 0);
        }
        if !crate::game::inventory::spend_gold(&mut ch, amount) {
            return (results::NOT_ENOUGH_AR, 0);
        }
        guild.money += amount;
    } else {
        if ch.gold.checked_add(amount).is_none() {
            return (results::INVALID_STATE, 0);
        }
        if amount > guild.money {
            return (results::GUILD_FUNDS_EXCEEDED, 0);
        }
        guild.money -= amount;
        crate::game::inventory::add_gold(&mut ch, amount);
    }
    let kind = if deposit {
        g::HISTORY_DEPOSIT
    } else {
        g::HISTORY_WITHDRAW
    };
    let entry = g::append_history(&mut guild, kind, &ch.name.clone(), amount, 0, None);
    let _ = state.db.save_characters_with_guild(&[&ch], &guild);
    send_to_members(
        state,
        &guild,
        &GuildInfoNot {
            guild: g::guild_info(&guild),
        },
        None,
    );
    send_history(state, &guild, vec![entry], None);
    (0, ch.gold)
}
