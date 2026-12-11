// SPDX-License-Identifier: AGPL-3.0-only
//! Character inventory rules: bags, stacking, reward granting, equipment slots and gold.

use std::collections::HashSet;

use darkblood_assets::GameData;
use darkblood_database::{BagRecord, CharacterRecord, ItemRecord};
use darkblood_protocol::hashing::jhash;
use rand::seq::SliceRandom;

use super::progression::mark_base_count;

/// Item container the client treats as worn equipment.
pub const EQUIP_CONTAINER: i64 = 1;
/// Container `2` is reserved: the client drops every item in it, so bag ids avoid it.
pub const RESERVED_CONTAINER: i64 = 2;
pub const INVENTORY_BAG_CONTAINER: i64 = 3;
pub const DEFAULT_BAG_CODE: &str = "Ibaga0004";
pub const DEFAULT_BAG_CAPACITY: u8 = 5;
pub const TEST_BAG_CODE: &str = "Ibaga0003";
/// Bag bar slots (`w2a` 0..4).
pub const UI_BAG_SLOTS: u16 = 5;

pub const WEAPON_RIGHT: u8 = 0;
pub const WEAPON_LEFT: u8 = 1;
/// Shield (Knight) and book (Mage). Shurikens and tonfas are main weapons: the item table
/// gives them weapon types 10 and 12, the `ReqWeapon` of the second Thief and Fighter
/// (Martial Artist) subclass skills, which only work with that weapon in the right hand.
const OFFHAND_PREFIXES: [&str; 2] = ["Ashi", "Abok"];

/// Armour slots by item-id prefix (2 Armor, 3 Glove, 4 FootWear, 5 Belt, 6 Shoulder, 13 Helmet).
fn armor_slot(code: &str) -> Option<u8> {
    match code.get(..4)? {
        "Abod" => Some(2),
        "Aglo" => Some(3),
        "Asho" => Some(4),
        "Abel" => Some(5),
        "Ader" => Some(6),
        "Ahel" => Some(13),
        _ => None,
    }
}

/// Accessory slots by prefix (7 Cloak, 8 Necklace, 9/10 Earrings, 11/12 Rings).
fn accessory_slots(code: &str) -> Option<&'static [u8]> {
    match code.get(..4)? {
        "Aclo" => Some(&[7]),
        "Anec" => Some(&[8]),
        "Aear" => Some(&[9, 10]),
        "Arin" => Some(&[11, 12]),
        _ => None,
    }
}

/// Avatar (costume) slot: `C` + part, or `Cmag` + part for the magic variants.
pub fn avatar_slot(code: &str) -> Option<u8> {
    if !code.starts_with('C') {
        return None;
    }
    let part = if code.starts_with("Cmag") {
        code.get(4..7)?
    } else {
        code.get(1..4)?
    };
    match part {
        "bod" => Some(16),
        "hel" => Some(17),
        "glo" => Some(18),
        "sho" => Some(19),
        "bel" => Some(20),
        "der" => Some(21),
        "clo" => Some(22),
        _ => None,
    }
}

/// Rune Slate slots (`DictMark:LoadSlot`): `slot -> (type, open count needed)`.
pub fn mark_slot(slot: u8) -> Option<(i32, u16)> {
    match slot {
        23..=27 => Some((1, u16::from(slot - 22))),
        28..=30 => Some((0, u16::from(slot - 27))),
        _ => None,
    }
}

/// Whether Rune Slate slot `slot` is open (non-rune slots always are).
pub fn mark_slot_unlocked(ch: &CharacterRecord, slot: u8) -> bool {
    let Some((kind, needed)) = mark_slot(slot) else {
        return true;
    };
    let open = if kind == 1 {
        ch.mark_base_count.max(mark_base_count(ch.level))
    } else {
        ch.mark_bonus_count
    };
    needed <= open
}

fn is_offhand(code: &str) -> bool {
    OFFHAND_PREFIXES.iter().any(|p| code.starts_with(p))
}

