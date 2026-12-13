use bevy_ecs::prelude::Component;
use hexx::Hex;
use rand::Rng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::aura::ActiveAuras;
use crate::board::{hex_to_offset, offset_to_hex};
use crate::config::{GameConfig, HeroTrait};
use crate::elements::Element;
use crate::fixed_math::{fx_int, fx_pct, Fixed};
use crate::items::{ItemId, OrbEffect};
use crate::stats::{Attributes, PrimaryAttr};

/// Maximum ticks per battle (60 seconds at 20Hz = 1200 ticks).
pub const MAX_BATTLE_TICKS: u32 = 1200;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Team {
    Player,
    Enemy,
}

impl Team {
    pub fn opponent(self) -> Team {
        match self {
            Team::Player => Team::Enemy,
            Team::Enemy => Team::Player,
        }
    }
}

/// Distinguishes basic attacks from spell hits in the damage pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttackKind {
    Basic,
    Spell,
}

/// Input specification to spawn a unit into a battle.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnitPlacement {
    pub unit_def_id: String,
    pub star: u8,
    pub team: Team,
    pub hex: Hex,
    pub items: Vec<ItemId>,
}

/// Unit Finite State Machine (FSM) executed every 50ms tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UnitState {
    Idle,
    Moving {
        target_hex: Hex,
        ticks_remaining: u32,
        total_ticks: u32,
        from_hex: Hex,
    },
    AttackWindup {
        target_id: u32,
        ticks_remaining: u32,
    },
    AttackRecovery {
        ticks_remaining: u32,
    },
    Casting {
        ticks_remaining: u32,
    },
    Stunned {
        ticks_remaining: u32,
    },
    Dead {
        decay_ticks: u32,
    },
}

/// Status effects / debuffs tracked deterministically per unit.
#[derive(Component, Debug, Clone, Default, Serialize, Deserialize)]
pub struct UnitStatus {
    pub armor_shred_amount: i32,
    pub armor_shred_ticks: u32,
    pub slow_ticks: u32,
    pub burn_dps: i32,
    pub burn_ticks: u32,
    pub poison_stacks: u32,
    pub chill_stacks: u32,
    pub attack_counter: u32,
}

/// Core combat unit ECS component.
#[derive(Component, Debug, Clone)]
pub struct CombatUnit {
    pub runtime_id: u32,
    pub unit_def_id: String,
    pub name: String,
    pub team: Team,
    pub star: u8,
    pub element: Element,
    pub attack_element: Element,
    pub primary_attr: PrimaryAttr,
    pub attrs: Attributes,

    pub hex: Hex,
    pub state: UnitState,

    pub hp: i32,
    pub max_hp: i32,
    pub hp_regen_accum: Fixed,
    pub hp_regen_per_sec: Fixed,
    pub shield: i32,
    pub mana: Fixed,
    pub max_mana: i32,
    pub mana_per_attack: Fixed,

    pub base_atk: Fixed,
    pub base_armor: Fixed,
    pub attack_range: u32,
    pub base_attack_interval_ticks: u32,
    pub attack_speed_pct: Fixed,
    pub spell_power_pct: Fixed,
    pub crit_chance_pct: i32,
    pub lifesteal_pct: i32,
    pub dmg_amp: Fixed,

    pub primary_orb: Option<OrbEffect>,
    pub hero_trait: HeroTrait,
    pub trait_triggered: bool,
    pub trait_stacks: u8,
    pub items: Vec<ItemId>,
    pub in_wuxing_cycle: bool,
    pub xuan_tie_cc_immune: bool,
}

impl CombatUnit {
    pub fn is_alive(&self) -> bool {
        !matches!(self.state, UnitState::Dead { .. }) && self.hp > 0
    }

    pub fn effective_armor(&self, auras: &ActiveAuras, status: &UnitStatus) -> Fixed {
        let shred = if status.armor_shred_ticks > 0 {
            fx_int(status.armor_shred_amount)
        } else {
            Fixed::ZERO
        };
        self.base_armor + auras.total_armor_bonus - shred
    }

    pub fn effective_attack_interval(&self, auras: &ActiveAuras, status: &UnitStatus) -> u32 {
        let mut as_pct = self.attack_speed_pct + auras.total_as_pct_bonus;
        if status.slow_ticks > 0 {
            as_pct *= fx_pct(70); // 30% slow
        }
        let clamped_pct = as_pct.clamp(fx_int(35), fx_int(400));
        let scaled = fx_int(self.base_attack_interval_ticks as i32) * fx_int(100) / clamped_pct;
        scaled.round().to_num::<i32>().clamp(6, 60) as u32
    }
}

/// Active Lava hazard hex spawned by the `熔岩` (Fire+Earth) synergy.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LavaTile {
    pub hex: Hex,
    pub owner_team: Team,
    pub ticks_remaining: u32,
    pub pct_hp_per_sec: i32,
}

