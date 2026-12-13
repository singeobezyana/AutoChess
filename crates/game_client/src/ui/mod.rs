pub mod actions;
pub mod blessing_modal;
pub mod codex;
pub mod refresh;

use bevy::prelude::*;
use game_core::economy::{BENCH_SLOTS, SHOP_SLOTS};
use game_core::elements::Element;

use crate::i18n::UiFont;
use crate::state::GameSession;
use crate::theme::{ThemeId, ThemePalette};
use crate::ui::blessing_modal::spawn_blessing_modal;
use crate::ui::codex::spawn_codex_modal;

#[derive(Component, Clone, Copy)]
pub enum UiAction {
    StartCombat,
    EnterEndless,
    ToggleSpeed,
    ToggleAudio,
    AutoDeploy,
    RestartGame,
    ToggleHelp,
    ToggleCodex,
    InspectInCodex,
    ChooseBlessing(usize),
    CodexFilterElement(Option<Element>),
    CodexFilterCost(Option<u8>),
    CycleLanguage,
    CycleTheme,
    RefreshShop,
    BuyXp,
    BuyShop(usize),
    SelectBench(usize),
    ClickBagItem(usize),
    SellSelected,
}

/// Single unified marker for all localized/dynamic HUD text nodes.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum UiTextSlot {
    TopInfo,
    Banner,
    BtnStartCombat,
    BtnEndless,
    BtnSpeed,
    BtnAudio,
    BtnAutoDeploy,
    BtnRestart,
    BtnHelp,
    BtnCodex,
    BtnInspectDetail,
    BtnCloseHelp,
    HelpTitle,
    HelpBody,
    BtnCloseCodex,
    CodexTitle,
    CodexOdds,
    CodexElemFilter(usize),
    CodexCostFilter(usize),
    CodexDetailHeader,
    CodexStarCard(usize),
    CodexSkillCard,
    CodexDetailBody,
    BlessingTitle,
    BlessingSubtitle,
    BlessingChoiceTitle(usize),
    BlessingChoiceDesc(usize),
    BtnLanguage,
    BtnTheme,
    BtnRefresh,
    BtnBuyXp,
    BtnSell,
    HeaderSynergies,
    SynergyBody,
    HeaderItemBag,
    HeaderInspector,
    InspectorBody,
    HeaderCombatLog,
    CombatLogBody,
    LabelBench,
    LabelShop,
    ShopOffer(usize),
    BenchSlot(usize),
}

#[derive(Component, Clone, Copy)]
pub enum SurfaceRole {
    Panel,
    PanelAlt,
}

#[derive(Component, Clone, Copy)]
pub enum TextRole {
    Primary,
    Muted,
    AccentGold,
    AccentCyan,
}

#[derive(Component, Clone, Copy)]
pub enum ButtonRole {
    Primary,
    Secondary,
    Neutral,
    Danger,
    Card,
}

#[derive(Component)]
pub struct BagContainer;

#[derive(Component)]
pub struct ShopCardBorder(pub usize);

#[derive(Component)]
pub struct ShopPortrait(pub usize);

#[derive(Component)]
pub struct InspectorPortrait;

#[derive(Component)]
pub struct CodexDetailPortrait;

#[derive(Component)]
pub struct EndlessBtnNode;

#[derive(Component)]
pub struct BenchCardNode(pub usize);

#[derive(Component)]
pub struct HelpModalRoot;

