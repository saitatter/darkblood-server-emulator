// SPDX-License-Identifier: AGPL-3.0-only
//! Two-party town trades (`5069`-`5083`). Offers are staged until both players confirm.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use darkblood_database::{CharacterRecord, ItemRecord};
use darkblood_protocol::messages::commerce::{
    AcceptRequestTradeAck, AcceptRequestTradeReq, AcceptTradeAck, CancelTradeAck,
    DeleteTradeItemAck, DeleteTradeItemReq, FinallyAcceptTradeAck, InsertTradeItemAck,
    InsertTradeItemReq, RequestTradeAck, RequestTradeReq, TradeResultNot, UpdateTradeArAck,
    UpdateTradeArReq,
};
use darkblood_protocol::results;
use darkblood_protocol::types::Item;

use crate::game::inventory::{EQUIP_CONTAINER, clear_item_quickslots, free_cells};
use crate::handlers::char_id_from_uid;
use crate::state::{OnlinePlayer, ServerState};
use crate::transport::GameSession;

/// Client container of staged trade items.
const TRADE_CONTAINER: i64 = 3;
/// `page_game_trade.xml` slots.
const TRADE_SLOTS: u16 = 21;
/// Invitation lifetime.
const INVITATION: Duration = Duration::from_secs(30);

/// One side of a trade: item snapshots keyed by trade slot (the bag item stays stored).
#[derive(Clone, Debug)]
pub struct Offer {
    pub char_id: i64,
    pub host_id: u32,
    pub items: BTreeMap<u16, ItemRecord>,
    pub gold: i64,
    pub locked: bool,
    pub confirmed: bool,
}