/// Equipment slot for a default item, or `None` when it belongs in a bag.
pub fn equip_slot_for(code: &str, taken: &HashSet<u8>) -> Option<u8> {
    let slot = armor_slot(code).or_else(|| {
        if is_offhand(code) {
            Some(WEAPON_LEFT)
        } else if code.starts_with('W') {
            Some(WEAPON_RIGHT)
        } else {
            None
        }
    })?;
    (!taken.contains(&slot)).then_some(slot)
}

/// Whether `code` may sit in equipment slot `slot`.
pub fn fits_equip_slot(gd: &GameData, code: &str, slot: u8) -> bool {
    if code.starts_with("MMrk") {
        return match (gd.items.mark_type(code), mark_slot(slot)) {
            (Some(kind), Some((slot_kind, _))) => kind == slot_kind,
            _ => false,
        };
    }
    if let Some(part) = armor_slot(code) {
        return slot == part;
    }
    if let Some(avatar) = avatar_slot(code) {
        return slot == avatar;
    }
    if let Some(slots) = accessory_slots(code) {
        return slots.contains(&slot);
    }
    if is_offhand(code) {
        return slot == WEAPON_LEFT;
    }
    if code.starts_with('W') {
        return slot == WEAPON_RIGHT;
    }
    false
}

/// Non-equipment bags in UI slot order.
pub fn inventory_bags(ch: &CharacterRecord) -> Vec<&BagRecord> {
    let mut bags: Vec<&BagRecord> = ch
        .bags
        .iter()
        .filter(|b| b.bag_id != EQUIP_CONTAINER)
        .collect();
    bags.sort_by_key(|b| b.slot);
    bags
}

fn inventory_bag_ids(ch: &CharacterRecord) -> HashSet<i64> {
    inventory_bags(ch).iter().map(|b| b.bag_id).collect()
}

/// Free `(container, slot)` cells over every equipped bag, in UI order.
pub fn free_cells(ch: &CharacterRecord) -> Vec<(i64, u8)> {
    let used: HashSet<(i64, u8)> = ch.items.iter().map(|i| (i.container, i.slot)).collect();
    inventory_bags(ch)
        .iter()
        .flat_map(|b| (0..b.capacity).map(move |s| (b.bag_id, s)))
        .filter(|cell| !used.contains(cell))
        .collect()
}

/// Free cells over all equipped bags, or `None` without a bag.
pub fn free_bag_slots(ch: &CharacterRecord) -> Option<usize> {
    if inventory_bags(ch).is_empty() {
        None
    } else {
        Some(free_cells(ch).len())
    }
}

/// Split `count` into new stacks: `item_overlap` size, one per cell for equipment, else one stack.
fn stack_sizes(gd: &GameData, code: &str, count: u32) -> Vec<u32> {
    let limit = gd
        .items
        .stack_limit(code)
        .map(u32::from)
        .unwrap_or_else(|| {
            if gd.items.durability(code).is_some() {
                1
            } else {
                count.max(1)
            }
        });
    let (full, rest) = (count / limit, count % limit);
    let mut out = vec![limit; full as usize];
    if rest > 0 {
        out.push(rest);
    }
    out
}

/// One planned placement: top up an existing stack (`Some(index)`) or open a new cell (`None`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackPlacement {
    pub existing: Option<usize>,
    pub code: String,
    pub amount: u32,
}