pub fn setup_hud(mut commands: Commands, session: Res<GameSession>, ui_font: Res<UiFont>) {
    let pal = session.theme.palette();
    let font = &ui_font.handle;

    commands
        .spawn(Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::SpaceBetween,
            ..default()
        })
        .with_children(|root| {
            // === TOP BAR ===
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                    border: UiRect::bottom(Val::Px(1.0)),
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                },
                BackgroundColor(pal.panel_bg),
                BorderColor(pal.panel_border),
                SurfaceRole::Panel,
            ))
            .with_children(|top| {
                top.spawn((
                    Text::new(""),
                    text_font(font, 16.5),
                    TextColor(pal.accent_gold),
                    TextRole::AccentGold,
                    UiTextSlot::TopInfo,
                ));

                top.spawn(Node {
                    column_gap: Val::Px(6.0),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|btns| {
                    spawn_btn(btns, font, &pal, ButtonRole::Primary, UiAction::StartCombat, UiTextSlot::BtnStartCombat);
                    btns.spawn((
                        Button,
                        Node {
                            display: Display::None,
                            padding: UiRect::axes(Val::Px(11.0), Val::Px(6.0)),
                            border: UiRect::all(Val::Px(1.5)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            ..default()
                        },
                        BorderRadius::all(Val::Px(6.0)),
                        BackgroundColor(pal.btn_primary),
                        BorderColor(pal.accent_gold),
                        ButtonRole::Primary,
                        UiAction::EnterEndless,
                        EndlessBtnNode,
                    ))
                    .with_children(|b| {
                        b.spawn((
                            Text::new(""),
                            text_font(font, 13.0),
                            TextColor(pal.btn_text),
                            UiTextSlot::BtnEndless,
                        ));
                    });
                    spawn_btn(btns, font, &pal, ButtonRole::Secondary, UiAction::ToggleSpeed, UiTextSlot::BtnSpeed);
                    spawn_btn(btns, font, &pal, ButtonRole::Neutral, UiAction::AutoDeploy, UiTextSlot::BtnAutoDeploy);
                    spawn_btn(btns, font, &pal, ButtonRole::Secondary, UiAction::ToggleCodex, UiTextSlot::BtnCodex);
                    spawn_btn(btns, font, &pal, ButtonRole::Neutral, UiAction::ToggleAudio, UiTextSlot::BtnAudio);
                    spawn_btn(btns, font, &pal, ButtonRole::Neutral, UiAction::ToggleHelp, UiTextSlot::BtnHelp);
                    spawn_btn(btns, font, &pal, ButtonRole::Secondary, UiAction::CycleLanguage, UiTextSlot::BtnLanguage);
                    spawn_btn(btns, font, &pal, ButtonRole::Secondary, UiAction::CycleTheme, UiTextSlot::BtnTheme);
                    spawn_btn(btns, font, &pal, ButtonRole::Danger, UiAction::RestartGame, UiTextSlot::BtnRestart);
                });
            });

            // === STATUS BANNER ===
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(5.0)),
                    border: UiRect::bottom(Val::Px(1.0)),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(pal.panel_alt_bg),
                BorderColor(pal.panel_border),
                SurfaceRole::PanelAlt,
            ))
            .with_children(|b| {
                b.spawn((
                    Text::new(""),
                    text_font(font, 14.0),
                    TextColor(pal.accent_cyan),
                    TextRole::AccentCyan,
                    UiTextSlot::Banner,
                ));
            });

            // === MIDDLE ROW ===
            root.spawn(Node {
                width: Val::Percent(100.0),
                flex_grow: 1.0,
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::FlexStart,
                padding: UiRect::all(Val::Px(12.0)),
                ..default()
            })
            .with_children(|mid| {
                // Left Card: Synergies & Formation
                mid.spawn((
                    Node {
                        width: Val::Px(264.0),
                        padding: UiRect::all(Val::Px(13.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(8.0),
                        ..default()
                    },
                    BorderRadius::all(Val::Px(9.0)),
                    BackgroundColor(pal.panel_bg),
                    BorderColor(pal.panel_border),
                    SurfaceRole::Panel,
                ))
                .with_children(|left| {
                    left.spawn((
                        Text::new(""),
                        text_font(font, 14.5),
                        TextColor(pal.accent_gold),
                        TextRole::AccentGold,
                        UiTextSlot::HeaderSynergies,
                    ));
                    left.spawn((
                        Text::new(""),
                        text_font(font, 13.0),
                        TextColor(pal.text_primary),
                        TextRole::Primary,
                        UiTextSlot::SynergyBody,
                    ));
                });

                // Right Card: Item Bag + Inspector + Combat Log
                mid.spawn((
                    Node {
                        width: Val::Px(332.0),
                        padding: UiRect::all(Val::Px(13.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(7.0),
                        ..default()
                    },
                    BorderRadius::all(Val::Px(9.0)),
                    BackgroundColor(pal.panel_bg),
                    BorderColor(pal.panel_border),
                    SurfaceRole::Panel,
                ))
                .with_children(|right| {
                    right.spawn((
                        Text::new(""),
                        text_font(font, 14.0),
                        TextColor(pal.accent_gold),
                        TextRole::AccentGold,
                        UiTextSlot::HeaderItemBag,
                    ));
                    right.spawn((
                        Node {
                            flex_wrap: FlexWrap::Wrap,
                            column_gap: Val::Px(5.0),
                            row_gap: Val::Px(5.0),
                            min_height: Val::Px(26.0),
                            ..default()
                        },
                        BagContainer,
                    ));

                    right.spawn((
                        Text::new(""),
                        text_font(font, 14.0),
                        TextColor(pal.accent_cyan),
                        TextRole::AccentCyan,
                        UiTextSlot::HeaderInspector,
                    ));
                    right
                        .spawn(Node {
                            column_gap: Val::Px(10.0),
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|hdr_row| {
                            hdr_row.spawn((
                                ImageNode::default(),
                                Node {
                                    width: Val::Px(64.0),
                                    height: Val::Px(64.0),
                                    border: UiRect::all(Val::Px(1.5)),
                                    display: Display::None,
                                    ..default()
                                },
                                BorderRadius::all(Val::Px(8.0)),
                                BorderColor(pal.accent_gold),
                                InspectorPortrait,
                            ));
                            hdr_row
                                .spawn(Node {
                                    flex_direction: FlexDirection::Column,
                                    row_gap: Val::Px(6.0),
                                    ..default()
                                })
                                .with_children(|col| {
                                    spawn_btn(
                                        col,
                                        font,
                                        &pal,
                                        ButtonRole::Secondary,
                                        UiAction::InspectInCodex,
                                        UiTextSlot::BtnInspectDetail,
                                    );
                                    spawn_btn(
                                        col,
                                        font,
                                        &pal,
                                        ButtonRole::Danger,
                                        UiAction::SellSelected,
                                        UiTextSlot::BtnSell,
                                    );
                                });
                        });
                    right.spawn((
                        Text::new(""),
                        text_font(font, 12.0),
                        TextColor(pal.text_primary),
                        TextRole::Primary,
                        UiTextSlot::InspectorBody,
                    ));

                    right.spawn((
                        Text::new(""),
                        text_font(font, 13.0),
                        TextColor(pal.text_muted),
                        TextRole::Muted,
                        UiTextSlot::HeaderCombatLog,
                    ));
                    right.spawn((
                        Text::new(""),
                        text_font(font, 12.0),
                        TextColor(pal.text_muted),
                        TextRole::Muted,
                        UiTextSlot::CombatLogBody,
                    ));
                });
            });

            // === BOTTOM DOCK: BENCH + SHOP ===
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(10.0)),
                    border: UiRect::top(Val::Px(1.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(8.0),
                    ..default()
                },
                BackgroundColor(pal.panel_bg),
                BorderColor(pal.panel_border),
                SurfaceRole::Panel,
            ))
            .with_children(|bot| {
                // Bench Row
                bot.spawn(Node {
                    column_gap: Val::Px(6.0),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|bench_row| {
                    bench_row.spawn((
                        Text::new(""),
                        text_font(font, 12.5),
                        TextColor(pal.text_muted),
                        TextRole::Muted,
                        UiTextSlot::LabelBench,
                    ));
                    for i in 0..BENCH_SLOTS {
                        bench_row
                            .spawn((
                                Button,
                                Node {
                                    min_width: Val::Px(116.0),
                                    padding: UiRect::axes(Val::Px(9.0), Val::Px(7.0)),
                                    border: UiRect::all(Val::Px(1.5)),
                                    justify_content: JustifyContent::Center,
                                    ..default()
                                },
                                BorderRadius::all(Val::Px(7.0)),
                                BackgroundColor(pal.card_bg),
                                BorderColor(pal.panel_border),
                                ButtonRole::Card,
                                BenchCardNode(i),
                                UiAction::SelectBench(i),
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new("-"),
                                    text_font(font, 12.5),
                                    TextColor(pal.text_primary),
                                    TextRole::Primary,
                                    UiTextSlot::BenchSlot(i),
                                ));
                            });
                    }
                });

                // Shop Row
                bot.spawn(Node {
                    column_gap: Val::Px(8.0),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                })
                .with_children(|shop_row| {
                    shop_row
                        .spawn(Node {
                            column_gap: Val::Px(8.0),
                            align_items: AlignItems::Center,
                            ..default()
                        })
                        .with_children(|cards| {
                            cards.spawn((
                                Text::new(""),
                                text_font(font, 12.5),
                                TextColor(pal.accent_gold),
                                TextRole::AccentGold,
                                UiTextSlot::LabelShop,
                            ));
                            for i in 0..SHOP_SLOTS {
                                cards
                                    .spawn((
                                        Button,
                                        Node {
                                            width: Val::Px(216.0),
                                            padding: UiRect::axes(Val::Px(7.0), Val::Px(6.0)),
                                            border: UiRect::all(Val::Px(2.0)),
                                            flex_direction: FlexDirection::Row,
                                            align_items: AlignItems::Center,
                                            column_gap: Val::Px(7.0),
                                            ..default()
                                        },
                                        BorderRadius::all(Val::Px(8.0)),
                                        BackgroundColor(pal.card_bg),
                                        BorderColor(pal.panel_border),
                                        ButtonRole::Card,
                                        ShopCardBorder(i),
                                        UiAction::BuyShop(i),
                                    ))
                                    .with_children(|b| {
                                        b.spawn((
                                            ImageNode::default(),
                                            Node {
                                                width: Val::Px(44.0),
                                                height: Val::Px(44.0),
                                                flex_shrink: 0.0,
                                                ..default()
                                            },
                                            BorderRadius::all(Val::Px(5.0)),
                                            ShopPortrait(i),
                                        ));
                                        b.spawn((
                                            Text::new(""),
                                            text_font(font, 11.8),
                                            TextColor(pal.text_primary),
                                            TextRole::Primary,
                                            UiTextSlot::ShopOffer(i),
                                        ));
                                    });
                            }
                        });

                    shop_row
                        .spawn(Node {
                            column_gap: Val::Px(8.0),
                            ..default()
                        })
                        .with_children(|econ| {
                            spawn_btn(econ, font, &pal, ButtonRole::Secondary, UiAction::RefreshShop, UiTextSlot::BtnRefresh);
                            spawn_btn(econ, font, &pal, ButtonRole::Primary, UiAction::BuyXp, UiTextSlot::BtnBuyXp);
                        });
                });
            });
        });

    // === HOW-TO-PLAY MODAL OVERLAY ===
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
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.65)),
            Visibility::Hidden,
            GlobalZIndex(100),
            HelpModalRoot,
        ))
        .with_children(|scrim| {
            scrim
                .spawn((
                    Node {
                        width: Val::Px(680.0),
                        padding: UiRect::all(Val::Px(22.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(14.0),
                        ..default()
                    },
                    BorderRadius::all(Val::Px(12.0)),
                    BackgroundColor(pal.panel_bg),
                    BorderColor(pal.accent_gold),
                    SurfaceRole::Panel,
                ))
                .with_children(|card| {
                    card.spawn((
                        Text::new(""),
                        text_font(font, 18.0),
                        TextColor(pal.accent_gold),
                        TextRole::AccentGold,
                        UiTextSlot::HelpTitle,
                    ));
                    card.spawn((
                        Text::new(""),
                        text_font(font, 13.5),
                        TextColor(pal.text_primary),
                        TextRole::Primary,
                        UiTextSlot::HelpBody,
                    ));
                    spawn_btn(
                        card,
                        font,
                        &pal,
                        ButtonRole::Primary,
                        UiAction::ToggleHelp,
                        UiTextSlot::BtnCloseHelp,
                    );
                });
        });

    // === HERO POOL & FULL UNIT ABILITY CODEX MODAL ===
    spawn_codex_modal(&mut commands, font, &pal);

    // === 3-CHOICE ROGUELIKE WUXING BLESSING MODAL ===
    spawn_blessing_modal(&mut commands, font, &pal);
}

fn text_font(font: &Handle<Font>, size: f32) -> TextFont {
    TextFont {
        font: font.clone(),
        font_size: size,
        ..default()
    }
}

fn button_bg(pal: &ThemePalette, role: ButtonRole) -> Color {
    match role {
        ButtonRole::Primary => pal.btn_primary,
        ButtonRole::Secondary => pal.btn_secondary,
        ButtonRole::Neutral => pal.btn_neutral,
        ButtonRole::Danger => pal.btn_danger,
        ButtonRole::Card => pal.card_bg,
    }
}

fn spawn_btn(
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
                padding: UiRect::axes(Val::Px(11.0), Val::Px(6.0)),
                border: UiRect::all(Val::Px(1.0)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BorderRadius::all(Val::Px(6.0)),
            BackgroundColor(button_bg(pal, role)),
            BorderColor(pal.panel_border),
            role,
            action,
        ))
        .with_children(|b| {
            b.spawn((
                Text::new(""),
                text_font(font, 13.0),
                TextColor(pal.btn_text),
                slot,
            ));
        });
}

