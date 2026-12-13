use rand::Rng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

use crate::elements::{
    elemental_counter_effect, elemental_multiplier, Element, ElementalCounterEffect,
};
use crate::fixed_math::{fx_int, fx_pct, fx_to_positive_i32, war3_armor_multiplier, Fixed};
use crate::items::OrbEffect;

/// Input to the 5-stage deterministic Damage Pipeline.
#[derive(Debug, Clone)]
pub struct DamageInput {
    pub base_damage: Fixed,
    pub flat_bonus: Fixed,
    pub dmg_amp: Fixed, // e.g. 0.05 for +5%
    pub crit_chance_pct: i32,
    pub crit_mult_pct: i32, // e.g. 175 for 1.75x
    pub dodge_chance_pct: i32,
    pub atk_element: Element,
    pub def_element: Element,
    pub target_armor: Fixed,
    pub target_has_corrosion_shred: bool,
    pub primary_orb: Option<OrbEffect>,
    pub is_basic_attack: bool,
    pub attacker_lifesteal_pct: i32,
    pub target_shield: i32,
}

/// Complete, auditable output from the 5-stage Damage Pipeline.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DamageOutcome {
    pub dodged: bool,
    pub is_crit: bool,
    pub effective_armor: Fixed,
    pub armor_mult: Fixed,
    pub element_mult: Fixed,
    pub pre_mitigation_damage: i32,
    pub final_damage: i32,
    pub shield_absorbed: i32,
    pub hp_damage: i32,
    pub lifesteal_heal: i32,
    pub defender_mana_gain: i32,
    pub applied_corrosion_shred: bool,
    pub counter_effect: Option<ElementalCounterEffect>,
}

/// Executes the 5-stage deterministic Damage Pipeline:
/// 1. Base damage calculation
/// 2. Deterministic RNG Dodge / Crit check
/// 3. Pre-mitigation Orb & Elemental Armor Shred
/// 4. Core Multiplier (Base * ArmorMult(A) * ElementMult * (1 + DmgAmp))
/// 5. Shield absorption -> HP deduction -> Lifesteal -> Defender mana gain
pub fn resolve_damage_pipeline(input: &DamageInput, rng: &mut ChaCha8Rng) -> DamageOutcome {
    // Stage 1: Base damage
    let mut dmg = (input.base_damage + input.flat_bonus).max(Fixed::ZERO);

    // Stage 2: Dodge & Crit (deterministic ChaCha8Rng)
    if input.is_basic_attack && input.dodge_chance_pct > 0 {
        let roll: i32 = rng.gen_range(0..100);
        if roll < input.dodge_chance_pct {
            return DamageOutcome {
                dodged: true,
                is_crit: false,
                effective_armor: input.target_armor,
                armor_mult: Fixed::ONE,
                element_mult: Fixed::ONE,
                pre_mitigation_damage: 0,
                final_damage: 0,
                shield_absorbed: 0,
                hp_damage: 0,
                lifesteal_heal: 0,
                defender_mana_gain: 0,
                applied_corrosion_shred: false,
                counter_effect: None,
            };
        }
    }

    let mut is_crit = false;
    if input.crit_chance_pct > 0 {
        let roll: i32 = rng.gen_range(0..100);
        if roll < input.crit_chance_pct {
            is_crit = true;
            dmg *= fx_pct(input.crit_mult_pct);
        }
    }

    let pre_mitigation_damage = fx_to_positive_i32(dmg);

    // Stage 3: Pre-mitigation Orb & Elemental Armor Shred
    // Only apply the immediate -5 Corrosion shred if the target is not already under Corrosion shred
    // (prevents double-dipping -5 in Stage 3 on top of the active -5 status debuff).
    let mut effective_armor = input.target_armor;
    let mut applied_corrosion_shred = false;
    if input.is_basic_attack && input.primary_orb == Some(OrbEffect::Corrosion) {
        if !input.target_has_corrosion_shred {
            effective_armor -= fx_int(5);
        }
        applied_corrosion_shred = true;
    }

    let counter_effect = elemental_counter_effect(input.atk_element, input.def_element);
    if counter_effect == Some(ElementalCounterEffect::MetalArmorShred) && effective_armor > Fixed::ZERO
    {
        // Metal counters Wood: 15% armor shred before mitigation
        effective_armor *= fx_pct(85);
    }

    // Stage 4: Core Multiplier
    let armor_mult = war3_armor_multiplier(effective_armor);
    let element_mult = elemental_multiplier(input.atk_element, input.def_element);
    let amp_mult = (Fixed::ONE + input.dmg_amp).max(fx_pct(25));

    let final_fx = dmg * armor_mult * element_mult * amp_mult;
    let final_damage = fx_to_positive_i32(final_fx);

    // Stage 5: Shield -> HP -> Lifesteal -> Defender Mana Gain
    let shield_absorbed = input.target_shield.min(final_damage).max(0);
    let hp_damage = (final_damage - shield_absorbed).max(0);

    let mut total_lifesteal_pct = input.attacker_lifesteal_pct;
    if counter_effect == Some(ElementalCounterEffect::WoodLifesteal) {
        total_lifesteal_pct += 15;
    }
    if input.is_basic_attack && input.primary_orb == Some(OrbEffect::Soul) {
        total_lifesteal_pct += 20;
    }

    let lifesteal_heal = if total_lifesteal_pct > 0 && hp_damage > 0 {
        ((hp_damage as i64 * total_lifesteal_pct as i64) / 100).max(1) as i32
    } else {
        0
    };

    // Defender gains mana proportional to pre-mitigation & post-mitigation damage (capped at 18)
    let defender_mana_gain = ((pre_mitigation_damage / 25) + (hp_damage / 18)).clamp(2, 18);

    DamageOutcome {
        dodged: false,
        is_crit,
        effective_armor,
        armor_mult,
        element_mult,
        pre_mitigation_damage,
        final_damage,
        shield_absorbed,
        hp_damage,
        lifesteal_heal,
        defender_mana_gain,
        applied_corrosion_shred,
        counter_effect,
    }
}