/// Top up stacks in the bags first, then new cells.
pub fn stack_plan(
    gd: &GameData,
    ch: Option<&CharacterRecord>,
    items: &[(String, u32)],
) -> Vec<StackPlacement> {
    let bag_ids = ch.map(inventory_bag_ids).unwrap_or_default();
    let mut room: std::collections::HashMap<usize, u32> = std::collections::HashMap::new();
    let mut plan = Vec::new();
    for (code, count) in items {
        let mut count = (*count).max(1);
        if let (Some(limit), Some(ch)) = (gd.items.stack_limit(code), ch)
            && limit > 1
        {
            for (idx, rec) in ch.items.iter().enumerate() {
                if count == 0 {
                    break;
                }
                if &rec.code != code || !bag_ids.contains(&rec.container) {
                    continue;
                }
                let free = room.entry(idx).or_insert_with(|| {
                    u32::from(limit).saturating_sub(u32::from(rec.count.max(1)))
                });
                let take = (*free).min(count);
                if take > 0 {
                    *free -= take;
                    count -= take;
                    plan.push(StackPlacement {
                        existing: Some(idx),
                        code: code.clone(),
                        amount: take,
                    });
                }
            }
        }
        if count > 0 {
            plan.extend(
                stack_sizes(gd, code, count)
                    .into_iter()
                    .map(|amount| StackPlacement {
                        existing: None,
                        code: code.clone(),
                        amount,
                    }),
            );
        }
    }
    plan
}

/// Bag cells `add_reward_items` would use (amounts that fit existing stacks need none).
pub fn slots_needed(gd: &GameData, ch: Option<&CharacterRecord>, items: &[(String, u32)]) -> usize {
    stack_plan(gd, ch, items)
        .iter()
        .filter(|p| p.existing.is_none())
        .count()
}

/// Whether the items fit in the bags' free cells.
pub fn has_room(gd: &GameData, ch: &CharacterRecord, items: &[(String, u32)]) -> bool {
    free_bag_slots(ch).is_some_and(|free| slots_needed(gd, Some(ch), items) <= free)
}

/// Roll the "effect when worn" random attributes of an equipment record once.
pub fn roll_random_attributes(gd: &GameData, rec: &mut ItemRecord) -> bool {
    if !rec.rand_attrs.is_empty() {
        return false;
    }
    let Some(group) = gd.items.random_attr_items.get(&rec.code) else {
        return false;
    };
    let Some(slots) = gd.items.random_attr_groups.get(group) else {
        return false;
    };
    let mut rng = rand::thread_rng();
    let rolled: Vec<u32> = slots
        .iter()
        .filter_map(|effects| effects.choose(&mut rng))
        .map(|e| jhash(e))
        .collect();
    if rolled.is_empty() {
        return false;
    }
    rec.rand_attrs = rolled;
    true
}

/// A new item record (durability at the table maximum).
pub fn new_item(uid: i64, code: &str, container: i64, slot: u8, count: u16) -> ItemRecord {
    ItemRecord::new(uid, code, container, slot, count)
}

/// Store reward items in free bag cells (UI order) and return the touched records' indices.
///
/// Stackable items top up existing stacks first; those records are returned with their new
/// count. With full bags the remaining items go past the last bag's capacity; without a bag
/// they go to container `-1`. Callers check [`has_room`] first.
pub fn add_reward_items(
    gd: &GameData,
    ch: &mut CharacterRecord,
    items: &[(String, u32)],
) -> Vec<usize> {
    let plan = stack_plan(gd, Some(ch), items);
    let last = inventory_bags(ch).last().map_or(-1, |b| b.bag_id);
    let mut cells = free_cells(ch).into_iter();
    let mut used: HashSet<u8> = ch
        .items
        .iter()
        .filter(|i| i.container == last)
        .map(|i| i.slot)
        .collect();
    let mut touched: Vec<usize> = Vec::new();
    for p in plan {
        if let Some(idx) = p.existing {
            let rec = &mut ch.items[idx];
            rec.count = (u32::from(rec.count.max(1)) + p.amount).min(u32::from(u16::MAX)) as u16;
            if !touched.contains(&idx) {
                touched.push(idx);
            }
            continue;
        }
        let (container, slot) = match cells.next() {
            Some(cell) => cell,
            None => (
                last,
                (0..=u8::MAX).find(|s| !used.contains(s)).unwrap_or(u8::MAX),
            ),
        };
        if container == last {
            used.insert(slot);
        }
        let uid = ch.alloc_item_uid();
        let mut rec = new_item(
            uid,
            &p.code,
            container,
            slot,
            p.amount.min(u32::from(u16::MAX)) as u16,
        );
        roll_random_attributes(gd, &mut rec);
        ch.items.push(rec);
        touched.push(ch.items.len() - 1);
    }
    touched
}