/// Live-update HUD panel backgrounds, borders, and text colors whenever theme changes.
pub fn sync_hud_theme(
    session: Res<GameSession>,
    mut last_theme: Local<Option<ThemeId>>,
    mut surfaces: Query<(&SurfaceRole, &mut BackgroundColor, &mut BorderColor)>,
    mut texts: Query<(&TextRole, &mut TextColor)>,
) {
    if *last_theme == Some(session.theme) {
        return;
    }
    *last_theme = Some(session.theme);

    let pal = session.theme.palette();
    for (role, mut bg, mut border) in &mut surfaces {
        bg.0 = match role {
            SurfaceRole::Panel => pal.panel_bg,
            SurfaceRole::PanelAlt => pal.panel_alt_bg,
        };
        border.0 = pal.panel_border;
    }

    for (role, mut color) in &mut texts {
        color.0 = match role {
            TextRole::Primary => pal.text_primary,
            TextRole::Muted => pal.text_muted,
            TextRole::AccentGold => pal.accent_gold,
            TextRole::AccentCyan => pal.accent_cyan,
        };
    }
}

/// Smooth hover and press feedback for all themed buttons and cards.
pub fn button_hover_feedback(
    session: Res<GameSession>,
    mut query: Query<(&Interaction, &ButtonRole, &mut BackgroundColor), With<Button>>,
) {
    let pal = session.theme.palette();
    for (interaction, role, mut bg) in &mut query {
        let base = LinearRgba::from(button_bg(&pal, *role));
        bg.0 = match interaction {
            Interaction::Pressed => Color::from(base * 0.78),
            Interaction::Hovered => Color::from(base * 1.24),
            Interaction::None => Color::from(base),
        };
    }
}