impl Offer {
    fn new(p: &OnlinePlayer) -> Self {
        Self {
            char_id: p.char_id,
            host_id: p.handle.host_id,
            items: BTreeMap::new(),
            gold: 0,
            locked: false,
            confirmed: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Trade {
    pub source: Offer,
    pub target: Offer,
    pub expires: Instant,
    pub open: bool,
}

impl Trade {
    fn side(&self, char_id: i64) -> Option<&Offer> {
        [&self.source, &self.target]
            .into_iter()
            .find(|o| o.char_id == char_id)
    }

    fn side_mut(&mut self, char_id: i64) -> Option<&mut Offer> {
        if self.source.char_id == char_id {
            Some(&mut self.source)
        } else if self.target.char_id == char_id {
            Some(&mut self.target)
        } else {
            None
        }
    }

    fn sides(&self) -> [&Offer; 2] {
        [&self.source, &self.target]
    }
}

/// Live trades keyed by both participants' character ids.
#[derive(Debug, Default)]
pub struct Trades {
    by_char: std::collections::HashMap<i64, Trade>,
}

impl Trades {
    fn get(&self, char_id: i64) -> Option<&Trade> {
        self.by_char.get(&char_id)
    }

    fn insert(&mut self, trade: Trade) {
        self.by_char.insert(trade.source.char_id, trade.clone());
        self.by_char.insert(trade.target.char_id, trade);
    }

    /// Store an updated trade under both participants.
    fn update(&mut self, trade: &Trade) {
        for o in trade.sides() {
            self.by_char.insert(o.char_id, trade.clone());
        }
    }

    /// Detach the trade from both participants (only where it is still theirs).
    fn detach(&mut self, trade: &Trade) {
        for o in trade.sides() {
            if self.by_char.get(&o.char_id).is_some_and(|t| {
                t.source.char_id == trade.source.char_id && t.target.char_id == trade.target.char_id
            }) {
                self.by_char.remove(&o.char_id);
            }
        }
    }
}

fn same_town(state: &ServerState, a: &OnlinePlayer, b: &OnlinePlayer) -> bool {
    a.char_id != b.char_id
        && (a.square_id, a.layer_id) == (b.square_id, b.layer_id)
        && !state.in_dungeon(a.char_id)
        && !state.in_dungeon(b.char_id)
}

/// Both sides are still the registered players and stand in the same town layer.
fn sides_present(state: &ServerState, trade: &Trade) -> bool {
    let players: Vec<Option<OnlinePlayer>> = trade
        .sides()
        .iter()
        .map(|o| {
            state
                .online_player(o.char_id)
                .filter(|p| p.handle.host_id == o.host_id)
        })
        .collect();
    match (&players[0], &players[1]) {
        (Some(a), Some(b)) => same_town(state, a, b),
        _ => false,
    }
}

/// The session's pending trade; an unopened invitation expires.
fn pending_trade(state: &ServerState, char_id: i64) -> Option<Trade> {
    let mut trades = state.trades.lock();
    let trade = trades.get(char_id)?.clone();
    if !trade.open && Instant::now() >= trade.expires {
        trades.detach(&trade);
        return None;
    }
    Some(trade)
}

fn active_trade(state: &ServerState, char_id: i64) -> Option<Trade> {
    let trade = state.trades.lock().get(char_id)?.clone();
    (trade.open && sides_present(state, &trade)).then_some(trade)
}

fn load(state: &ServerState, char_id: i64) -> Option<CharacterRecord> {
    state.db.get_character(char_id).ok().flatten()
}

fn wire(state: &ServerState, owner: i64, rec: &ItemRecord) -> Item {
    rec.to_wire(&state.game_data, owner)
}

fn return_items(state: &ServerState, offer: &Offer) -> (Vec<Item>, i64) {
    let Some(ch) = load(state, offer.char_id) else {
        return (Vec::new(), 0);
    };
    let items = offer
        .items
        .values()
        .filter_map(|snap| ch.items.iter().find(|i| i.uid == snap.uid))
        .map(|rec| wire(state, offer.char_id, rec))
        .collect();
    (items, ch.gold)
}

/// Send `msg` to the caller (as a reply) and to the other participant.
fn publish<M: darkblood_protocol::Message>(
    state: &ServerState,
    sess: &GameSession,
    trade: &Trade,
    msg: &M,
    corr: u64,
) {
    sess.reply(msg, corr);
    for o in trade.sides() {
        if o.host_id != sess.handle.host_id {
            state.send_msg_to(o.char_id, msg);
        }
    }
}

/// Close a trade; an open trade returns each side's staked items with `5072 CancelTradeAck`.
fn close_trade(state: &ServerState, trade: &Trade, sess: &GameSession, corr: u64) {
    state.trades.lock().detach(trade);
    if !trade.open {
        return;
    }
    for offer in trade.sides() {
        let (items, cur_ar) = return_items(state, offer);
        let ack = CancelTradeAck {
            result: 0,
            items,
            cur_ar,
        };
        if offer.host_id == sess.handle.host_id {
            sess.reply(&ack, corr);
        } else {
            state.send_msg_to(offer.char_id, &ack);
        }
    }
}

/// Cancel the character's trade when it changes layer, selects again or leaves the world.
pub fn cancel_world_trade(state: &ServerState, char_id: i64, departing: bool) {
    let trade = state.trades.lock().get(char_id).cloned();
    let Some(trade) = trade else {
        return;
    };
    state.trades.lock().detach(&trade);
    if !trade.open {
        return;
    }
    for offer in trade.sides() {
        if departing && offer.char_id == char_id {
            continue;
        }
        let (items, cur_ar) = return_items(state, offer);
        state.send_msg_to(
            offer.char_id,
            &CancelTradeAck {
                result: 0,
                items,
                cur_ar,
            },
        );
    }
}

/// `5069 RequestTradeReq`: invite a player of the same town layer.
pub fn handle_request_trade(state: &ServerState, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let req = RequestTradeReq::from_bytes(body).unwrap_or_default();
    let refuse = |result| RequestTradeAck {
        result,
        ..Default::default()
    };
    let sender = crate::game::world::session_player(state, sess);
    let target = state.online_player(char_id_from_uid(req.target_uid));
    let (Some(sender), Some(target)) = (sender, target) else {
        sess.reply(&refuse(results::NO_EXIST_CHAR), corr);
        return;
    };
    if !same_town(state, &sender, &target) {
        sess.reply(&refuse(results::NO_EXIST_CHAR), corr);
        return;
    }
    if pending_trade(state, sender.char_id).is_some()
        || pending_trade(state, target.char_id).is_some()
    {
        sess.reply(&refuse(results::INVALID_STATE), corr);
        return;
    }
    state.trades.lock().insert(Trade {
        source: Offer::new(&sender),
        target: Offer::new(&target),
        expires: Instant::now() + INVITATION,
        open: false,
    });
    let Some(ch) = load(state, sender.char_id) else {
        return;
    };
    state.send_msg_to(
        target.char_id,
        &RequestTradeAck {
            result: 0,
            target_uid: sender.char_id,
            target_name: ch.name.clone(),
            level: ch.level.min(255) as u8,
            job: ch.char_class,
        },
    );
}

/// `5071 AcceptRequestTradeReq`: the invited player opens the trade window for both.
pub fn handle_accept_request_trade(
    state: &ServerState,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = AcceptRequestTradeReq::from_bytes(body).unwrap_or_default();
    let Some(char_id) = sess.char_id else {
        return;
    };
    let trade = pending_trade(state, char_id);
    let valid = trade.as_ref().is_some_and(|t| {
        !t.open
            && t.target.host_id == sess.handle.host_id
            && t.source.char_id == char_id_from_uid(req.source_uid)
            && sides_present(state, t)
    });
    let Some(mut trade) = trade.filter(|_| valid) else {
        sess.reply(
            &AcceptRequestTradeAck {
                result: results::INVALID_STATE,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    trade.open = true;
    state.trades.lock().update(&trade);
    let ack = AcceptRequestTradeAck {
        result: 0,
        source_uid: trade.source.char_id,
        target_uid: trade.target.char_id,
    };
    publish(state, sess, &trade, &ack, corr);
}

/// `5073 CancelTradeReq`.
pub fn handle_cancel_trade(state: &ServerState, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let trade = state.trades.lock().get(char_id).cloned();
    match trade {
        Some(t) if t.open => close_trade(state, &t, sess, corr),
        other => {
            if let Some(t) = other {
                state.trades.lock().detach(&t);
            }
            let cur_ar = load(state, char_id).map_or(0, |c| c.gold);
            sess.reply(
                &CancelTradeAck {
                    result: 0,
                    items: Vec::new(),
                    cur_ar,
                },
                corr,
            );
        }
    }
}

/// `5075 InsertTradeItemReq`: stake a bag item in a trade slot.
pub fn handle_insert_trade_item(
    state: &ServerState,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = InsertTradeItemReq::from_bytes(body).unwrap_or_default();
    let refuse = |result| InsertTradeItemAck {
        result,
        items: Vec::new(),
    };
    let Some(char_id) = sess.char_id else {
        return;
    };
    let Some(mut trade) = active_trade(state, char_id)
        .filter(|t| t.side(char_id).is_some_and(|o| !o.locked) && req.slot < TRADE_SLOTS)
    else {
        sess.reply(&refuse(results::INVALID_STATE), corr);
        return;
    };
    let Some(ch) = load(state, char_id) else {
        return;
    };
    let Some(item) = ch.items.iter().find(|i| i.uid == req.item_uid).filter(|i| {
        i.container != EQUIP_CONTAINER && ch.bags.iter().any(|b| b.bag_id == i.container)
    }) else {
        sess.reply(&refuse(results::INVEN_ITEM_NOT_FOUND), corr);
        return;
    };
    if state.game_data.items.untradeable.contains(&item.code) {
        sess.reply(&refuse(results::TRADE_UNEXCHANGEABLE), corr);
        return;
    }
    let offer = trade.side_mut(char_id).expect("caller side");
    if offer.items.contains_key(&req.slot) || offer.items.values().any(|i| i.uid == req.item_uid) {
        sess.reply(&refuse(results::INVALID_STATE), corr);
        return;
    }
    offer.items.insert(req.slot, item.clone());
    state.trades.lock().update(&trade);
    let mut staked = item.clone();
    staked.container = TRADE_CONTAINER;
    staked.slot = req.slot as u8;
    let ack = InsertTradeItemAck {
        result: 0,
        items: vec![
            wire(state, char_id, &staked),
            Item::vacated_slot(item.container, item.slot, char_id),
        ],
    };
    publish(state, sess, &trade, &ack, corr);
}

/// `5077 DeleteTradeItemReq`: withdraw a staked item (optionally into another bag).
pub fn handle_delete_trade_item(
    state: &ServerState,
    sess: &mut GameSession,
    corr: u64,
    body: &[u8],
) {
    let req = DeleteTradeItemReq::from_bytes(body).unwrap_or_default();
    let refuse = |result| DeleteTradeItemAck {
        result,
        items: Vec::new(),
    };
    let Some(char_id) = sess.char_id else {
        return;
    };
    let Some(mut trade) =
        active_trade(state, char_id).filter(|t| t.side(char_id).is_some_and(|o| !o.locked))
    else {
        sess.reply(&refuse(results::INVALID_STATE), corr);
        return;
    };
    let Some(mut ch) = load(state, char_id) else {
        return;
    };
    let offer = trade.side_mut(char_id).expect("caller side");
    let slot = offer
        .items
        .iter()
        .find(|(_, i)| i.uid == req.item_uid)
        .map(|(&s, _)| s);
    let pos = ch.items.iter().position(|i| i.uid == req.item_uid);
    let (Some(slot), Some(pos)) = (slot, pos) else {
        sess.reply(&refuse(results::INVEN_ITEM_NOT_FOUND), corr);
        return;
    };
    if !items_equal(&ch.items[pos], &offer.items[&slot]) {
        sess.reply(&refuse(results::INVEN_ITEM_NOT_FOUND), corr);
        return;
    }
    if req.destination_bag_id != -1 && req.destination_bag_id != ch.items[pos].container {
        let Some((container, cell)) = free_cells(&ch)
            .into_iter()
            .find(|c| c.0 == req.destination_bag_id)
        else {
            sess.reply(&refuse(results::INVEN_FULL), corr);
            return;
        };
        ch.items[pos].container = container;
        ch.items[pos].slot = cell;
        let _ = state.db.save_character(&ch);
    }
    offer.items.remove(&slot);
    state.trades.lock().update(&trade);
    let ack = DeleteTradeItemAck {
        result: 0,
        items: vec![
            Item::vacated_slot(TRADE_CONTAINER, slot as u8, char_id),
            wire(state, char_id, &ch.items[pos]),
        ],
    };
    publish(state, sess, &trade, &ack, corr);
}

/// `5079 UpdateTradeArReq`: offer AR.
pub fn handle_update_trade_ar(state: &ServerState, sess: &mut GameSession, corr: u64, body: &[u8]) {
    let req = UpdateTradeArReq::from_bytes(body).unwrap_or_default();
    let refuse = |result| UpdateTradeArAck {
        result,
        ..Default::default()
    };
    let Some(char_id) = sess.char_id else {
        return;
    };
    let Some(mut trade) =
        active_trade(state, char_id).filter(|t| t.side(char_id).is_some_and(|o| !o.locked))
    else {
        sess.reply(&refuse(results::INVALID_STATE), corr);
        return;
    };
    let gold = load(state, char_id).map_or(0, |c| c.gold);
    if !(0..=gold).contains(&req.gold) {
        sess.reply(&refuse(results::NOT_ENOUGH_AR), corr);
        return;
    }
    trade.side_mut(char_id).expect("caller side").gold = req.gold;
    state.trades.lock().update(&trade);
    let ack = UpdateTradeArAck {
        result: 0,
        gold: req.gold,
        char_uid: char_id,
    };
    publish(state, sess, &trade, &ack, corr);
}

/// `5081 AcceptTradeReq`: lock this side's offer.
pub fn handle_accept_trade(state: &ServerState, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let Some(mut trade) =
        active_trade(state, char_id).filter(|t| t.side(char_id).is_some_and(|o| !o.locked))
    else {
        sess.reply(
            &AcceptTradeAck {
                result: results::INVALID_STATE,
                ..Default::default()
            },
            corr,
        );
        return;
    };
    trade.side_mut(char_id).expect("caller side").locked = true;
    state.trades.lock().update(&trade);
    let both_locked = trade.sides().iter().all(|o| o.locked);
    for side in trade.sides() {
        let ack = AcceptTradeAck {
            result: 0,
            char_uid: char_id,
            both_locked,
            finally_accept_uid: side.char_id,
        };
        if side.host_id == sess.handle.host_id {
            sess.reply(&ack, corr);
        } else {
            state.send_msg_to(side.char_id, &ack);
        }
    }
}

fn items_equal(a: &ItemRecord, b: &ItemRecord) -> bool {
    serde_json::to_value(a).ok() == serde_json::to_value(b).ok()
}

/// One side of the exchange on a copy of the character: `(result, updated record, received)`.
fn prepare_exchange(
    state: &ServerState,
    offer: &Offer,
    other: &Offer,
    mut ch: CharacterRecord,
) -> (i32, CharacterRecord, Vec<Item>) {
    let after = i128::from(ch.gold) - i128::from(offer.gold) + i128::from(other.gold);
    if offer.gold > ch.gold || !(0..1i128 << 63).contains(&after) {
        return (results::NOT_ENOUGH_AR, ch, Vec::new());
    }
    for snap in offer.items.values() {
        let Some(pos) = ch
            .items
            .iter()
            .position(|i| i.uid == snap.uid && items_equal(i, snap))
        else {
            return (results::INVEN_ITEM_NOT_FOUND, ch, Vec::new());
        };
        let removed = ch.items.remove(pos);
        clear_item_quickslots(&mut ch, removed.uid);
    }
    let cells = free_cells(&ch);
    if cells.len() < other.items.len() {
        return (results::INVEN_FULL, ch, Vec::new());
    }
    let mut received = Vec::new();
    for (item, (container, slot)) in other.items.values().zip(cells) {
        let mut rec = item.clone();
        rec.uid = ch.alloc_item_uid();
        rec.container = container;
        rec.slot = slot;
        received.push(wire(state, offer.char_id, &rec));
        ch.items.push(rec);
    }
    ch.gold = after as i64;
    (results::OK, ch, received)
}

/// `5083 FinallyAcceptTradeReq`: confirm; the exchange runs once both sides confirmed.
pub fn handle_finally_accept_trade(state: &ServerState, sess: &mut GameSession, corr: u64) {
    let Some(char_id) = sess.char_id else {
        return;
    };
    let Some(mut trade) =
        active_trade(state, char_id).filter(|t| t.sides().iter().all(|o| o.locked))
    else {
        sess.reply(
            &FinallyAcceptTradeAck {
                result: results::INVALID_STATE,
            },
            corr,
        );
        return;
    };
    trade.side_mut(char_id).expect("caller side").confirmed = true;
    state.trades.lock().update(&trade);
    if !trade.sides().iter().all(|o| o.confirmed) {
        sess.reply(&FinallyAcceptTradeAck { result: 0 }, corr);
        return;
    }
    let (Some(left_ch), Some(right_ch)) = (
        load(state, trade.source.char_id),
        load(state, trade.target.char_id),
    ) else {
        close_trade(state, &trade, sess, corr);
        return;
    };
    let (lr, left, left_items) = prepare_exchange(state, &trade.source, &trade.target, left_ch);
    let (rr, right, right_items) = prepare_exchange(state, &trade.target, &trade.source, right_ch);
    if lr != 0 || rr != 0 || state.db.save_characters_atomic(&[&left, &right]).is_err() {
        close_trade(state, &trade, sess, corr);
        return;
    }
    state.trades.lock().detach(&trade);
    sess.reply(&FinallyAcceptTradeAck { result: 0 }, corr);
    for (side, ch, items) in [
        (&trade.source, &left, left_items),
        (&trade.target, &right, right_items),
    ] {
        state.send_msg_to(
            side.char_id,
            &TradeResultNot {
                result: 0,
                items,
                cur_ar: ch.gold,
            },
        );
    }
}

/// Route trade opcodes; returns `false` for opcodes of other domains.
pub fn route(
    state: &ServerState,
    sess: &mut GameSession,
    opcode: u32,
    corr: u64,
    body: &[u8],
) -> bool {
    use darkblood_protocol::messages::commerce::{
        AcceptTradeReq, CancelTradeReq, FinallyAcceptTradeReq,
    };
    match opcode {
        RequestTradeReq::OPCODE => handle_request_trade(state, sess, corr, body),
        AcceptRequestTradeReq::OPCODE => handle_accept_request_trade(state, sess, corr, body),
        CancelTradeReq::OPCODE => handle_cancel_trade(state, sess, corr),
        InsertTradeItemReq::OPCODE => handle_insert_trade_item(state, sess, corr, body),
        DeleteTradeItemReq::OPCODE => handle_delete_trade_item(state, sess, corr, body),
        UpdateTradeArReq::OPCODE => handle_update_trade_ar(state, sess, corr, body),
        AcceptTradeReq::OPCODE => handle_accept_trade(state, sess, corr),
        FinallyAcceptTradeReq::OPCODE => handle_finally_accept_trade(state, sess, corr),
        _ => return false,
    }
    true
}