/// Total amount of `code` in the inventory bags.
pub fn bag_item_count(ch: &CharacterRecord, code: &str) -> u32 {
    let bag_ids = inventory_bag_ids(ch);
    ch.items
        .iter()
        .filter(|i| i.code == code && bag_ids.contains(&i.container))
        .map(|i| u32::from(i.count.max(1)))
        .sum()
}

/// Remove `amount` of `code` from the bags (smallest stacks first).
///
/// Returns copies of the touched records with their new count; a used-up stack is removed
/// and returned with count `0`, which the client treats as a deleted cell.
pub fn take_bag_items(ch: &mut CharacterRecord, code: &str, mut amount: u32) -> Vec<ItemRecord> {
    let bag_ids = inventory_bag_ids(ch);
    let mut stacks: Vec<(i64, u16)> = ch
        .items
        .iter()
        .filter(|i| i.code == code && bag_ids.contains(&i.container))
        .map(|i| (i.uid, i.count.max(1)))
        .collect();
    stacks.sort_by_key(|&(_, c)| c);
    let mut touched = Vec::new();
    for (uid, have) in stacks {
        if amount == 0 {
            break;
        }
        let take = u32::from(have).min(amount);
        amount -= take;
        let left = u32::from(have) - take;
        let Some(pos) = ch.items.iter().position(|i| i.uid == uid) else {
            continue;
        };
        if left > 0 {
            ch.items[pos].count = left as u16;
            touched.push(ch.items[pos].clone());
        } else {
            let mut rec = ch.items.remove(pos);
            rec.count = 0;
            touched.push(rec);
        }
    }
    touched
}

/// Remove quickslot bindings to an inventory UID; returns the cleared slot numbers.
pub fn clear_item_quickslots(ch: &mut CharacterRecord, item_uid: i64) -> Vec<u8> {
    let mut removed = Vec::new();
    ch.quickslots.retain(|q| {
        if q.kind == 0 && q.ref_uid == item_uid {
            removed.push(q.slot);
            false
        } else {
            true
        }
    });
    removed
}

/// GM `/bags`: every UI bag slot holds a `size`-cell bag (smaller bags are upgraded).
pub fn grant_test_bags(ch: &mut CharacterRecord, code: &str, size: u8) -> usize {
    let mut changed = 0;
    for bag in ch.bags.iter_mut().filter(|b| b.bag_id != EQUIP_CONTAINER) {
        if bag.capacity < size {
            bag.code = code.to_owned();
            bag.capacity = size;
            changed += 1;
        }
    }
    let mut used_ids: HashSet<i64> = ch.bags.iter().map(|b| b.bag_id).collect();
    used_ids.insert(EQUIP_CONTAINER);
    used_ids.insert(RESERVED_CONTAINER);
    let used_slots: HashSet<u16> = inventory_bags(ch).iter().map(|b| b.slot).collect();
    for slot in 0..UI_BAG_SLOTS {
        if used_slots.contains(&slot) {
            continue;
        }
        let mut bag_id = ch.alloc_item_uid();
        while used_ids.contains(&bag_id) {
            bag_id = ch.alloc_item_uid();
        }
        used_ids.insert(bag_id);
        ch.bags.push(BagRecord {
            bag_id,
            code: code.to_owned(),
            slot,
            b28: 0,
            capacity: size,
            name: String::new(),
            sell_enabled: false,
        });
        changed += 1;
    }
    changed
}

/// Add (or with a negative amount, remove) AR, never below 0. Returns the new total.
pub fn add_gold(ch: &mut CharacterRecord, amount: i64) -> i64 {
    ch.gold = (ch.gold + amount).max(0);
    ch.gold
}

