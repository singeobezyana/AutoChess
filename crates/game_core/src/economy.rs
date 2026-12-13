use hexx::Hex;
use rand::Rng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::blessings::BlessingId;
use crate::board::{is_player_deploy_hex, offset_to_hex};
use crate::combat::{Team, UnitPlacement};
use crate::config::GameConfig;
use crate::formation::FormationAnalysis;
use crate::items::ItemId;
use crate::synergy::TeamSynergies;

pub const BENCH_SLOTS: usize = 8;
pub const SHOP_SLOTS: usize = 5;
pub const MAX_LEVEL: u8 = 9;
pub const MAX_ITEMS_PER_UNIT: usize = 3;

/// A persistent unit owned by a player (either on board or on bench).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OwnedUnit {
    pub instance_id: u32,
    pub unit_def_id: String,
    pub star: u8,
    pub items: Vec<ItemId>,
}

/// Outcome of a combat round for economy & streak calculation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RoundOutcome {
    Win,
    Loss,
}

/// Where an owned unit sits during the Prep phase.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnitLocation {
    Bench(usize),
    Board(Hex),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShopOffer {
    pub unit_def_id: String,
    pub cost: u8,
    pub purchased: bool,
}

/// Complete authoritative player economy, board, bench, shop & item state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerState {
    pub player_id: u32,
    pub name: String,
    pub hp: i32,
    pub gold: i32,
    pub level: u8,
    pub xp: u32,
    pub round: u32,
    pub win_streak: u32,
    pub loss_streak: u32,
    pub next_instance_id: u32,

    pub bench: [Option<OwnedUnit>; BENCH_SLOTS],
    pub board: Vec<(Hex, OwnedUnit)>,
    pub shop: Vec<ShopOffer>,
    pub item_bag: Vec<ItemId>,
    pub blessings: Vec<BlessingId>,
    pub bonus_board_slots: usize,
    pub max_interest_cap: i32,
}

impl PlayerState {
    pub fn new(player_id: u32, name: impl Into<String>) -> Self {
        Self {
            player_id,
            name: name.into(),
            hp: 100,
            gold: 10,
            level: 3,
            xp: 0,
            round: 1,
            win_streak: 0,
            loss_streak: 0,
            next_instance_id: 1,
            bench: Default::default(),
            board: Vec::new(),
            shop: Vec::new(),
            item_bag: vec![ItemId::MetalOrb, ItemId::WaterOrb],
            blessings: Vec::new(),
            bonus_board_slots: 0,
            max_interest_cap: 5,
        }
    }

    pub fn xp_to_next_level(&self) -> u32 {
        match self.level {
            1..=2 => 2,
            3 => 4,
            4 => 8,
            5 => 16,
            6 => 24,
            7 => 36,
            8 => 52,
            _ => 999,
        }
    }

    pub fn max_board_units(&self) -> usize {
        usize::from(self.level) + self.bonus_board_slots
    }

    /// Apply a chosen Roguelike Blessing to this player (immediate economy/item/cap bonuses + combat record).
    pub fn apply_blessing(&mut self, blessing: BlessingId, rng: &mut ChaCha8Rng) {
        if self.blessings.contains(&blessing) {
            return;
        }
        self.blessings.push(blessing);
        match blessing {
            BlessingId::GoldenInterest => {
                self.gold += 12;
                self.max_interest_cap = 8;
            }
            BlessingId::MasterSmith => {
                for _ in 0..2 {
                    let orb = ItemId::BASE_ORBS[rng.gen_range(0..5)];
                    self.item_bag.push(orb);
                }
            }
            BlessingId::TacticianCrown => {
                self.bonus_board_slots += 1;
            }
            _ => {}
        }
    }

    pub fn is_alive(&self) -> bool {
        self.hp > 0
    }

