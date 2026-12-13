use bevy::prelude::*;
use game_core::economy::UnitLocation;
use game_core::elements::Element;
use game_core::fixed_math::war3_armor_multiplier;
use game_core::items::ItemId;
use game_core::stats::{compute_derived_stats, PrimaryAttr};
use game_core::synergy::DerivedSynergy;

use crate::i18n::{Language, UiFont};
use crate::portraits::PortraitAssets;
use crate::state::{GamePhase, GameSession, InspectedTarget};
use crate::theme::{element_color, item_badge_color};
use crate::ui::codex::{
    build_codex_detail_body, build_codex_detail_header, build_codex_odds_text,
    build_codex_skill_card, build_codex_star_card,
};
use crate::ui::{
    BagContainer, BenchCardNode, CodexDetailPortrait, EndlessBtnNode, HelpModalRoot,
    InspectorPortrait, ShopCardBorder, ShopPortrait, UiAction, UiTextSlot,
};

pub fn sync_help_modal(
    session: Res<GameSession>,
    mut help_modal_q: Query<&mut Visibility, With<HelpModalRoot>>,
) {
    if let Ok(mut vis) = help_modal_q.get_single_mut() {
        *vis = if session.show_help {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}

pub fn refresh_hud_texts(
    mut commands: Commands,
    session: Res<GameSession>,
    ui_font: Res<UiFont>,
    mut text_q: Query<(&UiTextSlot, &mut Text)>,
    mut shop_borders: Query<(&ShopCardBorder, &mut BorderColor), Without<BenchCardNode>>,
    mut bench_borders: Query<(&BenchCardNode, &mut BorderColor), Without<ShopCardBorder>>,
    bag_q: Query<(Entity, Option<&Children>), With<BagContainer>>,
    mut last_bag_sig: Local<(usize, Option<usize>, Option<Language>)>,
) {
    let lang = session.language;
    let pal = session.theme.palette();

    let banner_content = if session.status_banner.is_empty() {
        session.coach_hint()
    } else {
        session.status_banner.clone()
    };

    for (slot, mut text) in &mut text_q {
        let content: String = match *slot {
            UiTextSlot::TopInfo => {
                let round_tag = if session.endless_mode {
                    format!("R{} (∞)", session.player.round)
                } else {
                    format!("R{}/{}", session.player.round, session.config.waves.len())
                };
                format!(
                    "{} | {round_tag} [{}] | HP:{} | {}g | Lv.{} ({}/{}) | {}/{}",
                    lang.game_title(),
                    lang.phase_label(session.phase),
                    session.player.hp,
                    session.player.gold,
                    session.player.level,
                    session.player.xp,
                    session.player.xp_to_next_level(),
                    session.player.board.len(),
                    session.player.max_board_units(),
                )
            }
            UiTextSlot::Banner => banner_content.clone(),
            UiTextSlot::BtnStartCombat => lang.btn_start_combat().to_string(),
            UiTextSlot::BtnEndless => lang.btn_endless().to_string(),
            UiTextSlot::BtnSpeed => lang.btn_speed(session.speed_multiplier as i32),
            UiTextSlot::BtnAudio => if session.audio_muted {
                lang.btn_audio_muted()
            } else {
                lang.btn_audio_on()
            }
            .to_string(),
            UiTextSlot::BtnAutoDeploy => lang.btn_auto_deploy().to_string(),
            UiTextSlot::BtnRestart => lang.btn_restart().to_string(),
            UiTextSlot::BtnHelp => lang.btn_help().to_string(),
            UiTextSlot::BtnCodex => lang.btn_codex().to_string(),
            UiTextSlot::BtnInspectDetail => lang.btn_inspect_detail().to_string(),
            UiTextSlot::BtnCloseHelp => lang.btn_close_help().to_string(),
            UiTextSlot::HelpTitle => lang.help_title().to_string(),
            UiTextSlot::HelpBody => lang.help_body().to_string(),
            UiTextSlot::BtnCloseCodex => lang.btn_close_codex().to_string(),
            UiTextSlot::CodexTitle => lang.codex_title().to_string(),
            UiTextSlot::CodexOdds => build_codex_odds_text(&session),
            UiTextSlot::CodexElemFilter(idx) => match idx {
                0 => lang.codex_all_filter().to_string(),
                1 => lang.element_name(Element::Metal).to_string(),
                2 => lang.element_name(Element::Wood).to_string(),
                3 => lang.element_name(Element::Water).to_string(),
                4 => lang.element_name(Element::Fire).to_string(),
                5 => lang.element_name(Element::Earth).to_string(),
                _ => lang.element_name(Element::Chaos).to_string(),
            },
            UiTextSlot::CodexCostFilter(idx) => {
                if idx == 0 {
                    lang.codex_all_filter().to_string()
                } else {
                    format!("{idx}g")
                }
            }
            UiTextSlot::CodexDetailHeader => build_codex_detail_header(&session),
            UiTextSlot::CodexStarCard(idx) => build_codex_star_card(&session, (idx + 1) as u8),
            UiTextSlot::CodexSkillCard => build_codex_skill_card(&session),
            UiTextSlot::CodexDetailBody => build_codex_detail_body(&session),
            UiTextSlot::BlessingTitle => lang.blessing_modal_title().to_string(),
            UiTextSlot::BlessingSubtitle => lang.blessing_modal_subtitle().to_string(),
            UiTextSlot::BlessingChoiceTitle(idx) => session
                .pending_blessings
                .get(idx)
                .map(|&b| format!("★ {}", lang.blessing_name(b)))
                .unwrap_or_default(),
            UiTextSlot::BlessingChoiceDesc(idx) => session
                .pending_blessings
                .get(idx)
                .map(|&b| lang.blessing_desc(b).to_string())
                .unwrap_or_default(),
            UiTextSlot::BtnLanguage => lang.short_label().to_string(),
            UiTextSlot::BtnTheme => lang.theme_name(session.theme).to_string(),
            UiTextSlot::BtnRefresh => lang.btn_refresh().to_string(),
            UiTextSlot::BtnBuyXp => lang.btn_buy_xp().to_string(),
            UiTextSlot::BtnSell => lang.btn_sell().to_string(),
            UiTextSlot::HeaderSynergies => lang.header_synergies().to_string(),
            UiTextSlot::SynergyBody => build_synergy_text(&session),
            UiTextSlot::HeaderItemBag => lang.header_item_bag().to_string(),
            UiTextSlot::HeaderInspector => lang.header_inspector().to_string(),
            UiTextSlot::InspectorBody => build_inspector_text(&session),
            UiTextSlot::HeaderCombatLog => lang.header_combat_log().to_string(),
            UiTextSlot::CombatLogBody => session.combat_log.join("\n"),
            UiTextSlot::LabelBench => lang.label_bench().to_string(),
            UiTextSlot::LabelShop => lang.label_shop().to_string(),
            UiTextSlot::ShopOffer(idx) => build_shop_offer_text(&session, idx),
            UiTextSlot::BenchSlot(idx) => build_bench_slot_text(&session, idx),
        };
        if **text != content {
            **text = content;
        }
    }

    // Highlight shop card borders by element (or gold when 2 copies owned -> instant 2★!)
    for (card, mut border) in &mut shop_borders {
        border.0 = session
            .player
            .shop
            .get(card.0)
            .filter(|o| !o.purchased)
            .and_then(|o| {
                if session.owned_1star_copies(&o.unit_def_id) >= 2 {
                    Some(Color::srgb(1.0, 0.85, 0.22))
                } else {
                    session
                        .config
                        .unit(&o.unit_def_id)
                        .map(|d| element_color(d.element))
                }
            })
            .unwrap_or(pal.panel_border);
    }

    // Highlight selected bench slot border
    for (bench, mut border) in &mut bench_borders {
        border.0 = if session.selected_unit == Some(UnitLocation::Bench(bench.0)) {
            pal.accent_gold
        } else {
            pal.panel_border
        };
    }

    // Rebuild Bag Item buttons only when bag count, selection, or language changes
    let sig = (
        session.player.item_bag.len(),
        session.selected_bag_item,
        Some(lang),
    );
    if *last_bag_sig != sig {
        *last_bag_sig = sig;
        if let Ok((bag_ent, children)) = bag_q.get_single() {
            if let Some(ch) = children {
                for &c in ch.iter() {
                    commands.entity(c).despawn_recursive();
                }
            }
            commands.entity(bag_ent).with_children(|parent| {
                for (i, item_id) in session.player.item_bag.iter().enumerate() {
                    let name = session.item_display_name(*item_id);
                    let is_sel = session.selected_bag_item == Some(i);
                    let badge_col = item_badge_color(*item_id);
                    let bg = if is_sel {
                        Color::srgb(0.95, 0.78, 0.22)
                    } else {
                        Color::from(LinearRgba::from(badge_col) * 0.42)
                    };
                    parent
                        .spawn((
                            Button,
                            Node {
                                padding: UiRect::axes(Val::Px(7.0), Val::Px(4.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BorderRadius::all(Val::Px(5.0)),
                            BackgroundColor(bg),
                            BorderColor(badge_col),
                            UiAction::ClickBagItem(i),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Text::new(name),
                                TextFont {
                                    font: ui_font.handle.clone(),
                                    font_size: 11.0,
                                    ..default()
                                },
                                TextColor(Color::WHITE),
                            ));
                        });
                }
            });
        }
    }
}

fn build_synergy_text(session: &GameSession) -> String {
    let lang = session.language;
    let syn = session.player.compute_board_synergies(&session.config);
    let form = session.player.compute_board_formation(&session.config);

    let mut s = String::new();
    s.push_str(lang.label_pure_elements());
    s.push('\n');
    for elem in [
        Element::Metal,
        Element::Wood,
        Element::Water,
        Element::Fire,
        Element::Earth,
        Element::Chaos,
    ] {
        let c = *syn.element_counts.get(&elem).unwrap_or(&0);
        if c > 0 {
            let tier = syn.pure_tier(elem);
            s.push_str(&format!("  {} : {} (T{})\n", lang.element_name(elem), c, tier));
        }
    }

    s.push('\n');
    s.push_str(lang.label_derived_synergies());
    s.push('\n');
    let mut any_derived = false;
    for d in DerivedSynergy::ALL {
        let tier = syn.derived_tier(d);
        if tier > 0 {
            any_derived = true;
            s.push_str(&format!("  ★ {} T{tier}\n", lang.derived_synergy_name(d)));
        }
    }
    if !any_derived {
        s.push_str(lang.label_combine_hint());
        s.push('\n');
    }

    s.push('\n');
    s.push_str(&lang.label_wuxing_links(form.links.len()));
    s.push('\n');
    if form.is_wuxing_cycle_active() {
        s.push_str(lang.label_wuxing_cycle_active());
    } else {
        s.push_str(lang.label_wuxing_chain_hint());
    }
    if !session.player.blessings.is_empty() {
        s.push_str("\n\n");
        s.push_str(lang.label_active_blessings());
        for &b in &session.player.blessings {
            s.push_str(&format!("\n  ✦ {}", lang.blessing_name(b)));
        }
    }
    s
}

fn build_inspector_text(session: &GameSession) -> String {
    let lang = session.language;

    // Priority 1: Live Shop Card hover preview so players see full abilities BEFORE buying!
    if let Some(ref shop_uid) = session.hovered_shop_unit {
        if let Some(def) = session.config.unit(shop_uid) {
            return format_unit_inspector_block(session, "[SHOP]", def, 1, &[]);
        }
    }

    let target = session
        .selected_unit
        .map(InspectedTarget::Owned)
        .or_else(|| session.inspected.clone());

    let (prefix, def_id, star, items): (&str, &str, u8, &[ItemId]) = match &target {
        Some(InspectedTarget::Owned(UnitLocation::Bench(bi))) => {
            let Some(u) = session.player.bench.get(*bi).and_then(|o| o.as_ref()) else {
                return lang.inspector_empty_hint().to_string();
            };
            ("", u.unit_def_id.as_str(), u.star, &u.items)
        }
        Some(InspectedTarget::Owned(UnitLocation::Board(h))) => {
            let Some((_, u)) = session.player.board.iter().find(|(bh, _)| bh == h) else {
                return lang.inspector_empty_hint().to_string();
            };
            ("", u.unit_def_id.as_str(), u.star, &u.items)
        }
        Some(InspectedTarget::EnemyPreview(p)) => (
            lang.label_enemy_preview(),
            p.unit_def_id.as_str(),
            p.star,
            &p.items,
        ),
        None => return lang.inspector_empty_hint().to_string(),
    };

    let Some(def) = session.config.unit(def_id) else {
        return lang.inspector_empty_hint().to_string();
    };
    format_unit_inspector_block(session, prefix, def, star, items)
}

fn format_unit_inspector_block(
    session: &GameSession,
    prefix: &str,
    def: &game_core::config::UnitDef,
    star: u8,
    items: &[ItemId],
) -> String {
    let lang = session.language;
    let attrs = def.attributes().scaled_for_star(star);
    let d = compute_derived_stats(
        attrs,
        def.primary_attr,
        def.base_hp,
        def.base_atk,
        def.base_armor,
        star,
    );
    let armor_mult = war3_armor_multiplier(d.armor).to_num::<f32>();
    let items_str = if items.is_empty() {
        lang.label_none().to_string()
    } else {
        items
            .iter()
            .map(|id| session.item_display_name(*id))
            .collect::<Vec<_>>()
            .join(", ")
    };

    let header_prefix = if prefix.is_empty() {
        String::new()
    } else {
        format!("{prefix} ")
    };

    let mut passive_lines = format!("\n★ {}", lang.describe_hero_trait(def.hero_trait));
    if let Some(ref aura) = def.innate_aura {
        passive_lines.push_str(&format!("\n• {}", lang.describe_aura(aura)));
    }
    if let Some(orb) = def.innate_orb {
        passive_lines.push_str(&format!("\n• {}", lang.describe_orb(orb)));
    }
    let title_tag = if lang.is_cjk_names() {
        format!(" · {}", def.title)
    } else {
        String::new()
    };

    format!(
        "{header_prefix}{}{title_tag} ({star}★) [{} · {}]\n{}:{} {}:{} {}:{} ({})\nHP:{}  ATK:{:.0}  RNG:{}  MP:{}\nARM:{:.1} (x{:.2})\n「{}」{}{passive_lines}\n{}: {}",
        session.unit_display_name(&def.id),
        lang.element_name(def.element),
        lang.role_tag(def.attack_range),
        lang.primary_attr_name(PrimaryAttr::Str),
        attrs.str_val,
        lang.primary_attr_name(PrimaryAttr::Agi),
        attrs.agi_val,
        lang.primary_attr_name(PrimaryAttr::Int),
        attrs.int_val,
        lang.primary_attr_name(def.primary_attr),
        d.max_hp,
        d.base_atk.to_num::<f32>(),
        def.attack_range,
        def.max_mana,
        d.armor.to_num::<f32>(),
        armor_mult,
        def.spell.name,
        lang.describe_spell(&def.spell.kind),
        lang.label_items_prefix(),
        items_str
    )
}

fn build_shop_offer_text(session: &GameSession, idx: usize) -> String {
    let lang = session.language;
    let Some(offer) = session.player.shop.get(idx) else {
        return String::new();
    };
    if offer.purchased {
        return lang.label_sold().to_string();
    }
    let Some(def) = session.config.unit(&offer.unit_def_id) else {
        return String::new();
    };
    let owned = session.owned_1star_copies(&offer.unit_def_id);
    let badge = lang.copy_badge(owned);
    let spell_hint = if lang.is_cjk_names() {
        format!(" | {}", def.spell.name)
    } else {
        String::new()
    };
    if badge.is_empty() {
        format!(
            "{} ({}g)\n[{}] {}·{}{spell_hint}",
            session.unit_display_name(&offer.unit_def_id),
            offer.cost,
            lang.element_name(def.element),
            lang.role_tag(def.attack_range),
            lang.primary_attr_name(def.primary_attr),
        )
    } else {
        format!(
            "{} ({}g) {badge}\n[{}] {}·{}{spell_hint}",
            session.unit_display_name(&offer.unit_def_id),
            offer.cost,
            lang.element_name(def.element),
            lang.role_tag(def.attack_range),
            lang.primary_attr_name(def.primary_attr),
        )
    }
}

fn build_bench_slot_text(session: &GameSession, idx: usize) -> String {
    let selected = session.selected_unit == Some(UnitLocation::Bench(idx));
    if let Some(u) = session.player.bench.get(idx).and_then(|o| o.as_ref()) {
        let name = session.unit_display_name(&u.unit_def_id);
        let prefix = if selected { "▶ " } else { "" };
        format!("{prefix}{name} {}★", u.star)
    } else {
        "-".to_string()
    }
}

fn active_inspected_unit_id(session: &GameSession) -> Option<&str> {
    if let Some(ref shop_uid) = session.hovered_shop_unit {
        return Some(shop_uid.as_str());
    }
    if let Some(loc) = session.selected_unit {
        return match loc {
            UnitLocation::Bench(bi) => session
                .player
                .bench
                .get(bi)
                .and_then(|o| o.as_ref())
                .map(|u| u.unit_def_id.as_str()),
            UnitLocation::Board(h) => session
                .player
                .board
                .iter()
                .find(|(bh, _)| *bh == h)
                .map(|(_, u)| u.unit_def_id.as_str()),
        };
    }
    match session.inspected.as_ref() {
        Some(InspectedTarget::Owned(UnitLocation::Bench(bi))) => session
            .player
            .bench
            .get(*bi)
            .and_then(|o| o.as_ref())
            .map(|u| u.unit_def_id.as_str()),
        Some(InspectedTarget::Owned(UnitLocation::Board(h))) => session
            .player
            .board
            .iter()
            .find(|(bh, _)| bh == h)
            .map(|(_, u)| u.unit_def_id.as_str()),
        Some(InspectedTarget::EnemyPreview(p)) => Some(p.unit_def_id.as_str()),
        None => None,
    }
}

type ShopPortraitQuery<'w, 's> = Query<
    'w,
    's,
    (&'static ShopPortrait, &'static mut ImageNode, &'static mut Node),
    (
        Without<InspectorPortrait>,
        Without<CodexDetailPortrait>,
        Without<EndlessBtnNode>,
    ),
>;

type InspectorPortraitQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut ImageNode, &'static mut Node),
    (
        With<InspectorPortrait>,
        Without<ShopPortrait>,
        Without<CodexDetailPortrait>,
        Without<EndlessBtnNode>,
    ),
>;

type CodexPortraitQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut ImageNode,
    (
        With<CodexDetailPortrait>,
        Without<ShopPortrait>,
        Without<InspectorPortrait>,
    ),
>;

type EndlessBtnQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Node,
    (
        With<EndlessBtnNode>,
        Without<ShopPortrait>,
        Without<InspectorPortrait>,
    ),
>;

/// Keep Shop card portraits, Unit Inspector portrait, Codex showcase portrait, and Endless button synchronized.
pub fn sync_ui_portraits(
    session: Res<GameSession>,
    portraits: Res<PortraitAssets>,
    mut shop_q: ShopPortraitQuery,
    mut insp_q: InspectorPortraitQuery,
    mut codex_q: CodexPortraitQuery,
    mut endless_q: EndlessBtnQuery,
) {
    for (slot, mut img, mut node) in &mut shop_q {
        let handle = session
            .player
            .shop
            .get(slot.0)
            .filter(|o| !o.purchased)
            .and_then(|o| portraits.get(&o.unit_def_id));
        if let Some(h) = handle {
            if img.image != h {
                img.image = h;
            }
            node.display = Display::Flex;
        } else {
            node.display = Display::None;
        }
    }

    if let Ok((mut img, mut node)) = insp_q.get_single_mut() {
        let handle = active_inspected_unit_id(&session).and_then(|id| portraits.get(id));
        if let Some(h) = handle {
            if img.image != h {
                img.image = h;
            }
            node.display = Display::Flex;
        } else {
            node.display = Display::None;
        }
    }

    if let Ok(mut img) = codex_q.get_single_mut() {
        if let Some(h) = portraits.get(&session.codex_unit_id) {
            if img.image != h {
                img.image = h;
            }
        }
    }

    if let Ok(mut node) = endless_q.get_single_mut() {
        node.display = if session.phase == GamePhase::Victory {
            Display::Flex
        } else {
            Display::None
        };
    }
}
