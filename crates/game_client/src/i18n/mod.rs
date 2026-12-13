mod codex;
mod traits;

use bevy::prelude::*;
use game_core::elements::Element;
use game_core::stats::PrimaryAttr;
use game_core::synergy::DerivedSynergy;

use crate::state::GamePhase;
use crate::theme::ThemeId;

/// Supported UI languages: Chinese, English, French, Japanese, Russian.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Language {
    #[default]
    Zh,
    En,
    Fr,
    Ja,
    Ru,
}

impl Language {
    pub fn next(self) -> Self {
        match self {
            Language::Zh => Language::En,
            Language::En => Language::Fr,
            Language::Fr => Language::Ja,
            Language::Ja => Language::Ru,
            Language::Ru => Language::Zh,
        }
    }

    pub fn short_label(self) -> &'static str {
        match self {
            Language::Zh => "中文",
            Language::En => "EN",
            Language::Fr => "FR",
            Language::Ja => "日本語",
            Language::Ru => "RU",
        }
    }

    pub fn is_cjk_names(self) -> bool {
        matches!(self, Language::Zh)
    }

    pub fn game_title(self) -> &'static str {
        match self {
            Language::Zh => "五行自走棋",
            Language::En => "WUXING AUTO-CHESS",
            Language::Fr => "WUXING AUTO-CHESS",
            Language::Ja => "五行オートチェス",
            Language::Ru => "У-СИН АВТОШАХМАТЫ",
        }
    }

    pub fn phase_label(self, phase: GamePhase) -> &'static str {
        match (self, phase) {
            (Language::Zh, GamePhase::Prep) => "备战",
            (Language::Zh, GamePhase::Combat) => "战斗",
            (Language::Zh, GamePhase::Victory) => "胜利",
            (Language::Zh, GamePhase::Defeat) => "战败",
            (Language::En, GamePhase::Prep) => "PREP",
            (Language::En, GamePhase::Combat) => "COMBAT",
            (Language::En, GamePhase::Victory) => "VICTORY",
            (Language::En, GamePhase::Defeat) => "DEFEAT",
            (Language::Fr, GamePhase::Prep) => "PRÉPA",
            (Language::Fr, GamePhase::Combat) => "COMBAT",
            (Language::Fr, GamePhase::Victory) => "VICTOIRE",
            (Language::Fr, GamePhase::Defeat) => "DÉFAITE",
            (Language::Ja, GamePhase::Prep) => "準備",
            (Language::Ja, GamePhase::Combat) => "戦闘",
            (Language::Ja, GamePhase::Victory) => "勝利",
            (Language::Ja, GamePhase::Defeat) => "敗北",
            (Language::Ru, GamePhase::Prep) => "ПОДГ.",
            (Language::Ru, GamePhase::Combat) => "БОЙ",
            (Language::Ru, GamePhase::Victory) => "ПОБЕДА",
            (Language::Ru, GamePhase::Defeat) => "ПОРАЖ.",
        }
    }

    pub fn theme_name(self, theme: ThemeId) -> &'static str {
        match (self, theme) {
            (Language::Zh, ThemeId::ObsidianNight) => "玄夜黑金",
            (Language::Zh, ThemeId::JadeInk) => "青玉水墨",
            (Language::Zh, ThemeId::CrimsonForge) => "赤焰熔炉",
            (Language::En, ThemeId::ObsidianNight) => "Obsidian",
            (Language::En, ThemeId::JadeInk) => "Jade Ink",
            (Language::En, ThemeId::CrimsonForge) => "Crimson",
            (Language::Fr, ThemeId::ObsidianNight) => "Obsidienne",
            (Language::Fr, ThemeId::JadeInk) => "Jade Encre",
            (Language::Fr, ThemeId::CrimsonForge) => "Forge",
            (Language::Ja, ThemeId::ObsidianNight) => "玄夜黒金",
            (Language::Ja, ThemeId::JadeInk) => "青玉水墨",
            (Language::Ja, ThemeId::CrimsonForge) => "紅蓮炉",
            (Language::Ru, ThemeId::ObsidianNight) => "Обсидиан",
            (Language::Ru, ThemeId::JadeInk) => "Нефрит",
            (Language::Ru, ThemeId::CrimsonForge) => "Кузня",
        }
    }

    pub fn element_name(self, elem: Element) -> &'static str {
        match (self, elem) {
            (Language::Zh, Element::Metal) => "金",
            (Language::Zh, Element::Wood) => "木",
            (Language::Zh, Element::Water) => "水",
            (Language::Zh, Element::Fire) => "火",
            (Language::Zh, Element::Earth) => "土",
            (Language::Zh, Element::Chaos) => "混沌",
            (Language::En, Element::Metal) => "Metal",
            (Language::En, Element::Wood) => "Wood",
            (Language::En, Element::Water) => "Water",
            (Language::En, Element::Fire) => "Fire",
            (Language::En, Element::Earth) => "Earth",
            (Language::En, Element::Chaos) => "Chaos",
            (Language::Fr, Element::Metal) => "Métal",
            (Language::Fr, Element::Wood) => "Bois",
            (Language::Fr, Element::Water) => "Eau",
            (Language::Fr, Element::Fire) => "Feu",
            (Language::Fr, Element::Earth) => "Terre",
            (Language::Fr, Element::Chaos) => "Chaos",
            (Language::Ja, Element::Metal) => "金",
            (Language::Ja, Element::Wood) => "木",
            (Language::Ja, Element::Water) => "水",
            (Language::Ja, Element::Fire) => "火",
            (Language::Ja, Element::Earth) => "土",
            (Language::Ja, Element::Chaos) => "混沌",
            (Language::Ru, Element::Metal) => "Металл",
            (Language::Ru, Element::Wood) => "Дерево",
            (Language::Ru, Element::Water) => "Вода",
            (Language::Ru, Element::Fire) => "Огонь",
            (Language::Ru, Element::Earth) => "Земля",
            (Language::Ru, Element::Chaos) => "Хаос",
        }
    }

    pub fn primary_attr_name(self, attr: PrimaryAttr) -> &'static str {
        match (self, attr) {
            (Language::Zh, PrimaryAttr::Str) => "力",
            (Language::Zh, PrimaryAttr::Agi) => "敏",
            (Language::Zh, PrimaryAttr::Int) => "智",
            (Language::En, PrimaryAttr::Str) => "STR",
            (Language::En, PrimaryAttr::Agi) => "AGI",
            (Language::En, PrimaryAttr::Int) => "INT",
            (Language::Fr, PrimaryAttr::Str) => "FOR",
            (Language::Fr, PrimaryAttr::Agi) => "AGI",
            (Language::Fr, PrimaryAttr::Int) => "INT",
            (Language::Ja, PrimaryAttr::Str) => "力",
            (Language::Ja, PrimaryAttr::Agi) => "敏",
            (Language::Ja, PrimaryAttr::Int) => "知",
            (Language::Ru, PrimaryAttr::Str) => "СИЛ",
            (Language::Ru, PrimaryAttr::Agi) => "ЛОВ",
            (Language::Ru, PrimaryAttr::Int) => "ИНТ",
        }
    }

    pub fn derived_synergy_name(self, syn: DerivedSynergy) -> &'static str {
        match (self, syn) {
            (Language::Zh, DerivedSynergy::XuanBing) => "玄冰 [金+水]",
            (Language::Zh, DerivedSynergy::TianLei) => "天雷 [木+火]",
            (Language::Zh, DerivedSynergy::RongYan) => "熔岩 [火+土]",
            (Language::Zh, DerivedSynergy::JuDu) => "剧毒 [水+木]",
            (Language::Zh, DerivedSynergy::XuanTie) => "玄铁 [土+金]",
            (Language::En, DerivedSynergy::XuanBing) => "Frost [M+Wa]",
            (Language::En, DerivedSynergy::TianLei) => "Storm [Wo+F]",
            (Language::En, DerivedSynergy::RongYan) => "Lava [F+E]",
            (Language::En, DerivedSynergy::JuDu) => "Venom [Wa+Wo]",
            (Language::En, DerivedSynergy::XuanTie) => "Iron [E+M]",
            (Language::Fr, DerivedSynergy::XuanBing) => "Givre [M+Eau]",
            (Language::Fr, DerivedSynergy::TianLei) => "Foudre [B+Feu]",
            (Language::Fr, DerivedSynergy::RongYan) => "Lave [Feu+T]",
            (Language::Fr, DerivedSynergy::JuDu) => "Venin [Eau+B]",
            (Language::Fr, DerivedSynergy::XuanTie) => "Fer [T+M]",
            (Language::Ja, DerivedSynergy::XuanBing) => "玄氷 [金+水]",
            (Language::Ja, DerivedSynergy::TianLei) => "天雷 [木+火]",
            (Language::Ja, DerivedSynergy::RongYan) => "溶岩 [火+土]",
            (Language::Ja, DerivedSynergy::JuDu) => "劇毒 [水+木]",
            (Language::Ja, DerivedSynergy::XuanTie) => "玄鉄 [土+金]",
            (Language::Ru, DerivedSynergy::XuanBing) => "Лёд [М+В]",
            (Language::Ru, DerivedSynergy::TianLei) => "Гроза [Д+О]",
            (Language::Ru, DerivedSynergy::RongYan) => "Лава [О+З]",
            (Language::Ru, DerivedSynergy::JuDu) => "Яд [В+Д]",
            (Language::Ru, DerivedSynergy::XuanTie) => "Сталь [З+М]",
        }
    }

    pub fn btn_start_combat(self) -> &'static str {
        match self {
            Language::Zh => "▶ 开始战斗 [Space]",
            Language::En => "▶ Start Combat [Space]",
            Language::Fr => "▶ Combattre [Espace]",
            Language::Ja => "▶ 戦闘開始 [Space]",
            Language::Ru => "▶ В бой [Space]",
        }
    }

    pub fn btn_help(self) -> &'static str {
        match self {
            Language::Zh => "? 玩法 [H]",
            Language::En => "? Guide [H]",
            Language::Fr => "? Aide [H]",
            Language::Ja => "? 遊び方 [H]",
            Language::Ru => "? Гайд [H]",
        }
    }

    pub fn btn_close_help(self) -> &'static str {
        match self {
            Language::Zh => "知道了，开始布阵！ [Esc]",
            Language::En => "Got it, Let's Play! [Esc]",
            Language::Fr => "Compris, jouons ! [Échap]",
            Language::Ja => "わかった、プレイする！ [Esc]",
            Language::Ru => "Понятно, в игру! [Esc]",
        }
    }

    pub fn role_tag(self, range: u32) -> &'static str {
        if range <= 1 {
            match self {
                Language::Zh => "近战",
                Language::En => "Melee",
                Language::Fr => "Mêlée",
                Language::Ja => "近接",
                Language::Ru => "Ближн.",
            }
        } else {
            match self {
                Language::Zh => "远程",
                Language::En => "Ranged",
                Language::Fr => "Dist.",
                Language::Ja => "遠隔",
                Language::Ru => "Дальн.",
            }
        }
    }

    pub fn copy_badge(self, owned_1star: usize) -> &'static str {
        match (self, owned_1star) {
            (Language::Zh, 2..) => "★买即升2★!",
            (Language::Zh, 1) => "已有1/3",
            (Language::En, 2..) => "★2★ UPGRADE!",
            (Language::En, 1) => "Own 1/3",
            (Language::Fr, 2..) => "★PASSAGE 2★!",
            (Language::Fr, 1) => "1/3",
            (Language::Ja, 2..) => "★購入で2★!",
            (Language::Ja, 1) => "所持1/3",
            (Language::Ru, 2..) => "★АП ДО 2★!",
            (Language::Ru, 1) => "Есть 1/3",
            _ => "",
        }
    }

    pub fn label_enemy_preview(self) -> &'static str {
        match self {
            Language::Zh => "[敌方预览]",
            Language::En => "[ENEMY]",
            Language::Fr => "[ENNEMI]",
            Language::Ja => "[敵ユニット]",
            Language::Ru => "[ВРАГ]",
        }
    }

    pub fn msg_bought_deployed(self, name: &str) -> String {
        match self {
            Language::Zh => format!("✓ 已购买【{name}】并自动上阵！点击棋子+绿格可调整站位"),
            Language::En => format!("✓ Bought [{name}] & auto-deployed! Click unit + green hex to reposition"),
            Language::Fr => format!("✓ [{name}] acheté et déployé ! Cliquez une case verte pour déplacer"),
            Language::Ja => format!("✓【{name}】を購入し自動配置！緑マスで位置調整できます"),
            Language::Ru => format!("✓ [{name}] куплен и выставлен! Нажмите зелёный гекс для переноса"),
        }
    }

    pub fn msg_bought_bench(self, name: &str) -> String {
        match self {
            Language::Zh => format!("✓ 已购买【{name}】放入备战席（人口已满，可点[升级]或换位）"),
            Language::En => format!("✓ Bought [{name}] to Bench (board full — Buy XP or swap)"),
            Language::Fr => format!("✓ [{name}] placé sur le banc (plateau plein — achetez de l'XP)"),
            Language::Ja => format!("✓【{name}】をベンチへ（上限到達：経験値購入または入替）"),
            Language::Ru => format!("✓ [{name}] на скамье (лимит поля — купите опыт или замените)"),
        }
    }

    pub fn msg_crafted(self, name: &str) -> String {
        match self {
            Language::Zh => format!("★ 合成神器【{name}】！点击该装备再点棋子即可穿戴"),
            Language::En => format!("★ Crafted [{name}]! Click it, then click a glowing unit to equip"),
            Language::Fr => format!("★ Forgé [{name}] ! Cliquez-le puis une unité pour équiper"),
            Language::Ja => format!("★【{name}】を合成！クリック後に味方を選んで装備"),
            Language::Ru => format!("★ Создано [{name}]! Нажмите на вещь, затем на юнит"),
        }
    }

    pub fn msg_equipped(self, name: &str) -> String {
        match self {
            Language::Zh => format!("✓ 已穿戴【{name}】！"),
            Language::En => format!("✓ Equipped [{name}]!"),
            Language::Fr => format!("✓ [{name}] équipé !"),
            Language::Ja => format!("✓【{name}】を装備しました！"),
            Language::Ru => format!("✓ Надето [{name}]!"),
        }
    }

    pub fn coach_step_buy(self, current: usize, cap: usize) -> String {
        match self {
            Language::Zh => format!("▶ 第 1 步：点击底部【商店】买卡（自动上阵 {current}/{cap}，悬停卡牌可看详情，3张同名升2★）"),
            Language::En => format!("▶ Step 1: Hover SHOP cards to inspect, click to buy & auto-deploy ({current}/{cap}, 3 copies = 2★)"),
            Language::Fr => format!("▶ Étape 1 : Survolez la BOUTIQUE pour inspecter, cliquez pour acheter ({current}/{cap})"),
            Language::Ja => format!("▶ ステップ1：ショップにカーソルで詳細確認、クリックで購入（自動配置 {current}/{cap}）"),
            Language::Ru => format!("▶ Шаг 1: Наведите на карту для статов, нажмите для покупки ({current}/{cap}, 3 копии = 2★)"),
        }
    }

    pub fn coach_step_craft(self) -> String {
        match self {
            Language::Zh => "▶ 第 2 步：点击右侧【装备背包】任意两颗灵珠自动合成神器，再点棋子穿戴！".into(),
            Language::En => "▶ Step 2: Click 2 Orbs in ITEM BAG (right) to craft a high-tier item, then equip!".into(),
            Language::Fr => "▶ Étape 2 : Cliquez 2 Orbes dans le SAC (droite) pour forger un objet !".into(),
            Language::Ja => "▶ ステップ2：右の装備バッグで霊珠を2個クリックして合成＆装備！".into(),
            Language::Ru => "▶ Шаг 2: Нажмите 2 сферы в СУМКЕ (справа) для крафта артефакта!".into(),
        }
    }

    pub fn coach_step_equip(self) -> String {
        match self {
            Language::Zh => "▶ 提示：点击右侧【装备】，再点亮起的己方棋子穿戴；或直接按 [Space] 开始战斗！".into(),
            Language::En => "▶ Tip: Click an item in ITEM BAG, then a highlighted unit — or press [Space] to fight!".into(),
            Language::Fr => "▶ Astuce : Cliquez un objet puis une unité — ou [Espace] pour combattre !".into(),
            Language::Ja => "▶ ヒント：装備をクリックして味方に装着、または [Space] で戦闘開始！".into(),
            Language::Ru => "▶ Совет: Нажмите вещь в сумке, затем юнит — или [Space] в бой!".into(),
        }
    }

    pub fn coach_step_ready(self) -> String {
        match self {
            Language::Zh => "▶ 已就绪！左键点下方己方棋子+亮绿格调站位，按 [C] 看全棋子池，按 [Space] 向上进攻！".into(),
            Language::En => "▶ Ready! Click your bottom units to arrange Wuxing Links, [C] Hero Pool, [Space] to Attack Up!".into(),
            Language::Fr => "▶ Prêt ! Placez vos unités en bas, [C] Pool de Héros, [Espace] pour attaquer !".into(),
            Language::Ja => "▶ 準備完了！下の味方を配置し、[C] 全図鑑、[Space] で上へ進撃！".into(),
            Language::Ru => "▶ Готово! Расставьте юнитов внизу, [C] Пул героев, [Space] — в атаку вверх!".into(),
        }
    }

    pub fn coach_unit_selected(self) -> String {
        match self {
            Language::Zh => "✦ 已选中棋子：点击棋盘上【高亮绿格】移动/上阵，点击已有棋子互换，[Esc] 取消".into(),
            Language::En => "✦ Unit selected: Click any GLOWING GREEN hex to move/deploy, or another unit to swap [Esc]".into(),
            Language::Fr => "✦ Unité sélectionnée : Cliquez un hexagone VERT lumineux pour déplacer [Échap]".into(),
            Language::Ja => "✦ 選択中：光る緑マスをクリックで移動・配置、他ユニットで入替 [Esc]".into(),
            Language::Ru => "✦ Юнит выбран: нажмите ЗЕЛЁНЫЙ гекс для хода или другого юнита для обмена [Esc]".into(),
        }
    }

    pub fn coach_item_selected(self) -> String {
        match self {
            Language::Zh => "✦ 已选中装备：再点一颗基础灵珠合成神器，或点棋盘上【高亮金格】己方棋子穿戴！".into(),
            Language::En => "✦ Item selected: Click another Orb to CRAFT, or click a GLOWING GOLD unit to EQUIP!".into(),
            Language::Fr => "✦ Objet sélectionné : Cliquez un autre Orbe (FORGER) ou une unité DORÉE (ÉQUIPER) !".into(),
            Language::Ja => "✦ 装備選択中：別の霊珠で合成、または光る金マスの味方に装備！".into(),
            Language::Ru => "✦ Вещь выбрана: нажмите 2-ю сферу (КРАФТ) или ЗОЛОТОЙ гекс юнита (НАДЕТЬ)!".into(),
        }
    }

    pub fn coach_combat(self) -> String {
        match self {
            Language::Zh => "◆ 自动战斗中！右键拖拽旋转 3D 视角 · 滚轮缩放 · 按 [Space] 切换 1x/2x 倍速".into(),
            Language::En => "◆ Combat live! Right-drag to orbit 3D camera · Scroll zoom · [Space] 1x/2x speed".into(),
            Language::Fr => "◆ Combat en cours ! Clic droit : caméra 3D · Molette : zoom · [Espace] 1x/2x".into(),
            Language::Ja => "◆ 戦闘中！右ドラッグで3D視点回転・ホイール拡大・[Space] で1x/2x切替".into(),
            Language::Ru => "◆ Идёт бой! ПКМ: вращать 3D камеру · Колесо: зум · [Space] 1x/2x".into(),
        }
    }

    pub fn coach_victory(self) -> String {
        match self {
            Language::Zh => "★ 恭喜通关全部 8 关五行试炼！点击右上角【重开】再来一局".into(),
            Language::En => "★ VICTORY! You conquered all 8 Five-Element Trials! Click [Restart] to play again.".into(),
            Language::Fr => "★ VICTOIRE ! Les 8 épreuves sont terminées ! Cliquez [Rejouer].".into(),
            Language::Ja => "★ 勝利！全8ステージ制覇！右上の【やり直す】で再挑戦".into(),
            Language::Ru => "★ ПОБЕДА! Все 8 испытаний пройдены! Нажмите [Сброс] для новой игры.".into(),
        }
    }

    pub fn coach_defeat(self) -> String {
        match self {
            Language::Zh => "✕ 生命归零！点击右上角【重开】重新挑战".into(),
            Language::En => "✕ DEFEAT! Click [Restart] in the top bar to try again.".into(),
            Language::Fr => "✕ DÉFAITE ! Cliquez [Rejouer] en haut pour recommencer.".into(),
            Language::Ja => "✕ 敗北！右上の【やり直す】から再挑戦できます。".into(),
            Language::Ru => "✕ ПОРАЖЕНИЕ! Нажмите [Сброс] вверху, чтобы начать заново.".into(),
        }
    }

    pub fn help_title(self) -> &'static str {
        match self {
            Language::Zh => "五行自走棋 · 30 秒上手指南",
            Language::En => "Wuxing Auto-Chess · 30-Second Quick Guide",
            Language::Fr => "Wuxing Auto-Chess · Guide Rapide (30s)",
            Language::Ja => "五行オートチェス · 30秒クイックガイド",
            Language::Ru => "У-Син Автошахматы · Краткий гайд (30с)",
        }
    }

    pub fn help_body(self) -> &'static str {
        match self {
            Language::Zh => {
                "1. 买卡与升星\n\
                 • 点击底部【商店】买卡：有空位自动上阵，集齐 3 张同名棋子自动合成 2★ / 3★！\n\
                 • 按 [R] 刷新商店（2金），按 [F] 买经验升级提高人口上限（4金）。\n\n\
                 2. 3D 棋盘布阵与五行相生\n\
                 • 左键点击己方棋子，再点击【高亮绿格】移动/换位；点击上方敌方棋子可查看敌情。\n\
                 • 按 金→水→木→火→土→金 相邻摆放会亮起光束（每次攻击/施法为下家 +3 蓝、+5% 伤）；\n\
                   5 元素连成链激活【五行大阵】：全员混沌攻击 + 15% 全属性！\n\n\
                 3. 五行灵珠合成神器\n\
                 • 点击右侧【装备背包】两颗基础灵珠自动合成 15 件高阶装备（如金+土=腐蚀之球减甲）。\n\
                 • 选中装备后点击【高亮金格】己方棋子即可穿戴（每棋子最多 3 件）。\n\n\
                 4. 自动战斗与快捷键\n\
                 • 按 [Space] 开始战斗 / 切换 2x 倍速；右键拖拽旋转 3D 视角，滚轮缩放，WASD 平移。\n\
                 • 按 [H] 随时开关本指南，顶部可一键切换 5 种语言与 3 套主题。"
            }
            Language::En => {
                "1. Buy & Star-Up\n\
                 • Click SHOP cards below: units auto-deploy if you have slots! 3 identical copies auto-merge to 2★/3★.\n\
                 • Press [R] to Refresh Shop (2g), [F] to Buy XP & raise board cap (4g).\n\n\
                 2. 3D Hex Board & Wuxing Formation\n\
                 • Click a friendly unit, then click any GLOWING GREEN hex to move/swap. Click enemies to inspect.\n\
                 • Place adjacent Metal→Water→Wood→Fire→Earth to light up Generation Beams (+3 MP/hit, +5% dmg).\n\
                   Chain all 5 elements to trigger WUXING CYCLE (Chaos attacks + 15% all stats)!\n\n\
                 3. Five-Element Orb Crafting\n\
                 • Click 2 base Orbs in ITEM BAG (right) to craft 15 high-tier items (e.g. Metal+Earth = Corrosion Orb).\n\
                 • Select an item and click a GLOWING GOLD friendly unit to equip (max 3 items per unit).\n\n\
                 4. Combat & Controls\n\
                 • [Space] Start Combat / Toggle 1x-2x speed · Right-drag orbit 3D camera · Scroll zoom · WASD pan.\n\
                 • [H] Toggle this guide · Top bar switches 5 languages & 3 visual themes live."
            }
            Language::Fr => {
                "1. Achat et Amélioration\n\
                 • Cliquez les cartes en BOUTIQUE : déploiement auto si place libre ! 3 copies = 2★ / 3★.\n\
                 • [R] Relancer (2o), [F] Acheter XP pour augmenter la taille d'équipe (4o).\n\n\
                 2. Plateau 3D & Liens Wuxing\n\
                 • Cliquez une unité puis un hexagone VERT lumineux pour déplacer. Cliquez un ennemi pour l'inspecter.\n\
                 • Alignez Métal→Eau→Bois→Feu→Terre côte à côte pour activer les faisceaux (+3 PM, +5% dégâts).\n\
                   Reliez les 5 éléments pour le CYCLE WUXING (Chaos +15% stats) !\n\n\
                 3. Forge d'Orbes\n\
                 • Cliquez 2 Orbes dans le SAC (droite) pour forger 15 objets avancés, puis cliquez une unité DORÉE.\n\n\
                 4. Combat & Raccourcis\n\
                 • [Espace] Combattre / 1x-2x · Clic droit : caméra 3D · Molette : zoom · [H] Aide."
            }
            Language::Ja => {
                "1. 購入と星アップ\n\
                 • 下のショップで購入すると空き枠に自動配置！同じユニット3体で自動2★/3★に進化します。\n\
                 • [R] ショップ更新(2G)、[F] 経験値購入で配置上限アップ(4G)。\n\n\
                 2. 3D盤面配置と五行相生\n\
                 • 味方をクリックし、光る緑マスをクリックで移動・入替。敵クリックで詳細確認。\n\
                 • 金→水→木→火→土→金 を隣接させると光束が発動（+3 MP、+5%ダメージ）。\n\
                   5属性を繋ぐと【五行大陣】発動（混沌攻撃 + 全能力15%UP）！\n\n\
                 3. 霊珠合成と装備\n\
                 • 右の装備バッグで霊珠を2個クリックすると15種の神器に合成。光る金マスの味方に装備！\n\n\
                 4. 戦闘と操作\n\
                 • [Space] 戦闘開始 / 1x-2x切替 · 右ドラッグ回転 · ホイール拡大 · WASD移動 · [H] ガイド開閉。"
            }
            Language::Ru => {
                "1. Покупка и звёзды\n\
                 • Нажмите на карту в ЛАВКЕ: юнит сам выйдет на поле! 3 одинаковых юнита = 2★ / 3★.\n\
                 • [R] Обновить лавку (2з), [F] Купить опыт и расширить лимит поля (4з).\n\n\
                 2. 3D поле и строй У-Син\n\
                 • Выберите юнит и нажмите ЗЕЛЁНЫЙ гекс для хода. Нажмите на врага, чтобы осмотреть его.\n\
                 • Ставьте рядом Металл→Вода→Дерево→Огонь→Земля для лучей энергии (+3 МП, +5% урона).\n\
                   Цепь из 5 стихий активирует ЦИКЛ У-СИН (атаки Хаоса +15% статов)!\n\n\
                 3. Крафт сфер\n\
                 • Нажмите 2 сферы в СУМКЕ (справа) для крафта 15 артефактов, затем на ЗОЛОТОЙ гекс юнита.\n\n\
                 4. Бой и управление\n\
                 • [Space] В бой / 1x-2x · ПКМ вращать камеру · Колесо зум · WASD · [H] Гайд."
            }
        }
    }

    pub fn btn_speed(self, mult: i32) -> String {
        match self {
            Language::Zh => format!("倍速 {mult}x"),
            Language::En => format!("Speed {mult}x"),
            Language::Fr => format!("Vit. {mult}x"),
            Language::Ja => format!("速度 {mult}x"),
            Language::Ru => format!("Скор. {mult}x"),
        }
    }

    pub fn btn_auto_deploy(self) -> &'static str {
        match self {
            Language::Zh => "自动布阵",
            Language::En => "Auto-Deploy",
            Language::Fr => "Auto-Placer",
            Language::Ja => "自動配置",
            Language::Ru => "Авто-строй",
        }
    }

    pub fn btn_restart(self) -> &'static str {
        match self {
            Language::Zh => "重开",
            Language::En => "Restart",
            Language::Fr => "Rejouer",
            Language::Ja => "やり直す",
            Language::Ru => "Сброс",
        }
    }

    pub fn btn_refresh(self) -> &'static str {
        match self {
            Language::Zh => "刷新 (2金)",
            Language::En => "Refresh (2g)",
            Language::Fr => "Relancer (2o)",
            Language::Ja => "更新 (2G)",
            Language::Ru => "Обнов. (2з)",
        }
    }

    pub fn btn_buy_xp(self) -> &'static str {
        match self {
            Language::Zh => "升级 (4金)",
            Language::En => "Buy XP (4g)",
            Language::Fr => "XP +4 (4o)",
            Language::Ja => "経験値 (4G)",
            Language::Ru => "Опыт (4з)",
        }
    }

    pub fn btn_sell(self) -> &'static str {
        match self {
            Language::Zh => "卖出选中棋子",
            Language::En => "Sell Selected Unit",
            Language::Fr => "Vendre l'unité",
            Language::Ja => "選択ユニット売却",
            Language::Ru => "Продать юнит",
        }
    }

    pub fn header_synergies(self) -> &'static str {
        match self {
            Language::Zh => "羁绊与五行阵法",
            Language::En => "SYNERGIES & FORMATION",
            Language::Fr => "SYNERGIES & FORMATION",
            Language::Ja => "シナジーと五行陣",
            Language::Ru => "СИНЕРГИИ И СТРОЙ",
        }
    }

    pub fn header_item_bag(self) -> &'static str {
        match self {
            Language::Zh => "装备背包（点 2 灵珠合成）",
            Language::En => "ITEM BAG (Click 2 Orbs)",
            Language::Fr => "SAC (2 Orbes = Forge)",
            Language::Ja => "装備（霊珠2個で合成）",
            Language::Ru => "СУМКА (2 сферы = крафт)",
        }
    }

    pub fn header_inspector(self) -> &'static str {
        match self {
            Language::Zh => "棋子属性（War3 三围）",
            Language::En => "UNIT INSPECTOR (War3)",
            Language::Fr => "INSPECTEUR (Stats War3)",
            Language::Ja => "ユニット詳細 (War3)",
            Language::Ru => "ИНСПЕКТОР (War3)",
        }
    }

    pub fn header_combat_log(self) -> &'static str {
        match self {
            Language::Zh => "战斗日志",
            Language::En => "COMBAT LOG",
            Language::Fr => "JOURNAL DE COMBAT",
            Language::Ja => "戦闘ログ",
            Language::Ru => "ЖУРНАЛ БОЯ",
        }
    }

    pub fn label_bench(self) -> &'static str {
        match self {
            Language::Zh => "备战席:",
            Language::En => "BENCH:",
            Language::Fr => "BANC:",
            Language::Ja => "ベンチ:",
            Language::Ru => "СКАМЬЯ:",
        }
    }

    pub fn label_shop(self) -> &'static str {
        match self {
            Language::Zh => "商店:",
            Language::En => "SHOP:",
            Language::Fr => "BOUTIQUE:",
            Language::Ja => "ショップ:",
            Language::Ru => "ЛАВКА:",
        }
    }

    pub fn label_sold(self) -> &'static str {
        match self {
            Language::Zh => "[已购]",
            Language::En => "[SOLD]",
            Language::Fr => "[VENDU]",
            Language::Ja => "[売切]",
            Language::Ru => "[КУПЛЕНО]",
        }
    }

    pub fn label_pure_elements(self) -> &'static str {
        match self {
            Language::Zh => "纯色羁绊 (2/4/6):",
            Language::En => "Pure Elements (2/4/6):",
            Language::Fr => "Éléments purs (2/4/6):",
            Language::Ja => "単色シナジー (2/4/6):",
            Language::Ru => "Стихии (2/4/6):",
        }
    }

    pub fn label_derived_synergies(self) -> &'static str {
        match self {
            Language::Zh => "二元衍生 (Element TD):",
            Language::En => "Derived (Element TD):",
            Language::Fr => "Dérivées (Element TD):",
            Language::Ja => "派生シナジー:",
            Language::Ru => "Комбо (Element TD):",
        }
    }

    pub fn label_combine_hint(self) -> &'static str {
        match self {
            Language::Zh => "  (上阵双元素激活)",
            Language::En => "  (Combine 2 elements)",
            Language::Fr => "  (Combiner 2 éléments)",
            Language::Ja => "  (2属性配置で発動)",
            Language::Ru => "  (2 стихии в строю)",
        }
    }

    pub fn label_wuxing_links(self, count: usize) -> String {
        match self {
            Language::Zh => format!("相生连线: {count} (+3 蓝/次)"),
            Language::En => format!("Wuxing Links: {count} (+3 MP/hit)"),
            Language::Fr => format!("Liens Wuxing: {count} (+3 PM)"),
            Language::Ja => format!("相生リンク: {count} (+3 MP)"),
            Language::Ru => format!("Связи У-Син: {count} (+3 МП)"),
        }
    }

    pub fn label_wuxing_cycle_active(self) -> &'static str {
        match self {
            Language::Zh => "★ 五行大阵已激活 ★\n(混沌攻击 +15% 全属性)",
            Language::En => "★ WUXING CYCLE ACTIVE ★\n(Chaos Atk +15% Stats)",
            Language::Fr => "★ CYCLE WUXING ACTIF ★\n(Chaos +15% Stats)",
            Language::Ja => "★ 五行大陣発動中 ★\n(混沌攻撃 +15% 全能力)",
            Language::Ru => "★ ЦИКЛ У-СИН АКТИВЕН ★\n(Хаос +15% статы)",
        }
    }

    pub fn label_wuxing_chain_hint(self) -> &'static str {
        match self {
            Language::Zh => "相生链: 金→水→木→火→土",
            Language::En => "Chain: M→Wa→Wo→F→E",
            Language::Fr => "Chaîne: M→Eau→B→F→T",
            Language::Ja => "相生: 金→水→木→火→土",
            Language::Ru => "Цепь: М→В→Д→О→З",
        }
    }

    pub fn inspector_empty_hint(self) -> &'static str {
        match self {
            Language::Zh => "点击棋盘或备战席棋子查看 War3 三围属性与穿戴装备。",
            Language::En => "Click any unit on board or bench to inspect War3 stats.",
            Language::Fr => "Cliquez une unité pour voir ses stats War3 et objets.",
            Language::Ja => "盤面またはベンチのユニットをクリックして詳細表示。",
            Language::Ru => "Нажмите на юнит для просмотра статов War3 и вещей.",
        }
    }

    pub fn label_none(self) -> &'static str {
        match self {
            Language::Zh => "无",
            Language::En => "None",
            Language::Fr => "Aucun",
            Language::Ja => "なし",
            Language::Ru => "Нет",
        }
    }

    pub fn label_items_prefix(self) -> &'static str {
        match self {
            Language::Zh => "装备",
            Language::En => "Items",
            Language::Fr => "Objets",
            Language::Ja => "装備",
            Language::Ru => "Вещи",
        }
    }
}

/// Shared UI font handle supporting Latin, CJK (ZH/JA), French accents, and Cyrillic (RU).
#[derive(Resource, Clone)]
pub struct UiFont {
    pub handle: Handle<Font>,
}

/// Load a multi-script TrueType font from `assets/fonts/ui.ttf` or OS system fonts,
/// falling back cleanly to Bevy's default font if unavailable.
pub fn load_ui_font(fonts: &mut Assets<Font>) -> UiFont {
    let candidates = [
        "assets/fonts/ui.ttf",
        "/System/Library/Fonts/Supplemental/Arial Unicode.ttf",
        "/Library/Fonts/Arial Unicode.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "C:\\Windows\\Fonts\\arialuni.ttf",
    ];

    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            if let Ok(font) = Font::try_from_bytes(bytes) {
                return UiFont {
                    handle: fonts.add(font),
                };
            }
        }
    }

    UiFont {
        handle: Handle::default(),
    }
}