/// Events emitted by `game_core` for `game_client` 3D rendering, VFX, and `game_server` broadcast.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CombatEvent {
    UnitMoved {
        tick: u32,
        unit_id: u32,
        from: Hex,
        to: Hex,
    },
    UnitAttacked {
        tick: u32,
        attacker_id: u32,
        target_id: u32,
        attacker_hex: Hex,
        target_hex: Hex,
        element: Element,
        orb: Option<OrbEffect>,
        is_ranged: bool,
    },
    DamageDealt {
        tick: u32,
        attacker_id: u32,
        target_id: u32,
        amount: i32,
        shield_absorbed: i32,
        is_crit: bool,
        dodged: bool,
        element: Element,
    },
    UnitHealed {
        tick: u32,
        unit_id: u32,
        amount: i32,
    },
    SpellCast {
        tick: u32,
        caster_id: u32,
        spell_name: String,
        caster_hex: Hex,
        element: Element,
    },
    ChainLightning {
        tick: u32,
        source_id: u32,
        targets: Vec<(u32, Hex)>,
    },
    LavaSpawned {
        tick: u32,
        hex: Hex,
        owner_team: Team,
    },
    UnitFrozen {
        tick: u32,
        unit_id: u32,
        ticks: u32,
    },
    GenerationCharge {
        tick: u32,
        source_id: u32,
        target_id: u32,
        mana_gain: i32,
    },
    UnitDied {
        tick: u32,
        unit_id: u32,
        team: Team,
        hex: Hex,
    },
    UnitRevived {
        tick: u32,
        unit_id: u32,
        hex: Hex,
        hp: i32,
    },
    BattleEnded {
        tick: u32,
        winner: Option<Team>,
        surviving_player_units: u32,
        surviving_enemy_units: u32,
    },
}

/// Lightweight serializable snapshot of a unit for client rendering / server sync.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnitRenderSnapshot {
    pub runtime_id: u32,
    pub unit_def_id: String,
    pub name: String,
    pub team: Team,
    pub star: u8,
    pub element: Element,
    pub attack_element: Element,
    pub primary_attr: PrimaryAttr,
    pub hex: Hex,
    pub visual_from_hex: Hex,
    pub move_progress_pct: u8,
    pub hp: i32,
    pub max_hp: i32,
    pub shield: i32,
    pub mana: i32,
    pub max_mana: i32,
    pub alive: bool,
    pub stunned: bool,
    pub slowed: bool,
    pub poisoned_stacks: u32,
    pub in_wuxing_cycle: bool,
    pub primary_orb: Option<OrbEffect>,
    pub has_aura: bool,
    pub effective_armor_x10: i32,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct BattleResult {
    pub winner: Option<Team>,
    pub ticks_elapsed: u32,
    pub surviving_player_units: u32,
    pub surviving_enemy_units: u32,
    pub player_damage_taken: i32,
    pub enemy_damage_taken: i32,
}

impl BattleResult {
    /// Returns an equivalent result viewed from the opposite team's perspective
    /// (swapping `Player` <-> `Enemy` winner, survivor counts, and damage taken).
    pub fn flipped_perspective(&self) -> Self {
        Self {
            winner: self.winner.map(Team::opponent),
            ticks_elapsed: self.ticks_elapsed,
            surviving_player_units: self.surviving_enemy_units,
            surviving_enemy_units: self.surviving_player_units,
            player_damage_taken: self.enemy_damage_taken,
            enemy_damage_taken: self.player_damage_taken,
        }
    }
}

/// Helper to build enemy placements from a PVE WaveDef.
pub fn wave_to_placements(wave: &crate::config::WaveDef) -> Vec<UnitPlacement> {
    wave.enemies
        .iter()
        .map(|e| UnitPlacement {
            unit_def_id: e.unit_id.clone(),
            star: e.star,
            team: Team::Enemy,
            hex: offset_to_hex(e.col, e.row),
            items: e.items.clone(),
        })
        .collect()
}

/// Generate dynamically scaled enemy waves for Endless Ascension Mode (Round 9+).
pub fn endless_wave_placements(
    round: u32,
    config: &GameConfig,
    rng: &mut ChaCha8Rng,
) -> Vec<UnitPlacement> {
    let tier = round.saturating_sub(8);
    let unit_count = (6 + (tier as usize / 2)).min(9);
    let slots = [
        (3, 1), (2, 1), (4, 1), (1, 1), (5, 1),
        (3, 0), (2, 0), (4, 0), (1, 0),
    ];
    let high_items = [
        ItemId::PoJunGreatsword,
        ItemId::OrbOfCorrosion,
        ItemId::OrbOfFrost,
        ItemId::OrbOfFlame,
        ItemId::OrbOfSoul,
        ItemId::PolarStaff,
        ItemId::ThornDragonHeart,
        ItemId::TitanAegis,
        ItemId::MagmaCore,
        ItemId::SunfireRelic,
    ];

    let mut out = Vec::with_capacity(unit_count);
    for &(col, row) in slots.iter().take(unit_count) {
        let min_cost = if tier >= 3 { 3 } else { 2 };
        let pool: Vec<_> = config
            .unit_list
            .iter()
            .filter(|u| u.cost >= min_cost)
            .collect();
        let chosen = if pool.is_empty() {
            &config.unit_list[rng.gen_range(0..config.unit_list.len())]
        } else {
            pool[rng.gen_range(0..pool.len())]
        };
        let star = if tier >= 4 || (tier >= 2 && rng.gen_range(0..100) < 35) {
            3
        } else {
            2
        };
        let item_count = (1 + (tier as usize / 2)).min(3);
        let mut items = Vec::with_capacity(item_count);
        for _ in 0..item_count {
            items.push(high_items[rng.gen_range(0..high_items.len())]);
        }
        out.push(UnitPlacement {
            unit_def_id: chosen.id.clone(),
            star,
            team: Team::Enemy,
            hex: offset_to_hex(col, row),
            items,
        });
    }
    out
}

/// Helper to format a hex as `(col, row)` for logs.
pub fn format_hex_offset(hex: Hex) -> String {
    let (c, r) = hex_to_offset(hex);
    format!("({c},{r})")
}
