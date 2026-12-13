use std::collections::BTreeMap;

use bevy_ecs::prelude::Component;
use serde::{Deserialize, Serialize};

use crate::fixed_math::{fx_int, Fixed};

/// War3-style Aura types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AuraKind {
    ArmorBonus,
    AttackSpeedPctBonus,
    ManaRegenBonus,
    AttackBonus,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuraSpec {
    pub aura_id: String,
    pub kind: AuraKind,
    pub value: i32,
    pub radius_hex: u32,
    pub target_allies: bool,
}

/// ECS Component attached to units that emit one or more auras.
#[derive(Component, Debug, Clone, Default)]
pub struct AuraEmitters {
    pub emitters: Vec<AuraSpec>,
}

/// ECS Component storing resolved aura modifiers on a unit.
/// Recomputed every 5 ticks (0.25s):
/// - Same `aura_id`: highest magnitude wins (mutually exclusive)
/// - Different `aura_id`: additive stacking
#[derive(Component, Debug, Clone, Default)]
pub struct ActiveAuras {
    /// aura_id -> (kind, winning value)
    pub by_id: BTreeMap<String, (AuraKind, i32)>,
    pub total_armor_bonus: Fixed,
    pub total_as_pct_bonus: Fixed,
    pub total_mana_regen_bonus: Fixed,
    pub total_atk_bonus: Fixed,
}

impl ActiveAuras {
    pub fn clear(&mut self) {
        self.by_id.clear();
        self.total_armor_bonus = Fixed::ZERO;
        self.total_as_pct_bonus = Fixed::ZERO;
        self.total_mana_regen_bonus = Fixed::ZERO;
        self.total_atk_bonus = Fixed::ZERO;
    }

    /// Apply a candidate aura source. Same `aura_id` keeps the one with larger absolute value
    /// (for positive buffs: max; for negative debuffs: min / most negative).
    pub fn apply_candidate(&mut self, spec: &AuraSpec) {
        match self.by_id.get_mut(&spec.aura_id) {
            Some((_, current)) => {
                if spec.value.abs() > current.abs() {
                    *current = spec.value;
                }
            }
            None => {
                self.by_id
                    .insert(spec.aura_id.clone(), (spec.kind, spec.value));
            }
        }
    }

    /// Recompute aggregate totals across all distinct `aura_id`s.
    pub fn finalize(&mut self) {
        self.total_armor_bonus = Fixed::ZERO;
        self.total_as_pct_bonus = Fixed::ZERO;
        self.total_mana_regen_bonus = Fixed::ZERO;
        self.total_atk_bonus = Fixed::ZERO;

        for &(kind, value) in self.by_id.values() {
            match kind {
                AuraKind::ArmorBonus => self.total_armor_bonus += fx_int(value),
                AuraKind::AttackSpeedPctBonus => self.total_as_pct_bonus += fx_int(value),
                AuraKind::ManaRegenBonus => self.total_mana_regen_bonus += fx_int(value),
                AuraKind::AttackBonus => self.total_atk_bonus += fx_int(value),
            }
        }
    }
}
