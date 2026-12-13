use bevy::prelude::*;
use game_core::config::UnitDef;
use game_core::economy::tier_odds_for_level;
use game_core::elements::Element;
use game_core::fixed_math::{war3_armor_multiplier, TICK_RATE_HZ};
use game_core::stats::{compute_derived_stats, PrimaryAttr};

use crate::i18n::{Language, UiFont};
use crate::portraits::PortraitAssets;
use crate::state::GameSession;
use crate::theme::{element_color, ThemeId, ThemePalette};
use crate::ui::{ButtonRole, CodexDetailPortrait, SurfaceRole, TextRole, UiAction, UiTextSlot};

#[derive(Component)]
pub struct CodexModalRoot;

#[derive(Component)]
pub struct CodexRosterGrid;

#[derive(Component)]
pub struct CodexFilterBtn {
    pub elem: Option<Element>,
    pub cost: Option<u8>,
    pub is_cost_row: bool,
}

#[derive(Component)]
pub struct CodexUnitBtn(pub String);

pub fn spawn_codex_modal(commands: &mut Commands, font: &Handle<Font>, pal: &ThemePalette) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.74)),
            Visibility::Hidden,
            GlobalZIndex(110),
            CodexModalRoot,
        ))
        .with_children(|scrim| {
            scrim
                .spawn((
                    Node {
                        width: Val::Px(1280.0),
                        height: Val::Px(760.0),
                        padding: UiRect::all(Val::Px(20.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(12.0),
                        ..default()
                    },
                    BorderRadius::all(Val::Px(12.0)),
                    BackgroundColor(pal.panel_bg),
                    BorderColor(pal.accent_gold),
                    SurfaceRole::Panel,
                ))
                .with_children(|card| {
                    // Header row
                    card.spawn(Node {
                        width: Val::Percent(100.0),
                        justify_content: JustifyContent::SpaceBetween,
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|hdr| {
                        hdr.spawn((
                            Text::new(""),
                            codex_font(font, 20.0),
                            TextColor(pal.accent_gold),
                            TextRole::AccentGold,
                            UiTextSlot::CodexTitle,
                        ));
                        spawn_codex_btn(
                            hdr,
                            font,
                            pal,
                            ButtonRole::Danger,
                            UiAction::ToggleCodex,
                            UiTextSlot::BtnCloseCodex,
                        );
                    });

                    // Shop odds + filter count bar
                    card.spawn((
                        Text::new(""),
                        codex_font(font, 13.5),
                        TextColor(pal.accent_cyan),
                        TextRole::AccentCyan,
                        UiTextSlot::CodexOdds,
                    ));

                    // Filter buttons row (Elements + Costs)
                    card.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_wrap: FlexWrap::Wrap,
                        column_gap: Val::Px(6.0),
                        row_gap: Val::Px(6.0),
                        align_items: AlignItems::Center,
                        ..default()
                    })
                    .with_children(|filters| {
                        spawn_elem_filter(filters, font, pal, None, UiTextSlot::CodexElemFilter(0));
                        for (i, elem) in [
                            Element::Metal,
                            Element::Wood,
                            Element::Water,
                            Element::Fire,
                            Element::Earth,
                            Element::Chaos,
                        ]
                        .iter()
                        .enumerate()
                        {
                            spawn_elem_filter(
                                filters,
                                font,
                                pal,
                                Some(*elem),
                                UiTextSlot::CodexElemFilter(i + 1),
                            );
                        }

                        filters.spawn(Node {
                            width: Val::Px(14.0),
                            ..default()
                        });

                        spawn_cost_filter(filters, font, pal, None, UiTextSlot::CodexCostFilter(0));
                        for c in 1u8..=5u8 {
                            spawn_cost_filter(
                                filters,
                                font,
                                pal,
                                Some(c),
                                UiTextSlot::CodexCostFilter(usize::from(c)),
                            );
                        }
                    });

                    // Main split: Left Hero Pool Grid + Right Structured Hero Detail Page
                    card.spawn(Node {
                        width: Val::Percent(100.0),
                        flex_grow: 1.0,
                        column_gap: Val::Px(16.0),
                        ..default()
                    })
                    .with_children(|body| {
                        // Left: Hero Pool Roster Grid
                        body.spawn((
                            Node {
                                width: Val::Px(564.0),
                                padding: UiRect::all(Val::Px(10.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                flex_wrap: FlexWrap::Wrap,
                                align_content: AlignContent::FlexStart,
                                column_gap: Val::Px(8.0),
                                row_gap: Val::Px(8.0),
                                ..default()
                            },
                            BorderRadius::all(Val::Px(8.0)),
                            BackgroundColor(pal.panel_alt_bg),
                            BorderColor(pal.panel_border),
                            SurfaceRole::PanelAlt,
                            CodexRosterGrid,
                        ));

                        // Right: Structured Visual Ability & Scaling Page
                        body.spawn((
                            Node {
                                flex_grow: 1.0,
                                padding: UiRect::all(Val::Px(14.0)),
                                border: UiRect::all(Val::Px(1.5)),
                                flex_direction: FlexDirection::Column,
                                row_gap: Val::Px(10.0),
                                ..default()
                            },
                            BorderRadius::all(Val::Px(8.0)),
                            BackgroundColor(pal.panel_alt_bg),
                            BorderColor(pal.panel_border),
                            SurfaceRole::PanelAlt,
                        ))
                        .with_children(|detail| {
                            // 1. Hero Portrait + Title, Lore & Core Identity
                            detail
                                .spawn(Node {
                                    width: Val::Percent(100.0),
                                    column_gap: Val::Px(14.0),
                                    align_items: AlignItems::Center,
                                    ..default()
                                })
                                .with_children(|hdr_row| {
                                    hdr_row.spawn((
                                        ImageNode::default(),
                                        Node {
                                            width: Val::Px(86.0),
                                            height: Val::Px(86.0),
                                            flex_shrink: 0.0,
                                            border: UiRect::all(Val::Px(2.0)),
                                            ..default()
                                        },
                                        BorderRadius::all(Val::Px(10.0)),
                                        BorderColor(pal.accent_gold),
                                        CodexDetailPortrait,
                                    ));
                                    hdr_row.spawn((
                                        Text::new(""),
                                        codex_font(font, 15.5),
                                        TextColor(pal.accent_gold),
                                        TextRole::AccentGold,
                                        UiTextSlot::CodexDetailHeader,
                                    ));
                                });

                            // 2. Three Side-by-Side Star Scaling Cards (1★ Bronze / 2★ Silver / 3★ Gold)
                            detail
                                .spawn(Node {
                                    width: Val::Percent(100.0),
                                    column_gap: Val::Px(8.0),
                                    ..default()
                                })
                                .with_children(|stars_row| {
                                    let star_borders = [
                                        Color::srgb(0.82, 0.56, 0.30),
                                        Color::srgb(0.84, 0.90, 0.98),
                                        Color::srgb(1.0, 0.84, 0.20),
                                    ];
                                    for (idx, border_col) in star_borders.iter().enumerate() {
                                        stars_row
                                            .spawn((
                                                Node {
                                                    flex_grow: 1.0,
                                                    padding: UiRect::all(Val::Px(10.0)),
                                                    border: UiRect::all(Val::Px(1.5)),
                                                    ..default()
                                                },
                                                BorderRadius::all(Val::Px(7.0)),
                                                BackgroundColor(pal.panel_bg),
                                                BorderColor(*border_col),
                                                SurfaceRole::Panel,
                                            ))
                                            .with_children(|sc| {
                                                sc.spawn((
                                                    Text::new(""),
                                                    codex_font(font, 12.5),
                                                    TextColor(pal.text_primary),
                                                    TextRole::Primary,
                                                    UiTextSlot::CodexStarCard(idx),
                                                ));
                                            });
                                    }
                                });

                            // 3. Active Skill Card
                            detail
                                .spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        padding: UiRect::all(Val::Px(12.0)),
                                        border: UiRect::all(Val::Px(1.5)),
                                        ..default()
                                    },
                                    BorderRadius::all(Val::Px(7.0)),
                                    BackgroundColor(pal.panel_bg),
                                    BorderColor(pal.accent_cyan),
                                    SurfaceRole::Panel,
                                ))
                                .with_children(|box_node| {
                                    box_node.spawn((
                                        Text::new(""),
                                        codex_font(font, 13.5),
                                        TextColor(pal.text_primary),
                                        TextRole::Primary,
                                        UiTextSlot::CodexSkillCard,
                                    ));
                                });

                            // 4. Passives (Aura + Orb) & Wuxing Matchups Card
                            detail
                                .spawn((
                                    Node {
                                        width: Val::Percent(100.0),
                                        flex_grow: 1.0,
                                        padding: UiRect::all(Val::Px(12.0)),
                                        border: UiRect::all(Val::Px(1.5)),
                                        ..default()
                                    },
                                    BorderRadius::all(Val::Px(7.0)),
                                    BackgroundColor(pal.panel_bg),
                                    BorderColor(pal.panel_border),
                                    SurfaceRole::Panel,
                                ))
                                .with_children(|box_node| {
                                    box_node.spawn((
                                        Text::new(""),
                                        codex_font(font, 13.0),
                                        TextColor(pal.text_primary),
                                        TextRole::Primary,
                                        UiTextSlot::CodexDetailBody,
                                    ));
                                });
                        });
                    });
                });
        });
}

