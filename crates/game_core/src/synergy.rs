use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::elements::Element;

/// Element TD style binary derived synergies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum DerivedSynergy {
    /// 金 + 水 = 玄冰: Chill stacks on hit/spell; at 3 stacks, freezes target for 1.5s (30 ticks).
    XuanBing,
    /// 木 + 火 = 天雷: Every 3rd attack or spell triggers Chain Lightning bouncing between enemies.
    TianLei,
    /// 火 + 土 = 熔岩: On spell cast or death, spawns a Lava hex dealing % max HP DoT.
    RongYan,
    /// 水 + 木 = 剧毒: Attacks apply infinitely stacking Poison DoT.
    JuDu,
    /// 土 + 金 = 玄铁: Battle start grants a large Shield + CC immunity while shielded.
    XuanTie,
}

impl DerivedSynergy {
    pub fn cn_name(self) -> &'static str {
        match self {
            DerivedSynergy::XuanBing => "玄冰 (金+水)",
            DerivedSynergy::TianLei => "天雷 (木+火)",
            DerivedSynergy::RongYan => "熔岩 (火+土)",
            DerivedSynergy::JuDu => "剧毒 (水+木)",
            DerivedSynergy::XuanTie => "玄铁 (土+金)",
        }
    }

    pub fn required_pair(self) -> (Element, Element) {
        match self {
            DerivedSynergy::XuanBing => (Element::Metal, Element::Water),
            DerivedSynergy::TianLei => (Element::Wood, Element::Fire),
            DerivedSynergy::RongYan => (Element::Fire, Element::Earth),
            DerivedSynergy::JuDu => (Element::Water, Element::Wood),
            DerivedSynergy::XuanTie => (Element::Earth, Element::Metal),
        }
    }

    pub const ALL: [DerivedSynergy; 5] = [
        DerivedSynergy::XuanBing,
        DerivedSynergy::TianLei,
        DerivedSynergy::RongYan,
        DerivedSynergy::JuDu,
        DerivedSynergy::XuanTie,
    ];
}

/// Complete synergy state for one team on the board.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TeamSynergies {
    /// Count of distinct unit types per element.
    pub element_counts: BTreeMap<Element, u32>,
    /// Active pure element tiers: 0 = none, 1 = 2-piece, 2 = 4-piece, 3 = 6-piece.
    pub pure_tiers: BTreeMap<Element, u8>,
    /// Active binary derived synergies (requires >= 2 units of each element, or >= 1 each for tier 1).
    /// Tier 1: >= 1 of each element; Tier 2: >= 2 of each element.
    pub derived_tiers: BTreeMap<DerivedSynergy, u8>,
}

impl TeamSynergies {
    /// Compute team synergies from `(unit_def_id, element)` pairs on the board.
    /// Like classic Auto Chess, distinct unit species count toward synergies.
    pub fn compute<'a>(units: impl IntoIterator<Item = (&'a str, Element)>) -> Self {
        let mut unique_by_elem: BTreeMap<Element, BTreeSet<&'a str>> = BTreeMap::new();
        for (id, elem) in units {
            unique_by_elem.entry(elem).or_default().insert(id);
        }

        let mut element_counts = BTreeMap::new();
        let mut pure_tiers = BTreeMap::new();
        for (elem, set) in unique_by_elem {
            let count = set.len() as u32;
            element_counts.insert(elem, count);
            let tier = if elem == Element::Chaos {
                if count >= 1 { 1 } else { 0 }
            } else if count >= 6 {
                3
            } else if count >= 4 {
                2
            } else if count >= 2 {
                1
            } else {
                0
            };
            if tier > 0 {
                pure_tiers.insert(elem, tier);
            }
        }

        let mut derived_tiers = BTreeMap::new();
        for syn in DerivedSynergy::ALL {
            let (a, b) = syn.required_pair();
            let ca = *element_counts.get(&a).unwrap_or(&0);
            let cb = *element_counts.get(&b).unwrap_or(&0);
            let min_c = ca.min(cb);
            let tier = if min_c >= 2 {
                2
            } else if min_c >= 1 {
                1
            } else {
                0
            };
            if tier > 0 {
                derived_tiers.insert(syn, tier);
            }
        }

        Self {
            element_counts,
            pure_tiers,
            derived_tiers,
        }
    }

    pub fn derived_tier(&self, syn: DerivedSynergy) -> u8 {
        *self.derived_tiers.get(&syn).unwrap_or(&0)
    }

    pub fn pure_tier(&self, elem: Element) -> u8 {
        *self.pure_tiers.get(&elem).unwrap_or(&0)
    }
}
