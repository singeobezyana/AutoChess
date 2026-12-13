use serde::{Deserialize, Serialize};

use crate::aura::AuraSpec;
use crate::elements::Element;

/// War3-style Orb Effects. Each unit has 1 active primary orb slot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum OrbEffect {
    /// 腐蚀之球 (金+土): Basic attacks reduce target armor by 5 for 4s (80 ticks).
    Corrosion,
    /// 霜冻之球 (水+金): Basic attacks slow target move & attack speed by 30%.
    Frost,
    /// 烈焰之球 (火+木): Basic attacks splash 35% damage to enemies within 1 hex.
    Flame,
    /// 噬魂之球 (木+水): Basic attacks lifesteal 20% and burn 12 target mana.
    Soul,
}

impl OrbEffect {
    pub fn cn_name(self) -> &'static str {
        match self {
            OrbEffect::Corrosion => "腐蚀法球",
            OrbEffect::Frost => "霜冻法球",
            OrbEffect::Flame => "烈焰法球",
            OrbEffect::Soul => "噬魂法球",
        }
    }
}

/// All 20 items: 5 base Five-Element Orbs + 15 combined high-tier items (C(5,2) + 5 = 15).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ItemId {
    // 5 Base Orbs
    MetalOrb,
    WoodOrb,
    WaterOrb,
    FireOrb,
    EarthOrb,

    // 15 Combined Items
    PoJunGreatsword,  // Metal + Metal
    OrbOfCorrosion,   // Metal + Earth
    OrbOfFrost,       // Water + Metal
    OrbOfFlame,       // Fire + Wood
    OrbOfSoul,        // Wood + Water
    PolarStaff,       // Water + Fire
    ThornDragonHeart, // Earth + Wood
    JadeFang,         // Metal + Wood
    MoltenBlade,      // Metal + Fire
    WorldTreeCrown,   // Wood + Wood
    ArchmageScepter,  // Water + Water
    GlacialPlate,     // Water + Earth
    SunfireRelic,     // Fire + Fire
    MagmaCore,        // Fire + Earth (Chaos attack!)
    TitanAegis,       // Earth + Earth
}

impl ItemId {
    pub const BASE_ORBS: [ItemId; 5] = [
        ItemId::MetalOrb,
        ItemId::WoodOrb,
        ItemId::WaterOrb,
        ItemId::FireOrb,
        ItemId::EarthOrb,
    ];

    pub fn is_base_orb(self) -> bool {
        matches!(
            self,
            ItemId::MetalOrb
                | ItemId::WoodOrb
                | ItemId::WaterOrb
                | ItemId::FireOrb
                | ItemId::EarthOrb
        )
    }

    pub fn orb_element(self) -> Option<Element> {
        match self {
            ItemId::MetalOrb => Some(Element::Metal),
            ItemId::WoodOrb => Some(Element::Wood),
            ItemId::WaterOrb => Some(Element::Water),
            ItemId::FireOrb => Some(Element::Fire),
            ItemId::EarthOrb => Some(Element::Earth),
            _ => None,
        }
    }

    /// Order-independent combination of any two base Five-Element Orbs into one of the 15 high-tier items.
    pub fn combine(a: ItemId, b: ItemId) -> Option<ItemId> {
        use ItemId::*;
        let pair = if (a as u8) <= (b as u8) { (a, b) } else { (b, a) };
        match pair {
            (MetalOrb, MetalOrb) => Some(PoJunGreatsword),
            (MetalOrb, WoodOrb) => Some(JadeFang),
            (MetalOrb, WaterOrb) => Some(OrbOfFrost),
            (MetalOrb, FireOrb) => Some(MoltenBlade),
            (MetalOrb, EarthOrb) => Some(OrbOfCorrosion),
            (WoodOrb, WoodOrb) => Some(WorldTreeCrown),
            (WoodOrb, WaterOrb) => Some(OrbOfSoul),
            (WoodOrb, FireOrb) => Some(OrbOfFlame),
            (WoodOrb, EarthOrb) => Some(ThornDragonHeart),
            (WaterOrb, WaterOrb) => Some(ArchmageScepter),
            (WaterOrb, FireOrb) => Some(PolarStaff),
            (WaterOrb, EarthOrb) => Some(GlacialPlate),
            (FireOrb, FireOrb) => Some(SunfireRelic),
            (FireOrb, EarthOrb) => Some(MagmaCore),
            (EarthOrb, EarthOrb) => Some(TitanAegis),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemSpec {
    pub id: ItemId,
    pub name: String,
    pub en_name: String,
    pub recipe: Option<(ItemId, ItemId)>,
    pub bonus_atk: i32,
    pub bonus_hp: i32,
    pub bonus_armor: i32,
    pub bonus_as_pct: i32,
    pub bonus_spell_pct: i32,
    pub bonus_crit_pct: i32,
    pub bonus_lifesteal_pct: i32,
    pub orb_effect: Option<OrbEffect>,
    pub aura: Option<AuraSpec>,
    pub grants_chaos_attack: bool,
}

/// Resolves a unit's single active primary Orb slot:
/// Equipped items are checked in slot order first (first orb wins), falling back to innate orb.
pub fn resolve_primary_orb(
    equipped_items: &[&ItemSpec],
    innate_orb: Option<OrbEffect>,
) -> Option<OrbEffect> {
    for item in equipped_items {
        if let Some(orb) = item.orb_effect {
            return Some(orb);
        }
    }
    innate_orb
}