fn codex_font(font: &Handle<Font>, size: f32) -> TextFont {
    TextFont {
        font: font.clone(),
        font_size: size,
        ..default()
    }
}

fn spawn_codex_btn(
    parent: &mut ChildBuilder,
    font: &Handle<Font>,
    pal: &ThemePalette,
    role: ButtonRole,
    action: UiAction,
    slot: UiTextSlot,
) {
    parent
        .spawn((
            Button,
            Node {
                padding: UiRect::axes(Val::Px(14.0), Val::Px(7.0)),
                border: UiRect::all(Val::Px(1.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BorderRadius::all(Val::Px(6.0)),
            BackgroundColor(pal.btn_danger),
            BorderColor(pal.panel_border),
            role,
            action,
        ))
        .with_children(|b| {
            b.spawn((Text::new(""), codex_font(font, 13.0), TextColor(pal.btn_text), slot));
        });
}

fn spawn_elem_filter(
    parent: &mut ChildBuilder,
    font: &Handle<Font>,
    pal: &ThemePalette,
    elem: Option<Element>,
    slot: UiTextSlot,
) {
    let border_col = elem.map(element_color).unwrap_or(pal.panel_border);
    parent
        .spawn((
            Button,
            Node {
                padding: UiRect::axes(Val::Px(11.0), Val::Px(6.0)),
                border: UiRect::all(Val::Px(1.5)),
                ..default()
            },
            BorderRadius::all(Val::Px(6.0)),
            BackgroundColor(pal.card_bg),
            BorderColor(border_col),
            ButtonRole::Card,
            CodexFilterBtn {
                elem,
                cost: None,
                is_cost_row: false,
            },
            UiAction::CodexFilterElement(elem),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(""),
                codex_font(font, 13.0),
                TextColor(pal.text_primary),
                TextRole::Primary,
                slot,
            ));
        });
}

fn spawn_cost_filter(
    parent: &mut ChildBuilder,
    font: &Handle<Font>,
    pal: &ThemePalette,
    cost: Option<u8>,
    slot: UiTextSlot,
) {
    parent
        .spawn((
            Button,
            Node {
                padding: UiRect::axes(Val::Px(11.0), Val::Px(6.0)),
                border: UiRect::all(Val::Px(1.5)),
                ..default()
            },
            BorderRadius::all(Val::Px(6.0)),
            BackgroundColor(pal.card_bg),
            BorderColor(pal.panel_border),
            ButtonRole::Card,
            CodexFilterBtn {
                elem: None,
                cost,
                is_cost_row: true,
            },
            UiAction::CodexFilterCost(cost),
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(""),
                codex_font(font, 13.0),
                TextColor(pal.text_primary),
                TextRole::Primary,
                slot,
            ));
        });
}

