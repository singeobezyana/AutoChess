use bevy::prelude::*;

use crate::state::GameSession;
use crate::theme::ThemePalette;
use crate::ui::{ButtonRole, SurfaceRole, TextRole, UiAction, UiTextSlot};

#[derive(Component)]
pub struct BlessingModalRoot;

pub fn spawn_blessing_modal(commands: &mut Commands, font: &Handle<Font>, pal: &ThemePalette) {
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
            BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.78)),
            Visibility::Hidden,
            GlobalZIndex(120),
            BlessingModalRoot,
        ))
        .with_children(|scrim| {
            scrim
                .spawn((
                    Node {
                        width: Val::Px(940.0),
                        padding: UiRect::all(Val::Px(24.0)),
                        border: UiRect::all(Val::Px(2.0)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(14.0),
                        ..default()
                    },
                    BorderRadius::all(Val::Px(14.0)),
                    BackgroundColor(pal.panel_bg),
                    BorderColor(pal.accent_gold),
                    SurfaceRole::Panel,
                ))
                .with_children(|card| {
                    card.spawn((
                        Text::new(""),
                        TextFont {
                            font: font.clone(),
                            font_size: 21.0,
                            ..default()
                        },
                        TextColor(pal.accent_gold),
                        TextRole::AccentGold,
                        UiTextSlot::BlessingTitle,
                    ));
                    card.spawn((
                        Text::new(""),
                        TextFont {
                            font: font.clone(),
                            font_size: 14.0,
                            ..default()
                        },
                        TextColor(pal.accent_cyan),
                        TextRole::AccentCyan,
                        UiTextSlot::BlessingSubtitle,
                    ));

                    // 3 clickable Roguelike Blessing Cards
                    card.spawn(Node {
                        width: Val::Percent(100.0),
                        column_gap: Val::Px(14.0),
                        justify_content: JustifyContent::SpaceBetween,
                        ..default()
                    })
                    .with_children(|row| {
                        for idx in 0..3 {
                            row.spawn((
                                Button,
                                Node {
                                    flex_grow: 1.0,
                                    width: Val::Px(280.0),
                                    min_height: Val::Px(170.0),
                                    padding: UiRect::all(Val::Px(16.0)),
                                    border: UiRect::all(Val::Px(2.0)),
                                    flex_direction: FlexDirection::Column,
                                    justify_content: JustifyContent::SpaceBetween,
                                    row_gap: Val::Px(10.0),
                                    ..default()
                                },
                                BorderRadius::all(Val::Px(10.0)),
                                BackgroundColor(pal.card_bg),
                                BorderColor(pal.accent_gold),
                                ButtonRole::Card,
                                UiAction::ChooseBlessing(idx),
                            ))
                            .with_children(|b| {
                                b.spawn((
                                    Text::new(""),
                                    TextFont {
                                        font: font.clone(),
                                        font_size: 16.5,
                                        ..default()
                                    },
                                    TextColor(pal.accent_gold),
                                    TextRole::AccentGold,
                                    UiTextSlot::BlessingChoiceTitle(idx),
                                ));
                                b.spawn((
                                    Text::new(""),
                                    TextFont {
                                        font: font.clone(),
                                        font_size: 13.5,
                                        ..default()
                                    },
                                    TextColor(pal.text_primary),
                                    TextRole::Primary,
                                    UiTextSlot::BlessingChoiceDesc(idx),
                                ));
                            });
                        }
                    });
                });
        });
}

pub fn sync_blessing_modal(
    session: Res<GameSession>,
    mut modal_q: Query<&mut Visibility, With<BlessingModalRoot>>,
) {
    if let Ok(mut vis) = modal_q.get_single_mut() {
        *vis = if !session.pending_blessings.is_empty() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
}
