use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::aura::AuraSpec;
use crate::elements::Element;
use crate::items::{ItemId, ItemSpec, OrbEffect};
use crate::stats::{Attributes, PrimaryAttr};

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Failed to parse RON config: {0}")]
    Ron(#[from] ron::error::SpannedError),
    #[error("IO error reading config: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SpellKind {
    ArmorShredStrike {
        damage_mult_pct: i32,
        armor_shred: i32,
        duration_ticks: u32,
    },
    MultiShot {
        targets: usize,
        damage_mult_pct: i32,
    },
    HealLowestAlly {
        amount: i32,
    },
    AoeNuke {
        damage: i32,
        radius_hex: u32,
    },
    SelfShieldAndTaunt {
        shield: i32,
        stun_ticks: u32,
    },
    SingleStunNuke {
        damage: i32,
        stun_ticks: u32,
    },
    FrostNova {
        damage: i32,
        radius_hex: u32,
        slow_ticks: u32,
    },
    AoeStun {
        damage: i32,
        radius_hex: u32,
        stun_ticks: u32,
    },
    ChainLightning {
        damage: i32,
        bounces: usize,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpellSpec {
    pub name: String,
    pub kind: SpellKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum HeroTrait {
    /// 玄铁卫: Battle start +25% max HP shield.
    FortressWall,
    /// 青木游侠: Every 2 basic attacks +12% AS (up to +60%).
    KeenEye,
    /// 灵水祭司: Casting grants +12 mana to adjacent allies.
    SpringFountain,
    /// 赤焰童子: Basic attacks ignite target (10 DPS for 2s).
    Pyroclasm,
    /// 厚土武僧: Takes 15% less damage while above 50% HP.
    IronBody,
    /// 锐金剑圣: First attack is guaranteed 220% crit; +15% base crit.
    WindwalkCrit,
    /// 古木守望: Regenerates +2.5% max HP/sec.
    LivingBark,
    /// 玄冰法师: Basic attacks apply +1 extra chill stack.
    Permafrost,
    /// 烈火舞者: Casting grants +25% AS (up to 2 stacks).
    FlameTempo,
    /// 撼地牛头: Every 4th attack cleaves 160% ATK within 1 hex.
    Earthshaker,
    /// 圣金骑士: First time dropping below 40% HP, gains 35% max HP shield.
    DivineBulwark,
    /// 碧毒德鲁伊: Basic attacks always inflict +1 poison stack.
    PlagueMaster,
    /// 深渊娜迦: Starts combat with +30 Mana.
    TidalFury,
    /// 焚天火凤: Once per battle revives on lethal hit with 40% HP + Fire blast.
    RebirthEmber,
    /// 山丘之王: Casting Storm Bolt grants +6 Armor & +20 ATK for the battle.
    AvatarForm,
    /// 无极混沌尊: Starts combat with +35 Mana & +20% Damage Amp.
    ChaosAscension,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UnitDef {
    pub id: String,
    pub name: String,
    pub en_name: String,
    pub title: String,
    pub lore: String,
    pub hero_trait: HeroTrait,
    pub cost: u8,
    pub element: Element,
    pub primary_attr: PrimaryAttr,
    pub base_str: i32,
    pub base_agi: i32,
    pub base_int: i32,
    pub base_hp: i32,
    pub base_atk: i32,
    pub base_armor: i32,
    pub attack_range: u32,
    pub attack_interval_ticks: u32,
    pub max_mana: i32,
    pub spell: SpellSpec,
    pub innate_aura: Option<AuraSpec>,
    pub innate_orb: Option<OrbEffect>,
}

impl UnitDef {
    pub fn attributes(&self) -> Attributes {
        Attributes {
            str_val: self.base_str,
            agi_val: self.base_agi,
            int_val: self.base_int,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaveUnitSpec {
    pub unit_id: String,
    pub star: u8,
    pub col: i32,
    pub row: i32,
    pub items: Vec<ItemId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WaveDef {
    pub round: u32,
    pub title: String,
    pub reward_orb: Option<ItemId>,
    pub enemies: Vec<WaveUnitSpec>,
}

/// Complete game configuration loaded from RON files (embedded by default so
/// both headless servers and 3D clients work from any working directory).
#[derive(Debug, Clone)]
pub struct GameConfig {
    pub units: BTreeMap<String, UnitDef>,
    pub unit_list: Vec<UnitDef>,
    pub items: BTreeMap<ItemId, ItemSpec>,
    pub waves: Vec<WaveDef>,
}

const DEFAULT_UNITS_RON: &str = include_str!("../../../assets/data/units.ron");
const DEFAULT_ITEMS_RON: &str = include_str!("../../../assets/data/items.ron");
const DEFAULT_WAVES_RON: &str = include_str!("../../../assets/data/waves.ron");

impl GameConfig {
    pub fn load_embedded() -> Result<Self, ConfigError> {
        Self::from_ron_strings(DEFAULT_UNITS_RON, DEFAULT_ITEMS_RON, DEFAULT_WAVES_RON)
    }

    pub fn from_ron_strings(
        units_ron: &str,
        items_ron: &str,
        waves_ron: &str,
    ) -> Result<Self, ConfigError> {
        let unit_list: Vec<UnitDef> = ron::from_str(units_ron)?;
        let item_list: Vec<ItemSpec> = ron::from_str(items_ron)?;
        let waves: Vec<WaveDef> = ron::from_str(waves_ron)?;

        let mut units = BTreeMap::new();
        for u in &unit_list {
            units.insert(u.id.clone(), u.clone());
        }

        let mut items = BTreeMap::new();
        for it in item_list {
            items.insert(it.id, it);
        }

        Ok(Self {
            units,
            unit_list,
            items,
            waves,
        })
    }

    pub fn unit(&self, id: &str) -> Option<&UnitDef> {
        self.units.get(id)
    }

    pub fn item(&self, id: ItemId) -> Option<&ItemSpec> {
        self.items.get(&id)
    }

    pub fn wave_for_round(&self, round: u32) -> &WaveDef {
        let idx = ((round.saturating_sub(1)) as usize).min(self.waves.len() - 1);
        &self.waves[idx]
    }
}
