// SPDX-License-Identifier: AGPL-3.0-only
//! Monsters, dungeon maps/gates/rewards/entry rules, loot tables, money drops, and waypoints.

use std::collections::HashMap;
use std::io;
use std::path::Path;

use darkblood_protocol::jhash;

use crate::{parse_f32, parse_f64, parse_i32, read_tsv_rows};

#[derive(Debug, Clone)]
pub struct MonsterDef {
    pub monster_id: String,
    pub hp: f32,
    pub level: u16,
    pub exp: f32,
    pub drop_count: u8,
}

#[derive(Debug, Clone)]
pub struct DungeonMapDef {
    pub map_id: String,
    pub dungeon_id: String,
    pub difficulty: u8,
    pub quest_link: String,
    pub same_as: String,
}

#[derive(Debug, Clone)]
pub struct DungeonEntryRule {
    pub map_id: String,
    pub dungeon_id: String,
    pub enter_item_id: String,
    pub enter_item_amount: u16,
    pub enter_limit: i32,
    pub clear_limit: i32,
    pub is_citadel: bool,
}

#[derive(Debug, Clone)]
pub struct WaypointDef {
    pub square: String,
    pub layer: u32,
    pub id: String,
    pub id_hash: u32,
    pub name: String,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone)]
pub struct LootRule {
    pub mon_id: String,
    pub looting_id: String,
    pub prob: f64,
    pub ave_hp: f64,
    pub adjust_hp: bool,
    pub rotate: u32,
}

#[derive(Debug, Clone)]
pub struct LootItemDef {
    pub one_item: String,
    pub groups: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct WorldAssets {
    pub monsters: HashMap<u32, MonsterDef>,
    pub map_gates: HashMap<String, Vec<String>>,
    pub dungeon_maps: HashMap<String, DungeonMapDef>,
    pub dungeon_entry_rules: HashMap<String, DungeonEntryRule>,
    pub money_drops: HashMap<String, (f64, f64)>,
    pub looting_monsters: HashMap<String, Vec<LootRule>>,
    pub looting_items: HashMap<String, LootItemDef>,
    pub looting_groups: HashMap<String, Vec<String>>,
    pub waypoints: Vec<WaypointDef>,
    pub waypoint_costs: HashMap<(String, String), i32>,
    pub waypoint_level_ratios: HashMap<u16, f64>,
}

impl WorldAssets {
    pub fn load(dir: &Path) -> io::Result<Self> {
        let mut out = Self::default();

        for row in read_tsv_rows(&dir.join("monsters.tsv"))? {
            if row.len() >= 5 {
                let id = row[0].clone();
                out.monsters.insert(
                    jhash(&id),
                    MonsterDef {
                        monster_id: id,
                        hp: parse_f32(&row[1]),
                        level: parse_i32(&row[2]).max(1) as u16,
                        exp: parse_f32(&row[3]),
                        drop_count: parse_i32(&row[4]).max(0) as u8,
                    },
                );
            }
        }

        for row in read_tsv_rows(&dir.join("map_gates.tsv"))? {
            if row.len() >= 2 {
                let list = row[1]
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .collect();
                out.map_gates.insert(row[0].clone(), list);
            }
        }

        for row in read_tsv_rows(&dir.join("dungeon_maps.tsv"))? {
            if row.len() >= 3 {
                let map_id = row[0].clone();
                out.dungeon_maps.insert(
                    map_id.clone(),
                    DungeonMapDef {
                        map_id,
                        dungeon_id: row[1].clone(),
                        difficulty: parse_i32(&row[2]).max(0) as u8,
                        quest_link: row.get(3).cloned().unwrap_or_default(),
                        same_as: row.get(4).cloned().unwrap_or_default(),
                    },
                );
            }
        }

        for row in read_tsv_rows(&dir.join("dungeon_entry_rules.tsv"))? {
            if row.len() >= 7 {
                let map_id = row[0].clone();
                out.dungeon_entry_rules.insert(
                    map_id.clone(),
                    DungeonEntryRule {
                        map_id,
                        dungeon_id: row[1].clone(),
                        enter_item_id: row[2].clone(),
                        enter_item_amount: parse_i32(&row[3]).max(0) as u16,
                        enter_limit: parse_i32(&row[4]),
                        clear_limit: parse_i32(&row[5]),
                        is_citadel: row[6] == "1",
                    },
                );
            }
        }

        for row in read_tsv_rows(&dir.join("money_drops.tsv"))? {
            if row.len() >= 3 {
                out.money_drops
                    .insert(row[0].clone(), (parse_f64(&row[1]), parse_f64(&row[2])));
            }
        }

        for row in read_tsv_rows(&dir.join("looting_monsters.tsv"))? {
            if row.len() >= 7 {
                out.looting_monsters
                    .entry(row[0].clone())
                    .or_default()
                    .push(LootRule {
                        mon_id: row[1].clone(),
                        looting_id: row[2].clone(),
                        prob: parse_f64(&row[3]),
                        ave_hp: parse_f64(&row[4]),
                        adjust_hp: row[5] == "1",
                        rotate: parse_i32(&row[6]).max(1) as u32,
                    });
            }
        }

        for row in read_tsv_rows(&dir.join("looting_items.tsv"))? {
            if !row.is_empty() {
                let groups = row
                    .get(2)
                    .map(|s| {
                        s.split(',')
                            .filter(|v| !v.is_empty())
                            .map(str::to_owned)
                            .collect()
                    })
                    .unwrap_or_default();
                out.looting_items.insert(
                    row[0].clone(),
                    LootItemDef {
                        one_item: row.get(1).cloned().unwrap_or_default(),
                        groups,
                    },
                );
            }
        }

        for row in read_tsv_rows(&dir.join("looting_groups.tsv"))? {
            if row.len() >= 2 {
                let items = row[1]
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .collect();
                out.looting_groups.insert(row[0].clone(), items);
            }
        }

        for row in read_tsv_rows(&dir.join("waypoints.tsv"))? {
            if row.len() >= 6 {
                let id = row[2].clone();
                let id_hash = jhash(&id);
                out.waypoints.push(WaypointDef {
                    square: row[0].clone(),
                    layer: parse_i32(&row[1]).max(0) as u32,
                    id,
                    id_hash,
                    name: row[3].clone(),
                    x: parse_f32(&row[4]),
                    y: parse_f32(&row[5]),
                });
            }
        }

        for row in read_tsv_rows(&dir.join("waypoint_costs.tsv"))? {
            if row.len() >= 3 {
                out.waypoint_costs
                    .insert((row[0].clone(), row[1].clone()), parse_i32(&row[2]));
            }
        }

        for row in read_tsv_rows(&dir.join("waypoint_level_ratios.tsv"))? {
            if row.len() >= 2 {
                out.waypoint_level_ratios
                    .insert(parse_i32(&row[0]) as u16, parse_f64(&row[1]));
            }
        }

        Ok(out)
    }
}
