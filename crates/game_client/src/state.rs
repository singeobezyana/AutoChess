use bevy::prelude::*;
use game_core::blessings::BlessingId;
use game_core::combat::{
    endless_wave_placements, wave_to_placements, BattleResult, BattleSimulation, CombatEvent,
    UnitPlacement, UnitRenderSnapshot,
};
use game_core::config::{ConfigError, GameConfig};
use game_core::economy::{PlayerState, RoundOutcome, UnitLocation};
use game_core::elements::Element;
use game_core::items::ItemId;
use hexx::{Hex, HexLayout};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;

use crate::i18n::Language;
use crate::theme::{make_hex_layout, ThemeId};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GamePhase {
    Prep,
    Combat,
    Victory,
    Defeat,
}

/// Which unit is currently inspected in the right-hand Inspector panel.
#[derive(Debug, Clone)]
pub enum InspectedTarget {
    Owned(UnitLocation),
    EnemyPreview(UnitPlacement),
}

#[derive(Resource)]
pub struct GameSession {
    pub config: GameConfig,
    pub rng: ChaCha8Rng,
    pub layout: HexLayout,
    pub phase: GamePhase,
    pub language: Language,
    pub theme: ThemeId,
    pub audio_muted: bool,
    pub endless_mode: bool,
    pub best_round: u32,
    pub show_help: bool,
    pub show_codex: bool,
    pub codex_unit_id: String,
    pub codex_elem_filter: Option<Element>,
    pub codex_cost_filter: Option<u8>,
    pub pending_blessings: Vec<BlessingId>,
    pub endless_enemy_preview: Vec<UnitPlacement>,
    pub player: PlayerState,
    pub simulation: Option<BattleSimulation>,
    pub tick_accumulator: f32,
    pub speed_multiplier: f32,

    pub selected_unit: Option<UnitLocation>,
    pub inspected: Option<InspectedTarget>,
    pub hovered_shop_unit: Option<String>,
    pub selected_bag_item: Option<usize>,
    pub hovered_hex: Option<Hex>,

    pub status_banner: String,
    pub combat_log: Vec<String>,
    pub last_result: Option<BattleResult>,
    pub pending_vfx_events: Vec<CombatEvent>,
    pub cached_snapshots: Vec<UnitRenderSnapshot>,
}

impl GameSession {
    pub fn new_roguelike() -> Result<Self, ConfigError> {
        let config = GameConfig::load_embedded()?;
        Ok(Self::from_config(config, Language::default(), ThemeId::default()))
    }

    pub fn from_config(config: GameConfig, language: Language, theme: ThemeId) -> Self {
        let mut rng = ChaCha8Rng::seed_from_u64(0x2026_0505_0001);
        let mut player = PlayerState::new(1, "Commander");
        player.roll_shop(&config, &mut rng);

        // Starter squad: 2 deployed units so the 3D arena is immediately alive with 1 free slot!
        let _ = player.buy_shop_slot(0);
        let _ = player.buy_shop_slot(1);
        player.auto_fill_board();

        let initial_inspected = player
            .board
            .first()
            .map(|(h, _)| InspectedTarget::Owned(UnitLocation::Board(*h)));
        let default_codex_id = config
            .unit_list
            .first()
            .map(|u| u.id.clone())
            .unwrap_or_default();

        Self {
            config,
            rng,
            layout: make_hex_layout(),
            phase: GamePhase::Prep,
            language,
            theme,
            audio_muted: false,
            endless_mode: false,
            best_round: 1,
            show_help: false,
            show_codex: false,
            codex_unit_id: default_codex_id,
            codex_elem_filter: None,
            codex_cost_filter: None,
            pending_blessings: Vec::new(),
            endless_enemy_preview: Vec::new(),
            player,
            simulation: None,
            tick_accumulator: 0.0,
            speed_multiplier: 1.0,
            selected_unit: None,
            inspected: initial_inspected,
            hovered_shop_unit: None,
            selected_bag_item: None,
            hovered_hex: None,
            status_banner: String::new(),
            combat_log: vec![
                language.game_title().to_string(),
                language.label_wuxing_chain_hint().to_string(),
            ],
            last_result: None,
            pending_vfx_events: Vec::new(),
            cached_snapshots: Vec::new(),
        }
    }

    pub fn restart(&mut self) {
        let cfg = self.config.clone();
        let lang = self.language;
        let theme = self.theme;
        let muted = self.audio_muted;
        let best = self.best_round;
        *self = Self::from_config(cfg, lang, theme);
        self.audio_muted = muted;
        self.best_round = best;
    }

    pub fn is_modal_open(&self) -> bool {
        self.show_help || self.show_codex || !self.pending_blessings.is_empty()
    }

    /// Returns enemy placements for the upcoming round (normal 8-wave campaign or Endless R9+).
    pub fn current_enemy_placements(&self) -> Vec<UnitPlacement> {
        if self.endless_mode && !self.endless_enemy_preview.is_empty() {
            self.endless_enemy_preview.clone()
        } else {
            let wave = self.config.wave_for_round(self.player.round);
            wave_to_placements(wave)
        }
    }

