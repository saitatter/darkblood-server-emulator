// SPDX-License-Identifier: AGPL-3.0-only
//! Server-wide state of the town GTargets (fishing holes, gathering nodes, crafting stations).
//!
//! A gathering node stays hidden until the server marks it active (`5125` on town load, `5126`
//! afterwards). Fishing holes and crafting stations are always active. `EnableRate` is read as the
//! share of nodes of one kind active at a time, `RegenSecond` as the delay before a depleted node
//! can return and `RegenProb` as the chance per check that an eligible node returns (assumptions:
//! the original server algorithm is unknown). `gather_respawn_time` scales `RegenSecond`.

use std::collections::{BTreeMap, HashMap};

use darkblood_assets::GameData;
use darkblood_assets::life_skills::{FISHING, GATHERING, MAKING, TargetKind};
use darkblood_protocol::hashing::jhash;
use darkblood_protocol::messages::system::TargetState;
use rand::Rng;
use rand::seq::SliceRandom;

/// Town square of a layer net id (high dword = `jhash(SquareID)`).
pub fn square_of_layer(gd: &GameData, layer_id: u64) -> Option<String> {
    let hi = (layer_id >> 32) as u32;
    gd.life_skills
        .town_targets
        .keys()
        .find(|sq| jhash(sq) == hi)
        .cloned()
}

fn state(uid: i32, active: bool) -> TargetState {
    TargetState {
        target_uid: uid,
        is_active: active,
        is_jackpot: false,
    }
}

#[derive(Debug, Default)]
pub struct LifeTargetState {
    targets: HashMap<String, BTreeMap<i32, TargetKind>>,
    active: HashMap<String, BTreeMap<i32, bool>>,
    depleted: HashMap<(String, i32), f64>,
    last_check: HashMap<(String, String), f64>,
}

fn quota(rate: f64, count: usize) -> usize {
    if count == 0 {
        0
    } else {
        count.min(((rate * count as f64).ceil() as usize).max(1))
    }
}

fn groups(targets: &BTreeMap<i32, TargetKind>) -> BTreeMap<String, Vec<i32>> {
    let mut out: BTreeMap<String, Vec<i32>> = BTreeMap::new();
    for (&uid, kind) in targets {
        if kind.kind == GATHERING {
            out.entry(kind.id.clone()).or_default().push(uid);
        }
    }
    out
}

impl LifeTargetState {
    fn square(&mut self, gd: &GameData, square: &str, now: f64) -> &mut BTreeMap<i32, bool> {
        if !self.active.contains_key(square) {
            let targets: BTreeMap<i32, TargetKind> = gd
                .life_skills
                .town_targets
                .get(square)
                .map(|l| l.iter().cloned().collect())
                .unwrap_or_default();
            let mut active: BTreeMap<i32, bool> = targets
                .iter()
                .map(|(&uid, k)| (uid, k.kind == FISHING || k.kind == MAKING))
                .collect();
            let mut rng = rand::thread_rng();
            for (id, uids) in groups(&targets) {
                let rate = targets[&uids[0]].enable_rate;
                for &uid in uids.choose_multiple(&mut rng, quota(rate, uids.len())) {
                    active.insert(uid, true);
                }
                self.last_check.insert((square.to_owned(), id), now);
            }
            self.targets.insert(square.to_owned(), targets);
            self.active.insert(square.to_owned(), active);
        }
        self.active.get_mut(square).expect("inserted")
    }

    /// Every target of the square with its active flag (`5125`).
    pub fn states(&mut self, gd: &GameData, square: &str, now: f64) -> Vec<TargetState> {
        self.square(gd, square, now)
            .iter()
            .map(|(&uid, &a)| state(uid, a))
            .collect()
    }

    pub fn target(
        &mut self,
        gd: &GameData,
        square: &str,
        uid: i32,
        now: f64,
    ) -> Option<TargetKind> {
        self.square(gd, square, now);
        self.targets.get(square)?.get(&uid).cloned()
    }

    pub fn is_active(&mut self, gd: &GameData, square: &str, uid: i32, now: f64) -> bool {
        self.square(gd, square, now)
            .get(&uid)
            .copied()
            .unwrap_or(false)
    }

    /// Mark a gathered node inactive; `None` when it was not an active gathering node.
    pub fn deplete(
        &mut self,
        gd: &GameData,
        square: &str,
        uid: i32,
        now: f64,
    ) -> Option<TargetState> {
        let gathering = {
            self.square(gd, square, now);
            self.targets[square]
                .get(&uid)
                .is_some_and(|k| k.kind == GATHERING)
        };
        let active = self.active.get_mut(square)?;
        if !active.get(&uid).copied().unwrap_or(false) || !gathering {
            return None;
        }
        active.insert(uid, false);
        self.depleted.insert((square.to_owned(), uid), now);
        Some(state(uid, false))
    }

    /// Bring back depleted nodes whose check is due: `{square: changed states}`.
    pub fn regenerate(
        &mut self,
        respawn_scale: f64,
        now: f64,
    ) -> BTreeMap<String, Vec<TargetState>> {
        let mut changes: BTreeMap<String, Vec<TargetState>> = BTreeMap::new();
        let mut rng = rand::thread_rng();
        let squares: Vec<String> = self.active.keys().cloned().collect();
        for square in squares {
            let targets = &self.targets[&square];
            for (id, uids) in groups(targets) {
                let kind = &targets[&uids[0]];
                let delay = kind.regen_second * respawn_scale;
                let key = (square.clone(), id.clone());
                if now
                    - self
                        .last_check
                        .get(&key)
                        .copied()
                        .unwrap_or(f64::NEG_INFINITY)
                    < delay.max(1.0)
                {
                    continue;
                }
                self.last_check.insert(key, now);
                let active = self.active.get_mut(&square).expect("square");
                let on = uids.iter().filter(|u| active[u]).count();
                let mut missing = quota(kind.enable_rate, uids.len()) as i64 - on as i64;
                let mut eligible: Vec<i32> = uids
                    .iter()
                    .copied()
                    .filter(|u| {
                        !active[u]
                            && now
                                - self
                                    .depleted
                                    .get(&(square.clone(), *u))
                                    .copied()
                                    .unwrap_or(0.0)
                                >= delay
                    })
                    .collect();
                eligible.shuffle(&mut rng);
                for uid in eligible {
                    if missing <= 0 {
                        break;
                    }
                    if rng.r#gen::<f64>() < kind.regen_prob {
                        active.insert(uid, true);
                        self.depleted.remove(&(square.clone(), uid));
                        missing -= 1;
                        changes
                            .entry(square.clone())
                            .or_default()
                            .push(state(uid, true));
                    }
                }
            }
        }
        changes
    }
}
