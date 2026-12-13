use serde::{Deserialize, Serialize};

use crate::fixed_math::{fx_int, fx_ratio, Fixed};

/// War3 primary hero attribute.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PrimaryAttr {
    Str, // 力量
    Agi, // 敏捷
    Int, // 智力
}

impl PrimaryAttr {
    pub fn cn_name(self) -> &'static str {
        match self {
            PrimaryAttr::Str => "力量",
            PrimaryAttr::Agi => "敏捷",
            PrimaryAttr::Int => "智力",
        }
    }
}

/// War3 STR/AGI/INT core attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attributes {
    pub str_val: i32,
    pub agi_val: i32,
    pub int_val: i32,
}

impl Attributes {
    pub fn primary_value(self, primary: PrimaryAttr) -> i32 {
        match primary {
            PrimaryAttr::Str => self.str_val,
            PrimaryAttr::Agi => self.agi_val,
            PrimaryAttr::Int => self.int_val,
        }
    }

    pub fn scaled_for_star(self, star: u8) -> Self {
        // 1★ = 100%, 2★ = 165%, 3★ = 260%
        let pct = match star {
            1 => 100,
            2 => 165,
            _ => 260,
        };
        Self {
            str_val: (self.str_val * pct) / 100,
            agi_val: (self.agi_val * pct) / 100,
            int_val: (self.int_val * pct) / 100,
        }
    }

    pub fn boosted_pct(self, bonus_pct: i32) -> Self {
        let mult = 100 + bonus_pct;
        Self {
            str_val: (self.str_val * mult) / 100,
            agi_val: (self.agi_val * mult) / 100,
            int_val: (self.int_val * mult) / 100,
        }
    }
}

/// Derived combat stats computed deterministically from War3 STR/AGI/INT + base stats:
/// - STR: +25 Max HP, +0.1 HP regen/sec per point
/// - AGI: +1.5% Attack Speed, +0.15 Armor per point
/// - INT: +1.5% Spell Power, +0.5 Mana-on-attack efficiency per point
/// - Primary Attribute: +1 Base Attack per point
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DerivedStats {
    pub max_hp: i32,
    pub hp_regen_per_sec: Fixed,
    pub base_atk: Fixed,
    pub armor: Fixed,
    pub attack_speed_pct: Fixed,
    pub spell_power_pct: Fixed,
    pub mana_per_attack: Fixed,
}

pub fn compute_derived_stats(
    attrs: Attributes,
    primary: PrimaryAttr,
    base_hp: i32,
    base_atk: i32,
    base_armor: i32,
    star: u8,
) -> DerivedStats {
    let star_hp_mult = match star {
        1 => 100,
        2 => 170,
        _ => 280,
    };
    let star_atk_mult = match star {
        1 => 100,
        2 => 160,
        _ => 250,
    };

    let scaled_base_hp = (base_hp * star_hp_mult) / 100;
    let scaled_base_atk = (base_atk * star_atk_mult) / 100;

    let max_hp = scaled_base_hp + attrs.str_val * 25;
    let hp_regen_per_sec = fx_int(attrs.str_val) * fx_ratio(1, 10);
    let primary_atk = attrs.primary_value(primary);
    let total_atk = fx_int(scaled_base_atk + primary_atk);
    let armor = fx_int(base_armor) + fx_int(attrs.agi_val) * fx_ratio(15, 100);
    let attack_speed_pct = fx_int(100) + fx_int(attrs.agi_val) * fx_ratio(15, 10);
    let spell_power_pct = fx_int(100) + fx_int(attrs.int_val) * fx_ratio(15, 10);
    // Base 10 mana per attack + 0.5 per INT
    let mana_per_attack = fx_int(10) + fx_int(attrs.int_val) * fx_ratio(5, 10);

    DerivedStats {
        max_hp,
        hp_regen_per_sec,
        base_atk: total_atk,
        armor,
        attack_speed_pct,
        spell_power_pct,
        mana_per_attack,
    }
}