pub fn handle_codex_unit_clicks(
    query: Query<(&Interaction, &CodexUnitBtn), Changed<Interaction>>,
    mut session: ResMut<GameSession>,
) {
    for (interaction, btn) in &query {
        if *interaction == Interaction::Pressed {
            session.codex_unit_id = btn.0.clone();
        }
    }
}

type RosterSignature = (
    bool,
    Option<Element>,
    Option<u8>,
    String,
    Language,
    ThemeId,
);

pub fn sync_codex_modal(
    mut commands: Commands,
    session: Res<GameSession>,
    ui_font: Res<UiFont>,
    portraits: Res<PortraitAssets>,
    mut modal_q: Query<&mut Visibility, With<CodexModalRoot>>,
    mut filter_q: Query<(&CodexFilterBtn, &mut BorderColor)>,
    grid_q: Query<(Entity, Option<&Children>), With<CodexRosterGrid>>,
    mut last_sig: Local<Option<RosterSignature>>,
) {
    if let Ok(mut vis) = modal_q.get_single_mut() {
        *vis = if session.show_codex {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }

    if !session.show_codex {
        return;
    }

    let pal = session.theme.palette();
    for (btn, mut border) in &mut filter_q {
        let active = if btn.is_cost_row {
            session.codex_cost_filter == btn.cost
        } else {
            session.codex_elem_filter == btn.elem
        };
        border.0 = if active {
            pal.accent_gold
        } else if let Some(e) = btn.elem {
            element_color(e)
        } else {
            pal.panel_border
        };
    }

    let sig: RosterSignature = (
        session.show_codex,
        session.codex_elem_filter,
        session.codex_cost_filter,
        session.codex_unit_id.clone(),
        session.language,
        session.theme,
    );
    if last_sig.as_ref() == Some(&sig) {
        return;
    }
    *last_sig = Some(sig);

    let Ok((grid_ent, children)) = grid_q.get_single() else {
        return;
    };
    if let Some(ch) = children {
        for &c in ch.iter() {
            commands.entity(c).despawn_recursive();
        }
    }

    let lang = session.language;
    let filtered = filtered_units(&session);

    commands.entity(grid_ent).with_children(|parent| {
        for def in filtered {
            let is_selected = session.codex_unit_id == def.id;
            let elem_col = element_color(def.element);
            let border_col = if is_selected {
                pal.accent_gold
            } else {
                elem_col
            };
            let bg = if is_selected {
                Color::from(LinearRgba::from(pal.card_bg) * 1.45)
            } else {
                pal.card_bg
            };

            let mut tags = Vec::new();
            if def.innate_aura.is_some() {
                tags.push(if lang.is_cjk_names() { "光环" } else { "Aura" });
            }
            if def.innate_orb.is_some() {
                tags.push(if lang.is_cjk_names() { "法球" } else { "Orb" });
            }
            let tag_str = if tags.is_empty() {
                String::new()
            } else {
                format!(" · {}", tags.join("+"))
            };

            let line1 = format!(
                "{}  ({}g)  [{}]",
                session.unit_display_name(&def.id),
                def.cost,
                lang.element_name(def.element),
            );
            let line2 = format!(
                "{}·{} | {}{tag_str}",
                lang.role_tag(def.attack_range),
                lang.primary_attr_name(def.primary_attr),
                if lang.is_cjk_names() {
                    def.spell.name.as_str()
                } else {
                    def.en_name.as_str()
                }
            );

            parent
                .spawn((
                    Button,
                    Node {
                        width: Val::Px(266.0),
                        padding: UiRect::axes(Val::Px(8.0), Val::Px(6.0)),
                        border: UiRect::all(Val::Px(if is_selected { 2.5 } else { 1.5 })),
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(8.0),
                        ..default()
                    },
                    BorderRadius::all(Val::Px(7.0)),
                    BackgroundColor(bg),
                    BorderColor(border_col),
                    CodexUnitBtn(def.id.clone()),
                ))
                .with_children(|card| {
                    if let Some(img) = portraits.get(&def.id) {
                        card.spawn((
                            ImageNode::new(img),
                            Node {
                                width: Val::Px(44.0),
                                height: Val::Px(44.0),
                                flex_shrink: 0.0,
                                ..default()
                            },
                            BorderRadius::all(Val::Px(5.0)),
                        ));
                    }
                    card.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(2.0),
                        ..default()
                    })
                    .with_children(|col| {
                        col.spawn((
                            Text::new(line1),
                            codex_font(&ui_font.handle, 13.0),
                            TextColor(if is_selected {
                                pal.accent_gold
                            } else {
                                pal.text_primary
                            }),
                        ));
                        col.spawn((
                            Text::new(line2),
                            codex_font(&ui_font.handle, 11.5),
                            TextColor(pal.text_muted),
                        ));
                    });
                });
        }
    });
}