    /// Roll 5 fresh shop offers using deterministic ChaCha8Rng and level-based cost odds.
    pub fn roll_shop(&mut self, config: &GameConfig, rng: &mut ChaCha8Rng) {
        self.shop.clear();
        let odds = tier_odds_for_level(self.level);

        for _ in 0..SHOP_SLOTS {
            let roll: u32 = rng.gen_range(0..100);
            let mut acc = 0;
            let mut target_cost = 1u8;
            for (i, &w) in odds.iter().enumerate() {
                acc += w;
                if roll < acc {
                    target_cost = (i + 1) as u8;
                    break;
                }
            }

            let candidates: Vec<_> = config
                .unit_list
                .iter()
                .filter(|u| u.cost == target_cost)
                .collect();
            let chosen = if candidates.is_empty() {
                &config.unit_list[rng.gen_range(0..config.unit_list.len())]
            } else {
                candidates[rng.gen_range(0..candidates.len())]
            };

            self.shop.push(ShopOffer {
                unit_def_id: chosen.id.clone(),
                cost: chosen.cost,
                purchased: false,
            });
        }
    }

    /// Pay 2 gold to refresh the shop.
    pub fn refresh_shop(&mut self, config: &GameConfig, rng: &mut ChaCha8Rng) -> Result<(), &'static str> {
        if self.gold < 2 {
            return Err("Not enough gold (need 2g)");
        }
        self.gold -= 2;
        self.roll_shop(config, rng);
        Ok(())
    }

    /// Pay 4 gold for +4 XP, leveling up automatically.
    pub fn buy_xp(&mut self) -> Result<(), &'static str> {
        if self.level >= MAX_LEVEL {
            return Err("Already max level");
        }
        if self.gold < 4 {
            return Err("Not enough gold (need 4g)");
        }
        self.gold -= 4;
        self.add_xp(4);
        Ok(())
    }

    pub fn add_xp(&mut self, amount: u32) {
        if self.level >= MAX_LEVEL {
            return;
        }
        self.xp += amount;
        while self.level < MAX_LEVEL {
            let needed = self.xp_to_next_level();
            if self.xp >= needed {
                self.xp -= needed;
                self.level += 1;
            } else {
                break;
            }
        }
    }

    /// Buy a shop slot, placing it on bench (or board if empty bench? No, standard bench, or auto-merge if 3-of-a-kind!).
    pub fn buy_shop_slot(&mut self, slot_idx: usize) -> Result<u32, &'static str> {
        let Some(offer) = self.shop.get(slot_idx) else {
            return Err("Invalid shop slot");
        };
        if offer.purchased {
            return Err("Already purchased");
        }
        if self.gold < offer.cost as i32 {
            return Err("Not enough gold");
        }

        let unit_def_id = offer.unit_def_id.clone();
        let cost = offer.cost as i32;

        // Check if bench has a free slot OR if buying triggers an immediate 3-of-a-kind upgrade
        let free_bench = self.bench.iter().position(|s| s.is_none());
        let same_1star_count = self.count_units(&unit_def_id, 1);

        if free_bench.is_none() && same_1star_count < 2 {
            return Err("Bench is full");
        }

        self.gold -= cost;
        self.shop[slot_idx].purchased = true;

        let instance_id = self.next_instance_id;
        self.next_instance_id += 1;
        let new_unit = OwnedUnit {
            instance_id,
            unit_def_id,
            star: 1,
            items: Vec::new(),
        };

        if let Some(idx) = free_bench {
            self.bench[idx] = Some(new_unit);
            self.try_auto_combine();
        } else {
            // Merge directly into existing copies
            self.merge_incoming_unit(new_unit);
            self.try_auto_combine();
        }

        Ok(instance_id)
    }

    /// Move or swap a unit between bench and board (only valid player deploy hexes).
    pub fn move_unit(&mut self, from: UnitLocation, to: UnitLocation) -> Result<(), &'static str> {
        if from == to {
            return Ok(());
        }
        if let UnitLocation::Board(hex) = to {
            if !is_player_deploy_hex(hex) {
                return Err("Can only deploy on your half of the hex board");
            }
        }

        match (from, to) {
            (UnitLocation::Bench(bi), UnitLocation::Board(hex)) => {
                if bi >= BENCH_SLOTS || self.bench[bi].is_none() {
                    return Err("Empty bench slot");
                }
                if let Some(pos) = self.board.iter().position(|(h, _)| *h == hex) {
                    // Swap bench unit with board unit
                    let Some(bench_unit) = self.bench[bi].take() else {
                        return Err("Empty bench slot");
                    };
                    let board_unit = std::mem::replace(&mut self.board[pos].1, bench_unit);
                    self.bench[bi] = Some(board_unit);
                } else {
                    if self.board.len() >= self.max_board_units() {
                        return Err("Board unit cap reached (level up!)");
                    }
                    let Some(bench_unit) = self.bench[bi].take() else {
                        return Err("Empty bench slot");
                    };
                    self.board.push((hex, bench_unit));
                }
            }
            (UnitLocation::Board(hex), UnitLocation::Bench(bi)) => {
                if bi >= BENCH_SLOTS {
                    return Err("Invalid bench slot");
                }
                let Some(pos) = self.board.iter().position(|(h, _)| *h == hex) else {
                    return Err("No unit at source hex");
                };
                if let Some(bench_unit) = self.bench[bi].take() {
                    let board_unit = std::mem::replace(&mut self.board[pos].1, bench_unit);
                    self.bench[bi] = Some(board_unit);
                } else {
                    let (_, board_unit) = self.board.remove(pos);
                    self.bench[bi] = Some(board_unit);
                }
            }
            (UnitLocation::Board(h1), UnitLocation::Board(h2)) => {
                let Some(p1) = self.board.iter().position(|(h, _)| *h == h1) else {
                    return Err("No unit at source hex");
                };
                if let Some(p2) = self.board.iter().position(|(h, _)| *h == h2) {
                    self.board[p1].0 = h2;
                    self.board[p2].0 = h1;
                } else {
                    self.board[p1].0 = h2;
                }
            }
            (UnitLocation::Bench(b1), UnitLocation::Bench(b2)) => {
                if b1 >= BENCH_SLOTS || b2 >= BENCH_SLOTS {
                    return Err("Invalid bench slot");
                }
                self.bench.swap(b1, b2);
            }
        }
        Ok(())
    }

    /// Sell a unit and return its equipped items to `item_bag`.
    pub fn sell_unit(&mut self, loc: UnitLocation, config: &GameConfig) -> Result<i32, &'static str> {
        let unit = match loc {
            UnitLocation::Bench(bi) => self.bench.get_mut(bi).and_then(|s| s.take()),
            UnitLocation::Board(hex) => self
                .board
                .iter()
                .position(|(h, _)| *h == hex)
                .map(|p| self.board.remove(p).1),
        };
        let Some(u) = unit else {
            return Err("No unit to sell");
        };
        let base_cost = config.unit(&u.unit_def_id).map(|d| d.cost as i32).unwrap_or(1);
        let refund = match u.star {
            1 => base_cost,
            2 => (base_cost * 3).saturating_sub(1).max(base_cost),
            _ => base_cost * 6,
        };
        self.gold += refund;
        self.item_bag.extend(u.items);
        Ok(refund)
    }

    /// Combine two base orbs in `item_bag` by their indices into a high-tier item.
    pub fn craft_items(&mut self, idx_a: usize, idx_b: usize) -> Result<ItemId, &'static str> {
        if idx_a == idx_b || idx_a >= self.item_bag.len() || idx_b >= self.item_bag.len() {
            return Err("Invalid item indices");
        }
        let a = self.item_bag[idx_a];
        let b = self.item_bag[idx_b];
        let Some(result) = ItemId::combine(a, b) else {
            return Err("Only two base Five-Element Orbs can be combined");
        };
        let (hi, lo) = if idx_a > idx_b {
            (idx_a, idx_b)
        } else {
            (idx_b, idx_a)
        };
        self.item_bag.remove(hi);
        self.item_bag.remove(lo);
        self.item_bag.push(result);
        Ok(result)
    }

    /// Equip an item from `item_bag` onto a unit; if the unit already holds a base orb
    /// and the incoming item is also a base orb, they auto-combine on the unit!
    pub fn equip_item(&mut self, bag_idx: usize, loc: UnitLocation) -> Result<ItemId, &'static str> {
        if bag_idx >= self.item_bag.len() {
            return Err("Invalid item bag index");
        }
        let item = self.item_bag[bag_idx];
        let unit = match loc {
            UnitLocation::Bench(bi) => self.bench.get_mut(bi).and_then(|s| s.as_mut()),
            UnitLocation::Board(hex) => self
                .board
                .iter_mut()
                .find(|(h, _)| *h == hex)
                .map(|(_, u)| u),
        };
        let Some(u) = unit else {
            return Err("Target unit not found");
        };

        // Check auto-combine on unit
        if item.is_base_orb() {
            if let Some(pos) = u.items.iter().position(|existing| existing.is_base_orb()) {
                if let Some(combined) = ItemId::combine(u.items[pos], item) {
                    u.items[pos] = combined;
                    self.item_bag.remove(bag_idx);
                    return Ok(combined);
                }
            }
        }

        if u.items.len() >= MAX_ITEMS_PER_UNIT {
            return Err("Unit item slots full (max 3)");
        }
        self.item_bag.remove(bag_idx);
        u.items.push(item);
        Ok(item)
    }

    /// Grant end-of-round gold (5 base + interest up to 5 + streak bonus) + 2 XP + free shop roll.
    pub fn grant_round_income(
        &mut self,
        outcome: RoundOutcome,
        config: &GameConfig,
        rng: &mut ChaCha8Rng,
    ) {
        let won = outcome == RoundOutcome::Win;
        if won {
            self.win_streak += 1;
            self.loss_streak = 0;
        } else {
            self.loss_streak += 1;
            self.win_streak = 0;
        }
        let interest = (self.gold / 10).min(self.max_interest_cap);
        let streak = self.win_streak.max(self.loss_streak);
        let streak_bonus = match streak {
            0..=1 => 0,
            2..=3 => 1,
            4 => 2,
            _ => 3,
        };
        self.gold += 5 + interest + streak_bonus + if won { 1 } else { 0 };
        self.round += 1;
        self.add_xp(2);
        self.roll_shop(config, rng);
    }

    /// Auto-deploy bench units onto open player hexes if the board has spare slots (used by AI or quick-start).
    pub fn auto_fill_board(&mut self) {
        let candidate_hexes = [
            offset_to_hex(3, 3),
            offset_to_hex(2, 3),
            offset_to_hex(4, 3),
            offset_to_hex(1, 3),
            offset_to_hex(5, 3),
            offset_to_hex(3, 4),
            offset_to_hex(2, 4),
            offset_to_hex(4, 4),
            offset_to_hex(3, 5),
        ];
        while self.board.len() < self.max_board_units() {
            let Some(bi) = self.bench.iter().position(|s| s.is_some()) else {
                break;
            };
            let Some(&hex) = candidate_hexes
                .iter()
                .find(|&&h| !self.board.iter().any(|(bh, _)| *bh == h))
            else {
                break;
            };
            let _ = self.move_unit(UnitLocation::Bench(bi), UnitLocation::Board(hex));
        }
    }

    pub fn board_placements(&self, team: Team) -> Vec<UnitPlacement> {
        self.board
            .iter()
            .map(|(hex, u)| UnitPlacement {
                unit_def_id: u.unit_def_id.clone(),
                star: u.star,
                team,
                hex: *hex,
                items: u.items.clone(),
            })
            .collect()
    }

    pub fn compute_board_synergies(&self, config: &GameConfig) -> TeamSynergies {
        let pairs = self.board.iter().filter_map(|(_, u)| {
            config
                .unit(&u.unit_def_id)
                .map(|def| (def.id.as_str(), def.element))
        });
        TeamSynergies::compute(pairs)
    }

    pub fn compute_board_formation(&self, config: &GameConfig) -> FormationAnalysis {
        let units: Vec<_> = self
            .board
            .iter()
            .filter_map(|(hex, u)| {
                config
                    .unit(&u.unit_def_id)
                    .map(|def| (u.instance_id, *hex, def.element))
            })
            .collect();
        FormationAnalysis::analyze(&units)
    }

    fn count_units(&self, unit_def_id: &str, star: u8) -> usize {
        let b = self
            .bench
            .iter()
            .flatten()
            .filter(|u| u.unit_def_id == unit_def_id && u.star == star)
            .count();
        let d = self
            .board
            .iter()
            .filter(|(_, u)| u.unit_def_id == unit_def_id && u.star == star)
            .count();
        b + d
    }

    fn merge_incoming_unit(&mut self, incoming: OwnedUnit) {
        let mut collected_items = incoming.items;
        let target_id = incoming.unit_def_id;
        let mut upgraded = false;

        // Upgrade first matching unit on board (preferred) or bench, remove the second
        let mut to_remove_board = Vec::new();
        let mut to_remove_bench = Vec::new();

        for (i, (_, u)) in self.board.iter_mut().enumerate() {
            if u.unit_def_id == target_id && u.star == 1 {
                if !upgraded {
                    u.star = 2;
                    upgraded = true;
                } else {
                    collected_items.append(&mut u.items);
                    to_remove_board.push(i);
                    break;
                }
            }
        }
        if !upgraded || to_remove_board.is_empty() {
            for (i, slot) in self.bench.iter_mut().enumerate() {
                if let Some(u) = slot {
                    if u.unit_def_id == target_id && u.star == 1 {
                        if !upgraded {
                            u.star = 2;
                            upgraded = true;
                        } else {
                            collected_items.append(&mut u.items);
                            to_remove_bench.push(i);
                            break;
                        }
                    }
                }
            }
        }
        for i in to_remove_board.into_iter().rev() {
            self.board.remove(i);
        }
        for i in to_remove_bench {
            self.bench[i] = None;
        }
        self.item_bag.extend(collected_items);
    }

    /// Repeatedly merges any 3 identical units of star 1->2 or 2->3.
    pub fn try_auto_combine(&mut self) {
        loop {
            let mut merged_any = false;
            'star_loop: for star in [1u8, 2u8] {
                // Collect candidate unit_def_ids
                let mut ids: Vec<String> = self
                    .board
                    .iter()
                    .filter(|(_, u)| u.star == star)
                    .map(|(_, u)| u.unit_def_id.clone())
                    .collect();
                for u in self.bench.iter().flatten() {
                    if u.star == star {
                        ids.push(u.unit_def_id.clone());
                    }
                }
                ids.sort();
                ids.dedup();

                for def_id in ids {
                    if self.count_units(&def_id, star) >= 3 {
                        self.combine_three(&def_id, star);
                        merged_any = true;
                        break 'star_loop;
                    }
                }
            }
            if !merged_any {
                break;
            }
        }
    }

    fn combine_three(&mut self, def_id: &str, star: u8) {
        let mut kept = false;
        let mut removed = 0;
        let mut overflow_items = Vec::new();
        let mut keeper_board_idx = None;
        let mut keeper_bench_idx = None;

        let mut remove_board = Vec::new();
        for (i, (_, u)) in self.board.iter_mut().enumerate() {
            if u.unit_def_id == def_id && u.star == star {
                if !kept {
                    u.star = star + 1;
                    kept = true;
                    keeper_board_idx = Some(i);
                } else if removed < 2 {
                    overflow_items.append(&mut u.items);
                    remove_board.push(i);
                    removed += 1;
                }
            }
        }
        let mut remove_bench = Vec::new();
        for (i, slot) in self.bench.iter_mut().enumerate() {
            if let Some(u) = slot {
                if u.unit_def_id == def_id && u.star == star {
                    if !kept {
                        u.star = star + 1;
                        kept = true;
                        keeper_bench_idx = Some(i);
                    } else if removed < 2 {
                        overflow_items.append(&mut u.items);
                        remove_bench.push(i);
                        removed += 1;
                    }
                }
            }
        }

        // Transfer items up to cap onto keeper, rest to item_bag
        for item in overflow_items {
            let target_items = if let Some(bi) = keeper_board_idx {
                Some(&mut self.board[bi].1.items)
            } else if let Some(bi) = keeper_bench_idx {
                self.bench[bi].as_mut().map(|u| &mut u.items)
            } else {
                None
            };
            if let Some(items) = target_items {
                if items.len() < MAX_ITEMS_PER_UNIT {
                    items.push(item);
                    continue;
                }
            }
            self.item_bag.push(item);
        }

        for i in remove_board.into_iter().rev() {
            self.board.remove(i);
        }
        for i in remove_bench {
            self.bench[i] = None;
        }
    }
}

pub fn tier_odds_for_level(level: u8) -> [u32; 5] {
    match level {
        1..=2 => [85, 15, 0, 0, 0],
        3 => [65, 25, 10, 0, 0],
        4 => [50, 30, 15, 5, 0],
        5 => [38, 32, 20, 9, 1],
        6 => [28, 30, 25, 14, 3],
        7 => [20, 26, 28, 20, 6],
        8 => [15, 20, 27, 26, 12],
        _ => [10, 15, 25, 30, 20],
    }
}