    /// Enter Endless Ascension Mode (Round 9+) after conquering Round 8.
    pub fn enter_endless_mode(&mut self) {
        if self.phase != GamePhase::Victory {
            return;
        }
        self.endless_mode = true;
        self.player
            .grant_round_income(RoundOutcome::Win, &self.config, &mut self.rng);
        self.endless_enemy_preview =
            endless_wave_placements(self.player.round, &self.config, &mut self.rng);
        self.pending_blessings = BlessingId::roll_three(&self.player.blessings, &mut self.rng);
        self.phase = GamePhase::Prep;
        self.status_banner.clear();
        self.push_log(format!("★ Endless Mode R{}!", self.player.round));
    }

    pub fn choose_blessing(&mut self, idx: usize) -> Option<BlessingId> {
        let blessing = self.pending_blessings.get(idx).copied()?;
        self.player.apply_blessing(blessing, &mut self.rng);
        self.pending_blessings.clear();
        let name = self.language.blessing_name(blessing).to_string();
        self.status_banner = format!("★ [{name}]");
        self.push_log(format!("★ {name}"));
        Some(blessing)
    }

    pub fn owned_1star_copies(&self, unit_def_id: &str) -> usize {
        let on_board = self
            .player
            .board
            .iter()
            .filter(|(_, u)| u.unit_def_id == unit_def_id && u.star == 1)
            .count();
        let on_bench = self
            .player
            .bench
            .iter()
            .flatten()
            .filter(|u| u.unit_def_id == unit_def_id && u.star == 1)
            .count();
        on_board + on_bench
    }

    /// Buy a shop card and auto-deploy onto an open hex. Returns `(bought, starred_up)`.
    pub fn buy_and_auto_deploy(&mut self, slot_idx: usize) -> (bool, bool) {
        if self.phase != GamePhase::Prep {
            return (false, false);
        }
        let unit_id = self
            .player
            .shop
            .get(slot_idx)
            .map(|o| o.unit_def_id.clone());
        let before_board = self.player.board.len();
        let before_high_stars = self.count_high_star_units();

        match self.player.buy_shop_slot(slot_idx) {
            Ok(_) => {
                if self.player.board.len() < self.player.max_board_units() {
                    self.player.auto_fill_board();
                }
                let starred_up = self.count_high_star_units() > before_high_stars;
                if let Some(uid) = unit_id {
                    let name = self.unit_display_name(&uid).to_string();
                    if self.player.board.len() > before_board {
                        self.status_banner = self.language.msg_bought_deployed(&name);
                    } else {
                        self.status_banner = self.language.msg_bought_bench(&name);
                    }
                    self.push_log(format!("+ {name}"));
                }
                (true, starred_up)
            }
            Err(e) => {
                self.status_banner = e.to_string();
                (false, false)
            }
        }
    }

    fn count_high_star_units(&self) -> u32 {
        let b: u32 = self.player.board.iter().map(|(_, u)| u32::from(u.star)).sum();
        let c: u32 = self
            .player
            .bench
            .iter()
            .flatten()
            .map(|u| u32::from(u.star))
            .sum();
        b + c
    }

    pub fn coach_hint(&self) -> String {
        let lang = self.language;
        match self.phase {
            GamePhase::Victory => lang.coach_victory(),
            GamePhase::Defeat => lang.coach_defeat(),
            GamePhase::Combat => lang.coach_combat(),
            GamePhase::Prep => {
                if self.selected_bag_item.is_some() {
                    return lang.coach_item_selected();
                }
                if self.selected_unit.is_some() {
                    return lang.coach_unit_selected();
                }
                let can_buy = self
                    .player
                    .shop
                    .iter()
                    .any(|o| !o.purchased && i32::from(o.cost) <= self.player.gold);
                if self.player.board.len() < self.player.max_board_units() && can_buy {
                    return lang.coach_step_buy(
                        self.player.board.len(),
                        self.player.max_board_units(),
                    );
                }
                let base_orb_count = self
                    .player
                    .item_bag
                    .iter()
                    .filter(|it| it.is_base_orb())
                    .count();
                if base_orb_count >= 2 {
                    return lang.coach_step_craft();
                }
                if !self.player.item_bag.is_empty() {
                    return lang.coach_step_equip();
                }
                lang.coach_step_ready()
            }
        }
    }

    pub fn unit_display_name<'a>(&'a self, unit_def_id: &'a str) -> &'a str {
        self.config
            .unit(unit_def_id)
            .map(|d| {
                if self.language.is_cjk_names() {
                    d.name.as_str()
                } else {
                    d.en_name.as_str()
                }
            })
            .unwrap_or(unit_def_id)
    }

    pub fn item_display_name(&self, id: ItemId) -> &str {
        self.config
            .item(id)
            .map(|it| {
                if self.language.is_cjk_names() {
                    it.name.as_str()
                } else {
                    it.en_name.as_str()
                }
            })
            .unwrap_or("Item")
    }

