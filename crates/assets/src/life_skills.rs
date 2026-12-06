// SPDX-License-Identifier: AGPL-3.0-only
//! Fishing, gathering, crafting (making), life skills, and town GTargets.

use std::collections::HashMap;
use std::io;
use std::path::Path;

use crate::{parse_f32, parse_f64, parse_i32, parse_i64, read_tsv_rows};

#[derive(Debug, Clone)]
pub struct FishingSpotDef {
    pub id: String,
    pub target: String,
    pub proficiency_type: i32,
    pub max_time: i32,
    pub groups: String,
    pub add_groups: String,
}

#[derive(Debug, Clone)]
pub struct FishGroupEntry {
    pub item_code: String,
    pub count: u16,
    pub prob: f64,
}

#[derive(Debug, Clone)]
pub struct MakingRecipeDef {
    pub id: String,
    pub target: String,
    pub proficiency_type: i32,
    pub req_skill: i32,
    pub req_skill_lv: i32,
    pub req_proficiency: i32,
    pub buy_price: i64,
    pub success_rate: f64,
    pub req_items: String,
    pub items: String,
}

#[derive(Debug, Clone)]
pub struct GTargetSpawn {
    pub square: String,
    pub uid: i32,
    pub resource_num: i32,
    pub resource_idx: i32,
    pub layer: u32,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Default)]
pub struct LifeSkillAssets {
    pub fishing: HashMap<String, FishingSpotDef>,
    pub fish_groups: HashMap<String, Vec<FishGroupEntry>>,
    pub making: HashMap<String, MakingRecipeDef>,
    pub gtargets_by_square: HashMap<String, Vec<GTargetSpawn>>,
}

impl LifeSkillAssets {
    pub fn load(dir: &Path) -> io::Result<Self> {
        let mut out = Self::default();

        for row in read_tsv_rows(&dir.join("fishing.tsv"))? {
            if row.len() >= 5 {
                let target = row[1].clone();
                out.fishing.insert(
                    target.clone(),
                    FishingSpotDef {
                        id: row[0].clone(),
                        target,
                        proficiency_type: parse_i32(&row[2]),
                        max_time: parse_i32(&row[3]),
                        groups: row[4].clone(),
                        add_groups: row.get(5).cloned().unwrap_or_default(),
                    },
                );
            }
        }

        for row in read_tsv_rows(&dir.join("fish_groups.tsv"))? {
            if row.len() >= 4 {
                out.fish_groups
                    .entry(row[0].clone())
                    .or_default()
                    .push(FishGroupEntry {
                        item_code: row[1].clone(),
                        count: parse_i32(&row[2]).max(1) as u16,
                        prob: parse_f64(&row[3]),
                    });
            }
        }

        for row in read_tsv_rows(&dir.join("making.tsv"))? {
            if row.len() >= 12 {
                let id = row[0].clone();
                out.making.insert(
                    id.clone(),
                    MakingRecipeDef {
                        id,
                        target: row[1].clone(),
                        proficiency_type: parse_i32(&row[2]),
                        req_skill: parse_i32(&row[3]),
                        req_skill_lv: parse_i32(&row[4]),
                        req_proficiency: parse_i32(&row[5]),
                        buy_price: parse_i64(&row[6]),
                        success_rate: parse_f64(&row[7]),
                        req_items: row[10].clone(),
                        items: row[11].clone(),
                    },
                );
            }
        }

        for row in read_tsv_rows(&dir.join("gtargets.tsv"))? {
            if row.len() >= 7 {
                let sq = row[0].clone();
                out.gtargets_by_square
                    .entry(sq.clone())
                    .or_default()
                    .push(GTargetSpawn {
                        square: sq,
                        uid: parse_i32(&row[1]),
                        resource_num: parse_i32(&row[2]),
                        resource_idx: parse_i32(&row[3]),
                        layer: parse_i32(&row[4]).max(0) as u32,
                        x: parse_f32(&row[5]),
                        y: parse_f32(&row[6]),
                    });
            }
        }

        Ok(out)
    }
}