pub fn filtered_units(session: &GameSession) -> Vec<&UnitDef> {
    session
        .config
        .unit_list
        .iter()
        .filter(|u| {
            session.codex_elem_filter.is_none_or(|e| u.element == e)
                && session.codex_cost_filter.is_none_or(|c| u.cost == c)
        })
        .collect()
}

pub fn build_codex_odds_text(session: &GameSession) -> String {
    let odds = tier_odds_for_level(session.player.level);
    let shown = filtered_units(session).len();
    session.language.codex_odds_line(
        session.player.level,
        odds,
        shown,
        session.config.unit_list.len(),
    )
}

pub fn build_codex_detail_header(session: &GameSession) -> String {
    let lang = session.language;
    let Some(def) = session.config.unit(&session.codex_unit_id) else {
        return String::new();
    };
    format!(
        "{} ·「{}」({})  ·  {}g\n[{} | {} R:{} | {} | MP:{}]\n{}",
        def.name,
        def.title,
        def.en_name,
        def.cost,
        lang.element_name(def.element),
        lang.role_tag(def.attack_range),
        def.attack_range,
        lang.primary_attr_name(def.primary_attr),
        def.max_mana,
        def.lore,
    )
}

pub fn build_codex_star_card(session: &GameSession, star: u8) -> String {
    let lang = session.language;
    let Some(def) = session.config.unit(&session.codex_unit_id) else {
        return String::new();
    };
    let attrs = def.attributes().scaled_for_star(star);
    let d = compute_derived_stats(
        attrs,
        def.primary_attr,
        def.base_hp,
        def.base_atk,
        def.base_armor,
        star,
    );
    let base_aps = TICK_RATE_HZ as f32 / def.attack_interval_ticks as f32;
    let aps = base_aps * (d.attack_speed_pct.to_num::<f32>() / 100.0);
    let armor_mult = war3_armor_multiplier(d.armor).to_num::<f32>();
    let dr_pct = ((1.0 - armor_mult) * 100.0).round() as i32;

    let stars_str = match star {
        1 => "★ (1★)",
        2 => "★★ (2★)",
        _ => "★★★ (3★)",
    };

    format!(
        "{stars_str}\nHP: {} (+{:.1}/s)\nATK: {:.0} | AS: {:.2}/s\nARM: {:.1} (-{dr_pct}%)\nSP: {:.0}% | MP/hit: {:.0}\n{}:{} {}:{} {}:{}",
        d.max_hp,
        d.hp_regen_per_sec.to_num::<f32>(),
        d.base_atk.to_num::<f32>(),
        aps,
        d.armor.to_num::<f32>(),
        d.spell_power_pct.to_num::<f32>(),
        d.mana_per_attack.to_num::<f32>(),
        lang.primary_attr_name(PrimaryAttr::Str),
        attrs.str_val,
        lang.primary_attr_name(PrimaryAttr::Agi),
        attrs.agi_val,
        lang.primary_attr_name(PrimaryAttr::Int),
        attrs.int_val,
    )
}

