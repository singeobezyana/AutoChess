use rand::Rng;
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};

/// Roguelike WuXing Blessings (Augments) chosen after key trial rounds for high replayability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum BlessingId {
    /// 灵脉涌动: All allies start combat with +25 Mana.
    ManaSurge,
    /// 聚宝盆: Immediately +12g and raises max interest cap from 5g to 8g.
    GoldenInterest,
    /// 破釜沉舟: Allies gain +25% Attack Speed and +15% Lifesteal.
    BloodFury,
    /// 金钟罩: Allies start combat with an 18% Max HP Shield.
    BastionVow,
    /// 天匠锻造: Immediately receive 2 random Base Five-Element Orbs.
    MasterSmith,
    /// 五行共鸣: Generation Links grant +6 Mana (doubled) & +10% Damage Amp per incoming link.
    WuxingResonance,
    /// 奥术超载: Allies gain +35% Spell Power.
    ArcaneOverload,
    /// 狂战暴击: Allies gain +25% Crit Chance and +20 Base ATK.
    LethalEdge,
    /// 统帅之冠: Permanently +1 Max Board Unit capacity.
    TacticianCrown,
}

impl BlessingId {
    pub const ALL: [BlessingId; 9] = [
        BlessingId::ManaSurge,
        BlessingId::GoldenInterest,
        BlessingId::BloodFury,
        BlessingId::BastionVow,
        BlessingId::MasterSmith,
        BlessingId::WuxingResonance,
        BlessingId::ArcaneOverload,
        BlessingId::LethalEdge,
        BlessingId::TacticianCrown,
    ];

    pub fn roll_three(owned: &[BlessingId], rng: &mut ChaCha8Rng) -> Vec<BlessingId> {
        roll_blessing_choices(owned, rng)
    }
}

/// Deterministically pick up to 3 distinct unowned blessings for the player to choose from.
pub fn roll_blessing_choices(owned: &[BlessingId], rng: &mut ChaCha8Rng) -> Vec<BlessingId> {
    let mut pool: Vec<BlessingId> = BlessingId::ALL
        .iter()
        .copied()
        .filter(|b| !owned.contains(b))
        .collect();

    for i in (1..pool.len()).rev() {
        let j = rng.gen_range(0..=i);
        pool.swap(i, j);
    }
    pool.truncate(3);
    pool
}