    pub fn push_log(&mut self, msg: impl Into<String>) {
        self.combat_log.push(msg.into());
        if self.combat_log.len() > 7 {
            self.combat_log.remove(0);
        }
    }

    pub fn start_combat(&mut self) {
        if self.phase != GamePhase::Prep || !self.pending_blessings.is_empty() {
            return;
        }
        if self.player.board.is_empty() {
            self.player.auto_fill_board();
        }
        if self.player.board.is_empty() {
            self.status_banner = self.language.coach_step_buy(0, self.player.max_board_units());
            return;
        }

        let mut placements = self
            .player
            .board_placements(game_core::combat::Team::Player);
        placements.extend(self.current_enemy_placements());

        let seed = 0x55AA_0000_u64 + u64::from(self.player.round) * 997;
        let sim = BattleSimulation::new_with_blessings(
            self.config.clone(),
            &placements,
            seed,
            &self.player.blessings,
        );
        self.cached_snapshots = sim.snapshot_units();
        self.simulation = Some(sim);
        self.tick_accumulator = 0.0;
        self.phase = GamePhase::Combat;
        self.show_help = false;
        self.show_codex = false;
        self.selected_unit = None;
        self.selected_bag_item = None;
        self.status_banner.clear();
        self.push_log(format!("--- R{} ---", self.player.round));
    }

    /// Returns `true` if the player won this combat round.
    pub fn finish_combat(&mut self, result: BattleResult) -> bool {
        let won = result.winner == Some(game_core::combat::Team::Player);
        let cleared_round = self.player.round;

        if won {
            self.best_round = self.best_round.max(cleared_round);
            let reward_orb = if self.endless_mode {
                Some(ItemId::BASE_ORBS[(cleared_round as usize) % 5])
            } else {
                self.config.wave_for_round(cleared_round).reward_orb
            };
            if let Some(orb) = reward_orb {
                self.player.item_bag.push(orb);
                let name = self.item_display_name(orb).to_string();
                self.push_log(format!("+ [{name}]"));
            } else {
                self.push_log(self.language.phase_label(GamePhase::Victory).to_string());
            }
        } else {
            self.player.hp = (self.player.hp - result.player_damage_taken).max(0);
            self.push_log(format!(
                "-{} HP ({})",
                result.player_damage_taken, self.player.hp
            ));
        }

        self.last_result = Some(result);
        self.simulation = None;

        if self.player.hp <= 0 {
            self.phase = GamePhase::Defeat;
            self.status_banner.clear();
            return won;
        }

        if !self.endless_mode && won && cleared_round >= self.config.waves.len() as u32 {
            self.phase = GamePhase::Victory;
            self.status_banner.clear();
            return won;
        }

        let outcome = if won {
            RoundOutcome::Win
        } else {
            RoundOutcome::Loss
        };
        self.player
            .grant_round_income(outcome, &self.config, &mut self.rng);
        if self.endless_mode {
            self.endless_enemy_preview =
                endless_wave_placements(self.player.round, &self.config, &mut self.rng);
        }

        // Offer 3-Choice Roguelike Blessing after clearing Rounds 1, 3, 5, or every 3 Endless rounds!
        let offer_blessing = won
            && (matches!(cleared_round, 1 | 3 | 5)
                || (self.endless_mode && cleared_round.is_multiple_of(3)));
        if offer_blessing {
            self.pending_blessings = BlessingId::roll_three(&self.player.blessings, &mut self.rng);
        }

        self.phase = GamePhase::Prep;
        self.status_banner.clear();
        won
    }

    /// Returns `Some(true)` if crafted an item, `Some(false)` if equipped an item, `None` otherwise.
    pub fn try_bag_item_click(&mut self, bag_idx: usize) -> Option<bool> {
        if self.phase != GamePhase::Prep || bag_idx >= self.player.item_bag.len() {
            return None;
        }
        if let Some(prev_idx) = self.selected_bag_item {
            if prev_idx == bag_idx {
                self.selected_bag_item = None;
                self.status_banner.clear();
                return None;
            }
            if prev_idx < self.player.item_bag.len() {
                let a = self.player.item_bag[prev_idx];
                let b = self.player.item_bag[bag_idx];
                if ItemId::combine(a, b).is_some() {
                    if let Ok(crafted) = self.player.craft_items(prev_idx, bag_idx) {
                        let name = self.item_display_name(crafted).to_string();
                        self.status_banner = self.language.msg_crafted(&name);
                        self.push_log(format!("★ {name}"));
                        self.selected_bag_item = None;
                        return Some(true);
                    }
                }
            }
        }
        if let Some(loc) = self.selected_unit {
            match self.player.equip_item(bag_idx, loc) {
                Ok(equipped) => {
                    let name = self.item_display_name(equipped).to_string();
                    self.status_banner = self.language.msg_equipped(&name);
                    self.push_log(format!("+ {name}"));
                    self.selected_bag_item = None;
                    return Some(false);
                }
                Err(e) => {
                    self.status_banner = e.to_string();
                }
            }
        }
        self.selected_bag_item = Some(bag_idx);
        self.status_banner.clear();
        None
    }
}