pub fn build_codex_skill_card(session: &GameSession) -> String {
    let lang = session.language;
    let Some(def) = session.config.unit(&session.codex_unit_id) else {
        return String::new();
    };
    format!(
        "{}  「{}」 (MP: {})\n{}",
        lang.codex_section_skill(),
        def.spell.name,
        def.max_mana,
        lang.describe_spell(&def.spell.kind),
    )
}

pub fn build_codex_detail_body(session: &GameSession) -> String {
    let lang = session.language;
    let Some(def) = session.config.unit(&session.codex_unit_id) else {
        return String::new();
    };

    let mut out = String::new();
    out.push_str(&format!(
        "★ {}: {}\n\n",
        lang.label_signature_trait(),
        lang.describe_hero_trait(def.hero_trait)
    ));
    out.push_str(lang.codex_section_passives());
    out.push('\n');
    let mut has_passive = false;
    if let Some(ref aura) = def.innate_aura {
        has_passive = true;
        out.push_str(&format!("  • {}\n", lang.describe_aura(aura)));
    }
    if let Some(orb) = def.innate_orb {
        has_passive = true;
        out.push_str(&format!("  • {}\n", lang.describe_orb(orb)));
    }
    if !has_passive {
        out.push_str(&format!("  • {}\n", lang.label_none()));
    }
    out.push('\n');
    out.push_str(lang.codex_section_wuxing());
    out.push('\n');
    out.push_str("  ");
    out.push_str(&lang.describe_element_wuxing(def.element));
    out
}
