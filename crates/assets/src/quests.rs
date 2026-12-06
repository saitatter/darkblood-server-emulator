// SPDX-License-Identifier: AGPL-3.0-only
//! Quest definitions, mission chains, item groups, subclass promotions, and trial skills.

use std::collections::HashMap;
use std::io;
use std::path::Path;

use darkblood_protocol::jhash;

use crate::{parse_i32, parse_i64, parse_u32, read_tsv_rows};

#[derive(Debug, Clone)]
pub struct QuestDef {
    pub quest_id: String,
    pub quest_hash: u32,
    pub exp: i64,
    pub gold: i64,
    pub gp: i32,
    pub offer_group: String,
    pub reward_group: String,
    pub select_group: String,
}

#[derive(Debug, Clone)]
pub struct QuestMissionDef {
    pub mission_id: String,
    pub mission_type: i32,
    pub target_id: String,
    pub target_hash: u32,
    pub target_value: u32,
}

#[derive(Debug, Clone)]
pub struct QuestItemGroupEntry {
    pub item_code: String,
    pub field2: i32,
    pub count: u16,
}

#[derive(Debug, Clone, Default)]
pub struct QuestAssets {
    pub quests: HashMap<u32, QuestDef>,
    pub chains: HashMap<u32, Vec<String>>,
    pub missions: HashMap<String, QuestMissionDef>,
    pub item_groups: HashMap<String, Vec<QuestItemGroupEntry>>,
    pub promotions: HashMap<u32, u8>,
    pub temp_skills_by_hash: HashMap<u32, u16>,
}

impl QuestAssets {
    pub fn load(dir: &Path) -> io::Result<Self> {
        let mut out = Self::default();

        for row in read_tsv_rows(&dir.join("quests.tsv"))? {
            if row.len() >= 4 {
                let id = row[0].clone();
                let hash = jhash(&id);
                out.quests.insert(
                    hash,
                    QuestDef {
                        quest_id: id,
                        quest_hash: hash,
                        exp: parse_i64(&row[1]),
                        gold: parse_i64(&row[2]),
                        gp: parse_i32(&row[3]),
                        offer_group: row.get(4).cloned().unwrap_or_default(),
                        reward_group: row.get(5).cloned().unwrap_or_default(),
                        select_group: row.get(6).cloned().unwrap_or_default(),
                    },
                );
            }
        }

        for row in read_tsv_rows(&dir.join("quest_chains.tsv"))? {
            if row.len() >= 3 {
                let qhash = jhash(&row[0]);
                out.chains.entry(qhash).or_default().push(row[2].clone());
            }
        }

        for row in read_tsv_rows(&dir.join("quest_missions.tsv"))? {
            if row.len() >= 4 {
                let mid = row[0].clone();
                let target_id = row[2].clone();
                let target_hash = jhash(&target_id);
                out.missions.insert(
                    mid.clone(),
                    QuestMissionDef {
                        mission_id: mid,
                        mission_type: parse_i32(&row[1]),
                        target_id,
                        target_hash,
                        target_value: parse_u32(&row[3]),
                    },
                );
            }
        }

        for row in read_tsv_rows(&dir.join("quest_item_groups.tsv"))? {
            if row.len() >= 4 {
                out.item_groups
                    .entry(row[0].clone())
                    .or_default()
                    .push(QuestItemGroupEntry {
                        item_code: row[1].clone(),
                        field2: parse_i32(&row[2]),
                        count: parse_i32(&row[3]).max(1) as u16,
                    });
            }
        }

        for row in read_tsv_rows(&dir.join("quest_promotions.tsv"))? {
            if row.len() >= 2 {
                out.promotions
                    .insert(jhash(&row[0]), parse_i32(&row[1]) as u8);
            }
        }

        for row in read_tsv_rows(&dir.join("quest_temp_skills.tsv"))? {
            if row.len() >= 3 {
                out.temp_skills_by_hash
                    .insert(parse_u32(&row[1]), parse_i32(&row[2]) as u16);
            }
        }

        Ok(out)
    }
}
