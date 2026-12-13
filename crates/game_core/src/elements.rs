use serde::{Deserialize, Serialize};

use crate::fixed_math::{fx_pct, Fixed};

/// Five Elements + Chaos (Wuji / Divine).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Element {
    Metal, // 金
    Wood,  // 木
    Water, // 水
    Fire,  // 火
    Earth, // 土
    Chaos, // 混沌 (无极)
}

impl Element {
    pub const FIVE: [Element; 5] = [
        Element::Metal,
        Element::Wood,
        Element::Water,
        Element::Fire,
        Element::Earth,
    ];

    /// Five-Element generation cycle (相生): 金 -> 水 -> 木 -> 火 -> 土 -> 金.
    pub fn generated_element(self) -> Option<Element> {
        match self {
            Element::Metal => Some(Element::Water),
            Element::Water => Some(Element::Wood),
            Element::Wood => Some(Element::Fire),
            Element::Fire => Some(Element::Earth),
            Element::Earth => Some(Element::Metal),
            Element::Chaos => None,
        }
    }

    /// True if `self` generates (生) `other`.
    pub fn generates(self, other: Element) -> bool {
        self.generated_element() == Some(other)
    }

    /// Five-Element counter cycle (相克): 金 -> 木 -> 土 -> 水 -> 火 -> 金.
    pub fn countered_element(self) -> Option<Element> {
        match self {
            Element::Metal => Some(Element::Wood),
            Element::Wood => Some(Element::Earth),
            Element::Earth => Some(Element::Water),
            Element::Water => Some(Element::Fire),
            Element::Fire => Some(Element::Metal),
            Element::Chaos => None,
        }
    }

    /// True if `self` counters (克) `other`.
    pub fn counters(self, other: Element) -> bool {
        self.countered_element() == Some(other)
    }

    pub fn cn_name(self) -> &'static str {
        match self {
            Element::Metal => "金",
            Element::Wood => "木",
            Element::Water => "水",
            Element::Fire => "火",
            Element::Earth => "土",
            Element::Chaos => "混沌",
        }
    }

    pub fn en_name(self) -> &'static str {
        match self {
            Element::Metal => "Metal",
            Element::Wood => "Wood",
            Element::Water => "Water",
            Element::Fire => "Fire",
            Element::Earth => "Earth",
            Element::Chaos => "Chaos",
        }
    }
}

/// Tactical secondary effect triggered when an attacking element counters a defending element.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ElementalCounterEffect {
    /// Metal counters Wood: 15% armor shred
    MetalArmorShred,
    /// Wood counters Earth: 15% lifesteal
    WoodLifesteal,
    /// Water counters Fire: slow + mana burn
    WaterChillAndManaBurn,
    /// Fire counters Metal: burn DoT
    FireBurnDot,
    /// Earth counters Water: brief stun
    EarthStun,
}

/// Returns the deterministic Five-Element damage multiplier (percentage as Fixed):
/// - Chaos attacks or Chaos defenders: 100% (ignores elemental counters)
/// - Counter (克): 135%
/// - Generating (生): 85%
/// - Countered (被克): 80%
/// - Neutral / Same: 100%
pub fn elemental_multiplier(atk: Element, def: Element) -> Fixed {
    fx_pct(elemental_multiplier_pct(atk, def))
}

pub fn elemental_multiplier_pct(atk: Element, def: Element) -> i32 {
    if atk == Element::Chaos || def == Element::Chaos {
        return 100;
    }
    if atk.counters(def) {
        135
    } else if atk.generates(def) {
        85
    } else if def.counters(atk) {
        80
    } else {
        100
    }
}

/// Returns the tactical secondary effect if `atk` counters `def`.
pub fn elemental_counter_effect(atk: Element, def: Element) -> Option<ElementalCounterEffect> {
    if !atk.counters(def) {
        return None;
    }
    match atk {
        Element::Metal => Some(ElementalCounterEffect::MetalArmorShred),
        Element::Wood => Some(ElementalCounterEffect::WoodLifesteal),
        Element::Water => Some(ElementalCounterEffect::WaterChillAndManaBurn),
        Element::Fire => Some(ElementalCounterEffect::FireBurnDot),
        Element::Earth => Some(ElementalCounterEffect::EarthStun),
        Element::Chaos => None,
    }
}
