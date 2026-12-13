use game_core::blessings::BlessingId;
use game_core::config::HeroTrait;

use crate::i18n::Language;

impl Language {
    pub fn btn_audio_on(self) -> &'static str {
        match self {
            Language::Zh => "♪ 音效 [M]",
            Language::En => "♪ Audio [M]",
            Language::Fr => "♪ Audio [M]",
            Language::Ja => "♪ 音声 [M]",
            Language::Ru => "♪ Звук [M]",
        }
    }

    pub fn btn_audio_muted(self) -> &'static str {
        match self {
            Language::Zh => "静音 [M]",
            Language::En => "Muted [M]",
            Language::Fr => "Muet [M]",
            Language::Ja => "消音 [M]",
            Language::Ru => "Тихо [M]",
        }
    }

    pub fn btn_endless(self) -> &'static str {
        match self {
            Language::Zh => "★ 无尽试炼 (R9+)",
            Language::En => "★ Endless Mode (R9+)",
            Language::Fr => "★ Mode Infini (R9+)",
            Language::Ja => "★ 無限試練 (R9+)",
            Language::Ru => "★ Бесконечный (R9+)",
        }
    }

    pub fn blessing_modal_title(self) -> &'static str {
        match self {
            Language::Zh => "★ 五行天命 · 三选一强化 ★",
            Language::En => "★ WUXING BLESSING · CHOOSE ONE AUGMENT ★",
            Language::Fr => "★ BÉNÉDICTION WUXING · CHOISISSEZ ★",
            Language::Ja => "★ 五行天命 · 強化を1つ選択 ★",
            Language::Ru => "★ БЛАГОСЛОВЕНИЕ У-СИН · ВЫБЕРИТЕ 1 ★",
        }
    }

    pub fn blessing_modal_subtitle(self) -> &'static str {
        match self {
            Language::Zh => "每局随机抽取，点击下方任意天命卡立即生效并伴随整场试炼：",
            Language::En => "Choose a permanent Roguelike Blessing to shape your build this run:",
            Language::Fr => "Choisissez une bénédiction permanente pour renforcer votre équipe :",
            Language::Ja => "今回のプレイ中ずっと有効なローグライク強化を1つ選んでください：",
            Language::Ru => "Выберите постоянное усиление для вашей стратегии в этом забеге:",
        }
    }

    pub fn label_active_blessings(self) -> &'static str {
        match self {
            Language::Zh => "已获五行天命:",
            Language::En => "Active Blessings:",
            Language::Fr => "Bénédictions:",
            Language::Ja => "発動中の天命:",
            Language::Ru => "Благословения:",
        }
    }

    pub fn label_signature_trait(self) -> &'static str {
        match self {
            Language::Zh => "人物特质",
            Language::En => "Hero Trait",
            Language::Fr => "Trait",
            Language::Ja => "固有特性",
            Language::Ru => "Талант",
        }
    }

    pub fn blessing_name(self, b: BlessingId) -> &'static str {
        match (self, b) {
            (Language::Zh, BlessingId::ManaSurge) => "灵脉涌动",
            (Language::Zh, BlessingId::GoldenInterest) => "聚宝盆",
            (Language::Zh, BlessingId::BloodFury) => "破釜沉舟",
            (Language::Zh, BlessingId::BastionVow) => "金钟罩",
            (Language::Zh, BlessingId::MasterSmith) => "天匠锻造",
            (Language::Zh, BlessingId::WuxingResonance) => "五行共鸣",
            (Language::Zh, BlessingId::ArcaneOverload) => "奥术超载",
            (Language::Zh, BlessingId::LethalEdge) => "狂战暴击",
            (Language::Zh, BlessingId::TacticianCrown) => "统帅之冠",
            (Language::En, BlessingId::ManaSurge) => "Mana Surge",
            (Language::En, BlessingId::GoldenInterest) => "Golden Interest",
            (Language::En, BlessingId::BloodFury) => "Blood Fury",
            (Language::En, BlessingId::BastionVow) => "Bastion Vow",
            (Language::En, BlessingId::MasterSmith) => "Master Smith",
            (Language::En, BlessingId::WuxingResonance) => "Wuxing Resonance",
            (Language::En, BlessingId::ArcaneOverload) => "Arcane Overload",
            (Language::En, BlessingId::LethalEdge) => "Lethal Edge",
            (Language::En, BlessingId::TacticianCrown) => "Tactician's Crown",
            (Language::Fr, BlessingId::ManaSurge) => "Flux de Mana",
            (Language::Fr, BlessingId::GoldenInterest) => "Trésor d'Or",
            (Language::Fr, BlessingId::BloodFury) => "Fureur Sanguine",
            (Language::Fr, BlessingId::BastionVow) => "Vœu du Bastion",
            (Language::Fr, BlessingId::MasterSmith) => "Maître Forgeron",
            (Language::Fr, BlessingId::WuxingResonance) => "Résonance Wuxing",
            (Language::Fr, BlessingId::ArcaneOverload) => "Surcharge Arcane",
            (Language::Fr, BlessingId::LethalEdge) => "Lame Fatale",
            (Language::Fr, BlessingId::TacticianCrown) => "Couronne Tactique",
            (Language::Ja, BlessingId::ManaSurge) => "霊脈奔流",
            (Language::Ja, BlessingId::GoldenInterest) => "招財進宝",
            (Language::Ja, BlessingId::BloodFury) => "背水一戦",
            (Language::Ja, BlessingId::BastionVow) => "金鐘守護",
            (Language::Ja, BlessingId::MasterSmith) => "神匠鍛造",
            (Language::Ja, BlessingId::WuxingResonance) => "五行共鳴",
            (Language::Ja, BlessingId::ArcaneOverload) => "秘術過負荷",
            (Language::Ja, BlessingId::LethalEdge) => "必殺の刃",
            (Language::Ja, BlessingId::TacticianCrown) => "統帥の冠",
            (Language::Ru, BlessingId::ManaSurge) => "Прилив маны",
            (Language::Ru, BlessingId::GoldenInterest) => "Золотой запас",
            (Language::Ru, BlessingId::BloodFury) => "Ярость крови",
            (Language::Ru, BlessingId::BastionVow) => "Клятва щита",
            (Language::Ru, BlessingId::MasterSmith) => "Мастер кузни",
            (Language::Ru, BlessingId::WuxingResonance) => "Резонанс У-Син",
            (Language::Ru, BlessingId::ArcaneOverload) => "Перегрузка магии",
            (Language::Ru, BlessingId::LethalEdge) => "Смертный клинок",
            (Language::Ru, BlessingId::TacticianCrown) => "Корона тактика",
        }
    }

    pub fn blessing_desc(self, b: BlessingId) -> &'static str {
        match (self, b) {
            (Language::Zh, BlessingId::ManaSurge) => "开局全体友军获得 +25 初始法力值，抢先释放首轮技能！",
            (Language::Zh, BlessingId::GoldenInterest) => "立即获得 +12 金币，并将每回合利息上限从 5 金提升至 8 金。",
            (Language::Zh, BlessingId::BloodFury) => "全体友军永久获得 +25% 攻击速度与 +15% 生命偷取。",
            (Language::Zh, BlessingId::BastionVow) => "开局全体友军获得 18% 最大生命值的护盾。",
            (Language::Zh, BlessingId::MasterSmith) => "立即随机获得 2 颗基础五行灵珠，快速合成高阶神器！",
            (Language::Zh, BlessingId::WuxingResonance) => "相生连线效果翻倍：每次充能 +6 蓝，每条入边 +10% 增伤！",
            (Language::Zh, BlessingId::ArcaneOverload) => "全体友军永久获得 +35% 技能强度，法师阵容核爆输出。",
            (Language::Zh, BlessingId::LethalEdge) => "全体友军永久获得 +25% 暴击率与 +20 基础攻击力。",
            (Language::Zh, BlessingId::TacticianCrown) => "永久提升 +1 最大上阵人口上限，多上一名核心棋子！",
            (Language::En, BlessingId::ManaSurge) => "All allies start combat with +25 Mana for rapid opening casts.",
            (Language::En, BlessingId::GoldenInterest) => "Gain +12g immediately & raise max interest cap from 5g to 8g.",
            (Language::En, BlessingId::BloodFury) => "All allies gain +25% Attack Speed and +15% Lifesteal.",
            (Language::En, BlessingId::BastionVow) => "All allies start combat with an 18% Max HP shield.",
            (Language::En, BlessingId::MasterSmith) => "Immediately receive 2 random Base Five-Element Orbs!",
            (Language::En, BlessingId::WuxingResonance) => "Generation Links doubled: +6 Mana/hit & +10% Dmg Amp per link!",
            (Language::En, BlessingId::ArcaneOverload) => "All allies gain +35% Spell Power.",
            (Language::En, BlessingId::LethalEdge) => "All allies gain +25% Crit Chance and +20 Base ATK.",
            (Language::En, BlessingId::TacticianCrown) => "Permanently gain +1 Max Board Unit capacity!",
            (Language::Fr, BlessingId::ManaSurge) => "Vos alliés commencent le combat avec +25 PM.",
            (Language::Fr, BlessingId::GoldenInterest) => "+12 or immédiat et plafond d'intérêts porté à 8 or.",
            (Language::Fr, BlessingId::BloodFury) => "Alliés : +25% Vitesse d'attaque et +15% Vol de vie.",
            (Language::Fr, BlessingId::BastionVow) => "Vos alliés débutent avec un bouclier de 18% PV max.",
            (Language::Fr, BlessingId::MasterSmith) => "Recevez immédiatement 2 Orbes élémentaires aléatoires.",
            (Language::Fr, BlessingId::WuxingResonance) => "Liens Wuxing doublés : +6 PM et +10% dégâts par lien.",
            (Language::Fr, BlessingId::ArcaneOverload) => "Vos alliés gagnent +35% Puissance de sort.",
            (Language::Fr, BlessingId::LethalEdge) => "Vos alliés gagnent +25% Critique et +20 ATQ.",
            (Language::Fr, BlessingId::TacticianCrown) => "+1 unité maximale sur le plateau en permanence !",
            (Language::Ja, BlessingId::ManaSurge) => "戦闘開始時、全味方の初期MP +25。",
            (Language::Ja, BlessingId::GoldenInterest) => "即座に +12G 獲得し、利子上限を 5G→8G に拡張。",
            (Language::Ja, BlessingId::BloodFury) => "全味方の攻撃速度 +25%、吸血 +15%。",
            (Language::Ja, BlessingId::BastionVow) => "戦闘開始時、全味方に最大HPの18%シールド付与。",
            (Language::Ja, BlessingId::MasterSmith) => "ランダムな基本五行霊珠を即座に2個獲得！",
            (Language::Ja, BlessingId::WuxingResonance) => "相生リンク効果2倍：+6 MP供給 & 1本につき +10% ダメージ増！",
            (Language::Ja, BlessingId::ArcaneOverload) => "全味方のスキル威力 +35%。",
            (Language::Ja, BlessingId::LethalEdge) => "全味方の会心率 +25%、基礎攻撃力 +20。",
            (Language::Ja, BlessingId::TacticianCrown) => "最大配置ユニット上限を永続で +1！",
            (Language::Ru, BlessingId::ManaSurge) => "Союзники начинают бой с +25 маны.",
            (Language::Ru, BlessingId::GoldenInterest) => "+12 золота сейчас и лимит процентов повышен до 8з.",
            (Language::Ru, BlessingId::BloodFury) => "Союзники: +25% скорости атаки и +15% вампиризма.",
            (Language::Ru, BlessingId::BastionVow) => "Союзники начинают бой со щитом 18% от макс. HP.",
            (Language::Ru, BlessingId::MasterSmith) => "Немедленно получите 2 случайные базовые сферы стихий!",
            (Language::Ru, BlessingId::WuxingResonance) => "Связи У-Син удвоены: +6 МП и +10% урона за связь!",
            (Language::Ru, BlessingId::ArcaneOverload) => "Союзники получают +35% силы заклинаний.",
            (Language::Ru, BlessingId::LethalEdge) => "Союзники получают +25% крита и +20 к базовой АТК.",
            (Language::Ru, BlessingId::TacticianCrown) => "Навсегда +1 к максимуму юнитов на поле!",
        }
    }

    pub fn describe_hero_trait(self, trait_id: HeroTrait) -> &'static str {
        match (self, trait_id) {
            (Language::Zh, HeroTrait::FortressWall) => "【镇关铁壁】开局自带 25% 最大生命护盾，稳固前排。",
            (Language::Zh, HeroTrait::KeenEye) => "【百步穿杨】每 2 次普攻永久 +12% 攻速（最高 +60%）。",
            (Language::Zh, HeroTrait::SpringFountain) => "【灵泉涌动】施法时额外为相邻友军恢复 +12 点法力。",
            (Language::Zh, HeroTrait::Pyroclasm) => "【炽焰灼心】每次普攻附带 2 秒灼烧（10 点/秒）。",
            (Language::Zh, HeroTrait::IronBody) => "【不动明王】生命值高于 50% 时所受伤害降低 15%。",
            (Language::Zh, HeroTrait::WindwalkCrit) => "【疾风步斩】基础暴击 +15%，每局首击必触发 220% 暴击！",
            (Language::Zh, HeroTrait::LivingBark) => "【古树生机】每秒额外回复 2.5% 最大生命值。",
            (Language::Zh, HeroTrait::Permafrost) => "【极寒永冻】每次普攻额外叠加 1 层玄冰寒意。",
            (Language::Zh, HeroTrait::FlameTempo) => "【烈火狂舞】每次施法后永久 +25% 攻速（最多叠 2 层）。",
            (Language::Zh, HeroTrait::Earthshaker) => "【震地践踏】每第 4 次普攻对目标周围 1 格顺劈 160% 攻击力伤害。",
            (Language::Zh, HeroTrait::DivineBulwark) => "【圣盾庇护】首次生命低于 40% 时获得 35% 最大生命圣光护盾！",
            (Language::Zh, HeroTrait::PlagueMaster) => "【万毒之宗】普攻必定附带 1 层无限叠毒（可与剧毒羁绊叠加）。",
            (Language::Zh, HeroTrait::TidalFury) => "【沧海潮涌】开局自带 +30 点法力，极速启动叉状闪电。",
            (Language::Zh, HeroTrait::RebirthEmber) => "【涅槃重生】每局首次阵亡时浴火重生（40% 血）并引爆周围 180 火焰伤害！",
            (Language::Zh, HeroTrait::AvatarForm) => "【天神下凡】施放风暴之锤后永久获得 +6 护甲与 +20 攻击力！",
            (Language::Zh, HeroTrait::ChaosAscension) => "【太初混沌】开局自带 +35 法力且全伤害额外提升 +20%！",
            (_, HeroTrait::FortressWall) => "[Fortress Wall] Starts battle with a 25% Max HP shield.",
            (_, HeroTrait::KeenEye) => "[Keen Eye] Gains +12% Attack Speed every 2 attacks (up to +60%).",
            (_, HeroTrait::SpringFountain) => "[Spring Fountain] Casting restores +12 Mana to adjacent allies.",
            (_, HeroTrait::Pyroclasm) => "[Pyroclasm] Basic attacks ignite target for 10 Burn DPS (2s).",
            (_, HeroTrait::IronBody) => "[Iron Body] Takes 15% reduced damage while above 50% HP.",
            (_, HeroTrait::WindwalkCrit) => "[Windwalk] +15% Crit; first attack each battle is a guaranteed 220% crit!",
            (_, HeroTrait::LivingBark) => "[Living Bark] Regenerates an extra 2.5% Max HP every second.",
            (_, HeroTrait::Permafrost) => "[Permafrost] Basic attacks apply +1 extra XuanBing Chill stack.",
            (_, HeroTrait::FlameTempo) => "[Flame Tempo] Casting grants +25% Attack Speed (up to 2 stacks).",
            (_, HeroTrait::Earthshaker) => "[Earthshaker] Every 4th attack cleaves 160% ATK within 1 hex.",
            (_, HeroTrait::DivineBulwark) => "[Divine Bulwark] First time below 40% HP, gains a 35% Max HP shield!",
            (_, HeroTrait::PlagueMaster) => "[Plague Master] Attacks always apply +1 stacking Poison.",
            (_, HeroTrait::TidalFury) => "[Tidal Fury] Starts combat with +30 Mana.",
            (_, HeroTrait::RebirthEmber) => "[Phoenix Rebirth] Once per battle, revives at 40% HP & blasts nearby foes!",
            (_, HeroTrait::AvatarForm) => "[Avatar] Casting Storm Bolt grants +6 Armor & +20 ATK for the battle!",
            (_, HeroTrait::ChaosAscension) => "[Chaos Ascension] Starts with +35 Mana & +20% Damage Amp!",
        }
    }
}
