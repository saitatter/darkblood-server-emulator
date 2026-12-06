// SPDX-License-Identifier: AGPL-3.0-only
//! Item fields, durabilities, stack limits, equipment index, dyes, mounts, runes, and random boxes.

use std::collections::{HashMap, HashSet};
use std::io;
use std::path::Path;

use darkblood_protocol::jhash;

use crate::{parse_f32, parse_f64, parse_i32, parse_i64, read_tsv_rows};

#[derive(Debug, Clone, Copy, Default)]
pub struct ItemFields {
    pub buy_price: i64,
    pub sell_price: i64,
    pub bag_size: u16,
    pub repair_price: i64,
}

#[derive(Debug, Clone)]
pub struct EquipIndexRow {
    pub item_id: String,
    pub grade: i32,
    pub demand_lv: u16,
    pub demand_class: String,
    pub demand_bclass: String,
}

#[derive(Debug, Clone)]
pub struct DyeItemDef {
    pub kind: String,
    pub pattern: i32,
}

#[derive(Debug, Clone)]
pub struct MountItemDef {
    pub ride_code: String,
    pub valid_hours: i32,
}

#[derive(Debug, Clone)]
pub struct MarkItemDef {
    pub kind: i32,
    pub adj_value: String,
}

#[derive(Debug, Clone)]
pub struct RandomBoxState {
    pub prob: f64,
    pub groups: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct RandomBoxGroupEntry {
    pub item_code: String,
    pub count: u16,
}

#[derive(Debug, Clone)]
pub struct RandomBoxCriteria {
    pub base_class: i32,
    pub item_type: u8,
    pub lv_min: u16,
    pub lv_max: u16,
    pub grades: Vec<(f64, i32)>,
}

#[derive(Debug, Clone, Default)]
pub struct ItemAssets {
    pub fields: HashMap<String, ItemFields>,
    pub durabilities: HashMap<String, f32>,
    pub overlap_by_prefix: HashMap<String, u16>,
    pub equip_index: HashMap<String, EquipIndexRow>,
    pub dye_items: HashMap<String, DyeItemDef>,
    pub mount_items: HashMap<String, MountItemDef>,
    pub mark_items: HashMap<String, MarkItemDef>,
    pub mark_penalties: Vec<String>,
    pub untradeable: HashSet<String>,
    pub random_attr_items: HashMap<String, String>,
    pub random_attr_groups: HashMap<String, Vec<Vec<String>>>,
    pub random_box_states: HashMap<String, Vec<RandomBoxState>>,
    pub random_box_groups: HashMap<String, Vec<RandomBoxGroupEntry>>,
    pub random_box_criteria: HashMap<String, RandomBoxCriteria>,
    pub code_by_hash: HashMap<u32, String>,
}

impl ItemAssets {
    pub fn load(dir: &Path) -> io::Result<Self> {
        let mut out = Self::default();

        for row in read_tsv_rows(&dir.join("item_fields.tsv"))? {
            if row.len() >= 5 {
                let id = row[0].clone();
                out.code_by_hash.insert(jhash(&id), id.clone());
                out.fields.insert(
                    id,
                    ItemFields {
                        buy_price: parse_i64(&row[1]),
                        sell_price: parse_i64(&row[2]),
                        bag_size: parse_i32(&row[3]).max(0) as u16,
                        repair_price: parse_i64(&row[4]),
                    },
                );
            }
        }

        for row in read_tsv_rows(&dir.join("item_durabilities.tsv"))? {
            if row.len() >= 2 {
                out.durabilities.insert(row[0].clone(), parse_f32(&row[1]));
            }
        }

        for row in read_tsv_rows(&dir.join("item_overlap.tsv"))? {
            if row.len() >= 2 {
                out.overlap_by_prefix
                    .insert(row[0].clone(), parse_i32(&row[1]).max(1) as u16);
            }
        }

        for row in read_tsv_rows(&dir.join("equip_index.tsv"))? {
            if row.len() >= 5 {
                let id = row[0].clone();
                out.code_by_hash.insert(jhash(&id), id.clone());
                out.equip_index.insert(
                    id.clone(),
                    EquipIndexRow {
                        item_id: id,
                        grade: parse_i32(&row[1]),
                        demand_lv: parse_i32(&row[2]).max(0) as u16,
                        demand_class: row[3].clone(),
                        demand_bclass: row[4].clone(),
                    },
                );
            }
        }

        for row in read_tsv_rows(&dir.join("dye_items.tsv"))? {
            if row.len() >= 3 {
                out.dye_items.insert(
                    row[0].clone(),
                    DyeItemDef {
                        kind: row[1].clone(),
                        pattern: parse_i32(&row[2]),
                    },
                );
            }
        }

        for row in read_tsv_rows(&dir.join("mount_items.tsv"))? {
            if row.len() >= 3 {
                out.mount_items.insert(
                    row[0].clone(),
                    MountItemDef {
                        ride_code: row[1].clone(),
                        valid_hours: parse_i32(&row[2]),
                    },
                );
            }
        }

        for row in read_tsv_rows(&dir.join("mark_items.tsv"))? {
            if row.len() >= 3 {
                out.mark_items.insert(
                    row[0].clone(),
                    MarkItemDef {
                        kind: parse_i32(&row[1]),
                        adj_value: row[2].clone(),
                    },
                );
            }
        }

        for row in read_tsv_rows(&dir.join("mark_penalties.tsv"))? {
            if !row.is_empty() {
                out.mark_penalties.push(row[0].clone());
            }
        }

        for row in read_tsv_rows(&dir.join("untradeable_items.tsv"))? {
            if !row.is_empty() {
                out.untradeable.insert(row[0].clone());
            }
        }

        for row in read_tsv_rows(&dir.join("random_attribute_items.tsv"))? {
            if row.len() >= 2 {
                out.random_attr_items.insert(row[0].clone(), row[1].clone());
            }
        }

        for row in read_tsv_rows(&dir.join("random_attribute_groups.tsv"))? {
            if row.len() >= 3 {
                let effects: Vec<String> = row[2]
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .collect();
                out.random_attr_groups
                    .entry(row[0].clone())
                    .or_default()
                    .push(effects);
            }
        }

        for row in read_tsv_rows(&dir.join("random_box_states.tsv"))? {
            if row.len() >= 3 {
                let groups: Vec<String> = row[2]
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .collect();
                out.random_box_states
                    .entry(row[0].clone())
                    .or_default()
                    .push(RandomBoxState {
                        prob: parse_f64(&row[1]),
                        groups,
                    });
            }
        }

        for row in read_tsv_rows(&dir.join("random_box_groups.tsv"))? {
            if row.len() >= 3 {
                out.random_box_groups
                    .entry(row[0].clone())
                    .or_default()
                    .push(RandomBoxGroupEntry {
                        item_code: row[1].clone(),
                        count: parse_i32(&row[2]).max(1) as u16,
                    });
            }
        }

        if let Ok(rows) = read_tsv_rows(&dir.join("random_box_criteria.tsv")) {
            for row in rows {
                if row.len() >= 6 {
                    let mut grades = Vec::new();
                    for pair in row[5].split(',') {
                        if let Some((p, g)) = pair.split_once(':') {
                            let prob = parse_f64(p);
                            let grade = parse_i32(g);
                            if prob > 0.0 {
                                grades.push((prob, grade));
                            }
                        }
                    }
                    out.random_box_criteria.insert(
                        row[0].clone(),
                        RandomBoxCriteria {
                            base_class: parse_i32(&row[1]),
                            item_type: parse_i32(&row[2]).max(0) as u8,
                            lv_min: parse_i32(&row[3]).max(0) as u16,
                            lv_max: parse_i32(&row[4]).max(0) as u16,
                            grades,
                        },
                    );
                }
            }
        }

        Ok(out)
    }

    pub fn max_durability(&self, code: &str) -> f32 {
        self.durabilities.get(code).copied().unwrap_or(100.0)
    }

    pub fn max_stack(&self, code: &str) -> u16 {
        if code.len() >= 4
            && let Some(&n) = self.overlap_by_prefix.get(&code[..4])
        {
            return n;
        }
        1
    }

    pub fn bag_capacity(&self, code: &str) -> u16 {
        self.fields
            .get(code)
            .map(|f| f.bag_size)
            .filter(|&n| n > 0)
            .unwrap_or(24)
    }

    pub fn resolve_hash(&self, hash: u32) -> Option<&str> {
        self.code_by_hash.get(&hash).map(String::as_str)
    }
}