/// Remove `amount` AR if the character has it.
pub fn spend_gold(ch: &mut CharacterRecord, amount: i64) -> bool {
    if amount < 0 || ch.gold < amount {
        return false;
    }
    ch.gold -= amount;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use std::sync::OnceLock;

    fn gd() -> &'static GameData {
        static GD: OnceLock<GameData> = OnceLock::new();
        GD.get_or_init(|| {
            GameData::load(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets")).unwrap()
        })
    }

    fn hero() -> CharacterRecord {
        CharacterRecord::new(1, "acc".into(), "Hero".into(), 0)
    }

    #[test]
    fn rewards_fill_cells_in_ui_order_and_top_up_stacks() {
        let gd = gd();
        let mut ch = hero();
        assert_eq!(free_bag_slots(&ch), Some(5));
        let code = "Ihppa0001".to_owned();
        let limit = gd.items.stack_limit(&code).expect("potions stack");
        let first = add_reward_items(gd, &mut ch, &[(code.clone(), 3)]);
        assert_eq!(first.len(), 1);
        assert_eq!(
            (ch.items[0].container, ch.items[0].slot, ch.items[0].count),
            (3, 0, 3)
        );
        let again = add_reward_items(gd, &mut ch, &[(code.clone(), u32::from(limit))]);
        assert_eq!(ch.items[0].count, limit);
        assert_eq!(again.len(), 2, "topped-up stack plus one new cell");
        assert_eq!(bag_item_count(&ch, &code), 3 + u32::from(limit));
        let taken = take_bag_items(&mut ch, &code, 3);
        assert_eq!(taken[0].count, 0, "smallest stack is emptied first");
        assert_eq!(bag_item_count(&ch, &code), u32::from(limit));
    }

    #[test]
    fn equipment_takes_one_cell_per_piece() {
        let gd = gd();
        let ch = hero();
        let code = gd.items.durabilities.keys().next().unwrap().clone();
        if gd.items.stack_limit(&code).is_none() {
            assert_eq!(slots_needed(gd, Some(&ch), &[(code, 3)]), 3);
        }
    }

    #[test]
    fn equip_slot_rules() {
        let gd = gd();
        let none = HashSet::new();
        assert_eq!(equip_slot_for("Waxew0000", &none), Some(WEAPON_RIGHT));
        assert_eq!(equip_slot_for("Ashi0001", &none), Some(WEAPON_LEFT));
        assert_eq!(equip_slot_for("WTof1N", &none), Some(WEAPON_RIGHT));
        assert!(fits_equip_slot(gd, "WTof50L", WEAPON_RIGHT));
        assert!(fits_equip_slot(gd, "Wshu1N", WEAPON_RIGHT));
        assert!(!fits_equip_slot(gd, "WTof50L", WEAPON_LEFT));
        assert_eq!(equip_slot_for("Abod0001", &none), Some(2));
        assert!(fits_equip_slot(gd, "Arin0001", 12));
        assert!(!fits_equip_slot(gd, "Arin0001", 2));
        assert_eq!(avatar_slot("CmagbodCash5"), Some(16));
        assert_eq!(avatar_slot("CderW1N814"), Some(21));
        let mut ch = hero();
        assert!(!mark_slot_unlocked(&ch, 23));
        ch.level = 30;
        assert!(mark_slot_unlocked(&ch, 25));
        assert!(!mark_slot_unlocked(&ch, 26));
        assert!(!mark_slot_unlocked(&ch, 28));
    }

    #[test]
    fn test_bags_fill_every_ui_slot() {
        let mut ch = hero();
        assert_eq!(grant_test_bags(&mut ch, TEST_BAG_CODE, 20), 5);
        assert_eq!(free_bag_slots(&ch), Some(100));
        assert!(ch.bags.iter().all(|b| b.bag_id != RESERVED_CONTAINER));
    }
}
