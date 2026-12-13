use game_core::aura::{AuraKind, AuraSpec};
use game_core::config::SpellKind;
use game_core::elements::Element;
use game_core::items::OrbEffect;
use game_core::synergy::DerivedSynergy;

use crate::i18n::Language;

impl Language {
    pub fn btn_codex(self) -> &'static str {
        match self {
            Language::Zh => "棋子池 [C]",
            Language::En => "Hero Pool [C]",
            Language::Fr => "Héros [C]",
            Language::Ja => "図鑑 [C]",
            Language::Ru => "Герои [C]",
        }
    }

    pub fn btn_inspect_detail(self) -> &'static str {
        match self {
            Language::Zh => "查看详细能力 [C]",
            Language::En => "Full Hero Details [C]",
            Language::Fr => "Détails complets [C]",
            Language::Ja => "詳細能力を見る [C]",
            Language::Ru => "Подробно [C]",
        }
    }

    pub fn btn_close_codex(self) -> &'static str {
        match self {
            Language::Zh => "关闭 [Esc]",
            Language::En => "Close [Esc]",
            Language::Fr => "Fermer [Échap]",
            Language::Ja => "閉じる [Esc]",
            Language::Ru => "Закрыть [Esc]",
        }
    }

    pub fn codex_title(self) -> &'static str {
        match self {
            Language::Zh => "五行棋子池 · 全英雄能力图鉴",
            Language::En => "Hero Pool · Full Ability & Scaling Codex",
            Language::Fr => "Pool de Héros · Codex Complet",
            Language::Ja => "ヒーロープール · 全能力図鑑",
            Language::Ru => "Пул героев · Полный справочник",
        }
    }

    pub fn codex_all_filter(self) -> &'static str {
        match self {
            Language::Zh => "全部",
            Language::En => "All",
            Language::Fr => "Tous",
            Language::Ja => "全て",
            Language::Ru => "Все",
        }
    }

    pub fn codex_odds_line(self, level: u8, odds: [u32; 5], shown: usize, total: usize) -> String {
        let [o1, o2, o3, o4, o5] = odds;
        match self {
            Language::Zh => format!(
                "当前 Lv.{level} 商店刷新概率：1费 {o1}% · 2费 {o2}% · 3费 {o3}% · 4费 {o4}% · 5费 {o5}%   |   显示 {shown}/{total} 名棋子"
            ),
            Language::En => format!(
                "Lv.{level} Shop Odds: 1g {o1}% · 2g {o2}% · 3g {o3}% · 4g {o4}% · 5g {o5}%   |   Showing {shown}/{total} heroes"
            ),
            Language::Fr => format!(
                "Probabilités Niv.{level} : 1o {o1}% · 2o {o2}% · 3o {o3}% · 4o {o4}% · 5o {o5}%   |   {shown}/{total} héros"
            ),
            Language::Ja => format!(
                "現在 Lv.{level} 出現率：1G {o1}% · 2G {o2}% · 3G {o3}% · 4G {o4}% · 5G {o5}%   |   表示 {shown}/{total}"
            ),
            Language::Ru => format!(
                "Шансы Ур.{level}: 1з {o1}% · 2з {o2}% · 3з {o3}% · 4з {o4}% · 5з {o5}%   |   Показано {shown}/{total}"
            ),
        }
    }

    pub fn codex_section_skill(self) -> &'static str {
        match self {
            Language::Zh => "【主动技能】",
            Language::En => "[Active Skill]",
            Language::Fr => "[Compétence Active]",
            Language::Ja => "【アクティブスキル】",
            Language::Ru => "[Активный навык]",
        }
    }

    pub fn codex_section_passives(self) -> &'static str {
        match self {
            Language::Zh => "【天生光环与法球】",
            Language::En => "[Innate Aura & Orb Effect]",
            Language::Fr => "[Aura & Orbe Innés]",
            Language::Ja => "【固有オーラ・オーブ効果】",
            Language::Ru => "[Врождённая аура и сфера]",
        }
    }

    pub fn codex_section_wuxing(self) -> &'static str {
        match self {
            Language::Zh => "【五行克制与羁绊配合】",
            Language::En => "[Five-Element Matchups & Synergies]",
            Language::Fr => "[Éléments & Synergies]",
            Language::Ja => "【五行相性・シナジー構成】",
            Language::Ru => "[Стихии и синергии]",
        }
    }

    pub fn describe_spell(self, kind: &SpellKind) -> String {
        match *kind {
            SpellKind::ArmorShredStrike {
                damage_mult_pct,
                armor_shred,
                duration_ticks,
            } => {
                let sec = duration_ticks as f32 / 20.0;
                match self {
                    Language::Zh => format!(
                        "重击最近敌人造成 {damage_mult_pct}% 攻击力伤害（受法强加成），并削减 {armor_shred} 点护甲，持续 {sec:.1} 秒。"
                    ),
                    Language::En => format!(
                        "Strikes nearest enemy for {damage_mult_pct}% ATK (scales with Spell Power) and shreds {armor_shred} Armor for {sec:.1}s."
                    ),
                    Language::Fr => format!(
                        "Frappe la cible proche pour {damage_mult_pct}% ATQ et réduit l'Armure de {armor_shred} pendant {sec:.1}s."
                    ),
                    Language::Ja => format!(
                        "最寄りの敵に攻撃力の {damage_mult_pct}% ダメージを与え、{sec:.1}秒間防御力を {armor_shred} 減少。"
                    ),
                    Language::Ru => format!(
                        "Удар по ближайшему врагу на {damage_mult_pct}% АТК, снижает броню на {armor_shred} на {sec:.1}с."
                    ),
                }
            }
            SpellKind::MultiShot {
                targets,
                damage_mult_pct,
            } => match self {
                Language::Zh => {
                    format!("同时锁定最近 {targets} 名敌人齐射，每名造成 {damage_mult_pct}% 攻击力伤害。")
                }
                Language::En => {
                    format!("Fires at up to {targets} nearest enemies for {damage_mult_pct}% ATK each.")
                }
                Language::Fr => {
                    format!("Tire sur {targets} ennemis proches pour {damage_mult_pct}% ATQ chacun.")
                }
                Language::Ja => {
                    format!("近い敵 {targets} 体に同時射撃、各々攻撃力の {damage_mult_pct}% ダメージ。")
                }
                Language::Ru => {
                    format!("Залп по {targets} ближайшим врагам по {damage_mult_pct}% АТК каждому.")
                }
            },
            SpellKind::HealLowestAlly { amount } => match self {
                Language::Zh => format!("治疗损失生命最多的友军 {amount} 点生命值（受法强加成）。"),
                Language::En => format!("Heals the most injured ally for {amount} HP (scales with Spell Power)."),
                Language::Fr => format!("Soigne l'allié le plus blessé de {amount} PV (selon Puissance)."),
                Language::Ja => format!("最もHPが減っている味方を {amount} 回復（魔力反映）。"),
                Language::Ru => format!("Лечит самого раненого союзника на {amount} HP (от силы магии)."),
            },
            SpellKind::AoeNuke { damage, radius_hex } => match self {
                Language::Zh => {
                    format!("对目标周围 {radius_hex} 格内所有敌人造成 {damage} 点范围伤害（受法强加成）。")
                }
                Language::En => format!(
                    "Deals {damage} AoE damage (scales with Spell Power) to enemies within {radius_hex} hex(es)."
                ),
                Language::Fr => {
                    format!("Inflige {damage} dégâts de zone dans un rayon de {radius_hex} case(s).")
                }
                Language::Ja => {
                    format!("周囲 {radius_hex} マス以内の敵全体に {damage} ダメージ（魔力反映）。")
                }
                Language::Ru => {
                    format!("Наносит {damage} урона по области в радиусе {radius_hex} гекс(ов).")
                }
            },
            SpellKind::SelfShieldAndTaunt { shield, stun_ticks } => {
                let sec = stun_ticks as f32 / 20.0;
                match self {
                    Language::Zh => format!(
                        "自身获得 {shield} 点护盾（受法强加成），并震晕周围 1 格内所有敌人 {sec:.1} 秒。"
                    ),
                    Language::En => format!(
                        "Gains {shield} Shield (scales with Spell Power) and stuns adjacent enemies for {sec:.1}s."
                    ),
                    Language::Fr => {
                        format!("Gagne {shield} Bouclier et étourdit les ennemis adjacents {sec:.1}s.")
                    }
                    Language::Ja => {
                        format!("自身に {shield} シールドを張り、隣接する敵を {sec:.1}秒スタン。")
                    }
                    Language::Ru => {
                        format!("Получает щит {shield} и оглушает соседних врагов на {sec:.1}с.")
                    }
                }
            }
            SpellKind::SingleStunNuke { damage, stun_ticks } => {
                let sec = stun_ticks as f32 / 20.0;
                match self {
                    Language::Zh => {
                        format!("重创最近敌人造成 {damage} 点伤害（受法强加成）并眩晕 {sec:.2} 秒。")
                    }
                    Language::En => format!(
                        "Blasts nearest enemy for {damage} damage (scales with Spell Power) and stuns for {sec:.2}s."
                    ),
                    Language::Fr => {
                        format!("Inflige {damage} dégâts à la cible proche et l'étourdit {sec:.2}s.")
                    }
                    Language::Ja => {
                        format!("最寄りの敵に {damage} ダメージを与え {sec:.2}秒間スタン。")
                    }
                    Language::Ru => {
                        format!("Наносит {damage} урона ближайшему врагу и оглушает на {sec:.2}с.")
                    }
                }
            }
            SpellKind::FrostNova {
                damage,
                radius_hex,
                slow_ticks,
            } => {
                let sec = slow_ticks as f32 / 20.0;
                match self {
                    Language::Zh => format!(
                        "释放霜冻新星：对 {radius_hex} 格内敌军造成 {damage} 伤，减速 {sec:.1} 秒并叠加 1 层玄冰寒意。"
                    ),
                    Language::En => format!(
                        "Frost Nova in {radius_hex} hexes: {damage} dmg, {sec:.1}s slow & +1 Chill stack."
                    ),
                    Language::Fr => format!(
                        "Nova de givre ({radius_hex} cases) : {damage} dégâts, ralenti {sec:.1}s + 1 Givre."
                    ),
                    Language::Ja => format!(
                        "範囲 {radius_hex} マスに {damage} ダメージ、{sec:.1}秒減速＋寒気1層付与。"
                    ),
                    Language::Ru => format!(
                        "Кольцо льда ({radius_hex} гекс.): {damage} урона, замедление {sec:.1}с и +1 холод."
                    ),
                }
            }
            SpellKind::AoeStun {
                damage,
                radius_hex,
                stun_ticks,
            } => {
                let sec = stun_ticks as f32 / 20.0;
                match self {
                    Language::Zh => format!(
                        "震击周围 {radius_hex} 格内敌军，造成 {damage} 点伤害（受法强加成）并眩晕 {sec:.1} 秒。"
                    ),
                    Language::En => format!(
                        "Slams enemies within {radius_hex} hex(es) for {damage} damage and stuns for {sec:.1}s."
                    ),
                    Language::Fr => {
                        format!("Frappe dans {radius_hex} case(s) : {damage} dégâts et étourdit {sec:.1}s.")
                    }
                    Language::Ja => {
                        format!("周囲 {radius_hex} マスに {damage} ダメージと {sec:.1}秒の範囲スタン。")
                    }
                    Language::Ru => {
                        format!("Удар по области ({radius_hex} гекс.): {damage} урона и стан {sec:.1}с.")
                    }
                }
            }
            SpellKind::ChainLightning { damage, bounces } => match self {
                Language::Zh => {
                    format!("释放连锁闪电在最多 {bounces} 名敌军间弹射，每名造成 {damage} 点伤害（受法强加成）。")
                }
                Language::En => format!(
                    "Chain Lightning bouncing across up to {bounces} enemies for {damage} damage each."
                ),
                Language::Fr => format!(
                    "Chaîne d'éclairs sur {bounces} ennemis maximum ({damage} dégâts chacun)."
                ),
                Language::Ja => {
                    format!("最大 {bounces} 体に連鎖する雷撃を放ち、各 {damage} ダメージ（魔力反映）。")
                }
                Language::Ru => {
                    format!("Цепная молния до {bounces} врагов по {damage} урона каждому.")
                }
            },
        }
    }

    pub fn describe_aura(self, aura: &AuraSpec) -> String {
        let target = match (self, aura.target_allies) {
            (Language::Zh, true) => "友军",
            (Language::Zh, false) => "敌军",
            (Language::En, true) => "Allies",
            (Language::En, false) => "Enemies",
            (Language::Fr, true) => "Alliés",
            (Language::Fr, false) => "Ennemis",
            (Language::Ja, true) => "味方",
            (Language::Ja, false) => "敵",
            (Language::Ru, true) => "Союзники",
            (Language::Ru, false) => "Враги",
        };
        let stat = match (self, aura.kind) {
            (Language::Zh, AuraKind::ArmorBonus) => format!("{:+} 护甲", aura.value),
            (Language::Zh, AuraKind::AttackSpeedPctBonus) => format!("{:+}% 攻速", aura.value),
            (Language::Zh, AuraKind::ManaRegenBonus) => format!("{:+} 回蓝/秒", aura.value),
            (Language::Zh, AuraKind::AttackBonus) => format!("{:+} 攻击力", aura.value),
            (Language::En, AuraKind::ArmorBonus) => format!("{:+} Armor", aura.value),
            (Language::En, AuraKind::AttackSpeedPctBonus) => format!("{:+}% AS", aura.value),
            (Language::En, AuraKind::ManaRegenBonus) => format!("{:+} MP/s", aura.value),
            (Language::En, AuraKind::AttackBonus) => format!("{:+} ATK", aura.value),
            (Language::Fr, AuraKind::ArmorBonus) => format!("{:+} Armure", aura.value),
            (Language::Fr, AuraKind::AttackSpeedPctBonus) => format!("{:+}% Vit.", aura.value),
            (Language::Fr, AuraKind::ManaRegenBonus) => format!("{:+} PM/s", aura.value),
            (Language::Fr, AuraKind::AttackBonus) => format!("{:+} ATQ", aura.value),
            (Language::Ja, AuraKind::ArmorBonus) => format!("防御 {:+}", aura.value),
            (Language::Ja, AuraKind::AttackSpeedPctBonus) => format!("攻速 {:+}%", aura.value),
            (Language::Ja, AuraKind::ManaRegenBonus) => format!("MP回復 {:+}/秒", aura.value),
            (Language::Ja, AuraKind::AttackBonus) => format!("攻撃力 {:+}", aura.value),
            (Language::Ru, AuraKind::ArmorBonus) => format!("{:+} броня", aura.value),
            (Language::Ru, AuraKind::AttackSpeedPctBonus) => format!("{:+}% скор.", aura.value),
            (Language::Ru, AuraKind::ManaRegenBonus) => format!("{:+} МП/с", aura.value),
            (Language::Ru, AuraKind::AttackBonus) => format!("{:+} АТК", aura.value),
        };
        match self {
            Language::Zh => format!("光环（{}格 {}）：{}", aura.radius_hex, target, stat),
            Language::En => format!("Aura ({} hex {target}): {stat}", aura.radius_hex),
            Language::Fr => format!("Aura ({} cases, {target}) : {stat}", aura.radius_hex),
            Language::Ja => format!("オーラ（{}マス {target}）：{stat}", aura.radius_hex),
            Language::Ru => format!("Аура ({} гекс., {target}): {stat}", aura.radius_hex),
        }
    }

    pub fn describe_orb(self, orb: OrbEffect) -> &'static str {
        match (self, orb) {
            (Language::Zh, OrbEffect::Corrosion) => "腐蚀法球：普攻降低目标 5 点护甲（持续 4 秒，可破负甲）",
            (Language::Zh, OrbEffect::Frost) => "霜冻法球：普攻减速目标 30% 移速与攻速（持续 3 秒）",
            (Language::Zh, OrbEffect::Flame) => "烈焰法球：普攻对目标周围 1 格敌军溅射 35% 伤害",
            (Language::Zh, OrbEffect::Soul) => "噬魂法球：普攻附带 20% 吸血并削减目标 12 点法力",
            (Language::En, OrbEffect::Corrosion) => "Corrosion Orb: Attacks shred 5 Armor for 4s (can go negative)",
            (Language::En, OrbEffect::Frost) => "Frost Orb: Attacks slow move & attack speed by 30% for 3s",
            (Language::En, OrbEffect::Flame) => "Flame Orb: Attacks splash 35% fire damage within 1 hex",
            (Language::En, OrbEffect::Soul) => "Soul Orb: Attacks gain 20% lifesteal & burn 12 target mana",
            (Language::Fr, OrbEffect::Corrosion) => "Orbe Corrosion : -5 Armure pendant 4s à l'attaque",
            (Language::Fr, OrbEffect::Frost) => "Orbe Givre : -30% vitesse d'attaque & déplacement (3s)",
            (Language::Fr, OrbEffect::Flame) => "Orbe Flamme : 35% dégâts de zone (1 case)",
            (Language::Fr, OrbEffect::Soul) => "Orbe Âme : +20% vol de vie et -12 PM à la cible",
            (Language::Ja, OrbEffect::Corrosion) => "腐食オーブ：通常攻撃で4秒間防御-5（マイナス可）",
            (Language::Ja, OrbEffect::Frost) => "霜凍オーブ：通常攻撃で3秒間移動・攻撃速度-30%",
            (Language::Ja, OrbEffect::Flame) => "烈焔オーブ：通常攻撃で周囲1マスに35%範囲ダメージ",
            (Language::Ja, OrbEffect::Soul) => "噬魂オーブ：通常攻撃で20%吸血＋敵MP12減少",
            (Language::Ru, OrbEffect::Corrosion) => "Сфера коррозии: -5 брони на 4с (может уйти в минус)",
            (Language::Ru, OrbEffect::Frost) => "Сфера льда: замедление атаки и бега на 30% (3с)",
            (Language::Ru, OrbEffect::Flame) => "Сфера огня: 35% сплэш-урон в радиусе 1 гекса",
            (Language::Ru, OrbEffect::Soul) => "Сфера душ: 20% вампиризм и сжигание 12 маны",
        }
    }

    pub fn describe_element_wuxing(self, elem: Element) -> String {
        if elem == Element::Chaos {
            return match self {
                Language::Zh => "混沌无极：无视五行克制（恒定 100% 伤害），可独立激活混沌羁绊。".into(),
                Language::En => "Chaos (Wuji): Ignores all elemental counters (always 100% dmg).".into(),
                Language::Fr => "Chaos : Ignore tous les contres élémentaires (toujours 100%).".into(),
                Language::Ja => "混沌：全ての五行相性を無視（常に100%ダメージ）。".into(),
                Language::Ru => "Хаос: игнорирует все стихийные контры (всегда 100% урона).".into(),
            };
        }
        let counters = elem.countered_element().map(|e| self.element_name(e)).unwrap_or("-");
        let generates = elem.generated_element().map(|e| self.element_name(e)).unwrap_or("-");
        let derived: Vec<&str> = DerivedSynergy::ALL
            .iter()
            .filter(|d| {
                let (a, b) = d.required_pair();
                a == elem || b == elem
            })
            .map(|d| self.derived_synergy_name(*d))
            .collect();
        let derived_str = derived.join(" / ");

        match self {
            Language::Zh => format!(
                "克制：{counters}（135%伤+特效）  |  相生下家：{generates}（相邻攻击+3蓝）\n关联衍生羁绊：{derived_str}"
            ),
            Language::En => format!(
                "Counters: {counters} (135% + bonus)  |  Feeds: {generates} (+3 MP adjacent)\nDerived Synergies: {derived_str}"
            ),
            Language::Fr => format!(
                "Contre : {counters} (135%)  |  Nourrit : {generates} (+3 PM adjacent)\nSynergies : {derived_str}"
            ),
            Language::Ja => format!(
                "相克：{counters}（135%＋効果）  |  相生先：{generates}（隣接+3MP）\n派生シナジー：{derived_str}"
            ),
            Language::Ru => format!(
                "Контрит: {counters} (135%)  |  Питает: {generates} (+3 МП рядом)\nКомбо-синергии: {derived_str}"
            ),
        }
    }
}
