use bevy::prelude::*;
use game_core::economy::UnitLocation;

use crate::audio::{SfxKind, SfxQueue};
use crate::state::{GamePhase, GameSession, InspectedTarget};
use crate::ui::UiAction;

pub fn handle_ui_actions(
    query: Query<(&Interaction, &UiAction), Changed<Interaction>>,
    mut session: ResMut<GameSession>,
    mut sfx: ResMut<SfxQueue>,
) {
    for (interaction, action) in &query {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match *action {
            UiAction::StartCombat => session.start_combat(),
            UiAction::EnterEndless => {
                session.enter_endless_mode();
                sfx.push(SfxKind::StarUp);
            }
            UiAction::ToggleSpeed => {
                session.speed_multiplier = if session.speed_multiplier < 1.5 {
                    2.0
                } else {
                    1.0
                };
            }
            UiAction::ToggleAudio => {
                session.audio_muted = !session.audio_muted;
            }
            UiAction::AutoDeploy => {
                if session.phase == GamePhase::Prep {
                    let before = session.player.board.len();
                    session.player.auto_fill_board();
                    session.status_banner.clear();
                    if session.player.board.len() > before {
                        sfx.push(SfxKind::Deploy);
                    }
                }
            }
            UiAction::RestartGame => session.restart(),
            UiAction::ChooseBlessing(idx) => {
                if session.choose_blessing(idx).is_some() {
                    sfx.push(SfxKind::StarUp);
                }
            }
            UiAction::ToggleHelp => {
                session.show_help = !session.show_help;
                if session.show_help {
                    session.show_codex = false;
                }
            }
            UiAction::ToggleCodex => {
                session.show_codex = !session.show_codex;
                if session.show_codex {
                    session.show_help = false;
                }
            }
            UiAction::InspectInCodex => {
                let target = session
                    .selected_unit
                    .map(InspectedTarget::Owned)
                    .or_else(|| session.inspected.clone());
                let def_id = match target {
                    Some(InspectedTarget::Owned(UnitLocation::Bench(bi))) => session
                        .player
                        .bench
                        .get(bi)
                        .and_then(|o| o.as_ref())
                        .map(|u| u.unit_def_id.clone()),
                    Some(InspectedTarget::Owned(UnitLocation::Board(h))) => session
                        .player
                        .board
                        .iter()
                        .find(|(bh, _)| *bh == h)
                        .map(|(_, u)| u.unit_def_id.clone()),
                    Some(InspectedTarget::EnemyPreview(p)) => Some(p.unit_def_id),
                    None => None,
                };
                if let Some(id) = def_id {
                    session.codex_unit_id = id;
                    session.codex_elem_filter = None;
                    session.codex_cost_filter = None;
                }
                session.show_help = false;
                session.show_codex = true;
            }
            UiAction::CodexFilterElement(elem) => {
                session.codex_elem_filter = elem;
                if let Some(first) = crate::ui::codex::filtered_units(&session).first() {
                    session.codex_unit_id = first.id.clone();
                }
            }
            UiAction::CodexFilterCost(cost) => {
                session.codex_cost_filter = cost;
                if let Some(first) = crate::ui::codex::filtered_units(&session).first() {
                    session.codex_unit_id = first.id.clone();
                }
            }
            UiAction::CycleLanguage => {
                session.language = session.language.next();
                session.status_banner.clear();
            }
            UiAction::CycleTheme => {
                session.theme = session.theme.next();
            }
            UiAction::RefreshShop => {
                if session.phase == GamePhase::Prep {
                    let res = {
                        let GameSession {
                            player,
                            rng,
                            config,
                            ..
                        } = &mut *session;
                        player.refresh_shop(config, rng)
                    };
                    match res {
                        Ok(()) => session.status_banner.clear(),
                        Err(e) => session.status_banner = e.to_string(),
                    }
                }
            }
            UiAction::BuyXp => {
                if session.phase == GamePhase::Prep {
                    match session.player.buy_xp() {
                        Ok(()) => session.status_banner.clear(),
                        Err(e) => session.status_banner = e.to_string(),
                    }
                }
            }
            UiAction::BuyShop(idx) => {
                let (bought, starred) = session.buy_and_auto_deploy(idx);
                if starred {
                    sfx.push(SfxKind::StarUp);
                } else if bought {
                    sfx.push(SfxKind::Buy);
                }
            }
            UiAction::SelectBench(bi) => {
                if session.phase != GamePhase::Prep {
                    continue;
                }
                let loc = UnitLocation::Bench(bi);
                if let Some(bag_idx) = session.selected_bag_item {
                    if session.player.bench[bi].is_some() {
                        match session.player.equip_item(bag_idx, loc) {
                            Ok(item) => {
                                let name = session.item_display_name(item).to_string();
                                session.status_banner = session.language.msg_equipped(&name);
                                session.selected_bag_item = None;
                                session.inspected = Some(InspectedTarget::Owned(loc));
                                sfx.push(SfxKind::Craft);
                            }
                            Err(e) => session.status_banner = e.to_string(),
                        }
                        continue;
                    }
                }

                if let Some(prev) = session.selected_unit {
                    if prev == loc {
                        session.selected_unit = None;
                        session.status_banner.clear();
                    } else if let Err(e) = session.player.move_unit(prev, loc) {
                        session.status_banner = e.to_string();
                    } else {
                        session.selected_unit = None;
                        session.inspected = Some(InspectedTarget::Owned(loc));
                        session.status_banner.clear();
                        sfx.push(SfxKind::Deploy);
                    }
                } else if session.player.bench[bi].is_some() {
                    session.selected_unit = Some(loc);
                    session.inspected = Some(InspectedTarget::Owned(loc));
                    session.status_banner.clear();
                }
            }
            UiAction::ClickBagItem(idx) => {
                match session.try_bag_item_click(idx) {
                    Some(true) => sfx.push(SfxKind::Craft),
                    Some(false) => sfx.push(SfxKind::Deploy),
                    None => {}
                }
            }
            UiAction::SellSelected => {
                if session.phase == GamePhase::Prep {
                    if let Some(loc) = session.selected_unit {
                        let res = {
                            let GameSession { player, config, .. } = &mut *session;
                            player.sell_unit(loc, config)
                        };
                        match res {
                            Ok(gold) => {
                                session.selected_unit = None;
                                session.inspected = None;
                                session.status_banner = format!("+{gold}g");
                                sfx.push(SfxKind::Buy);
                            }
                            Err(e) => session.status_banner = e.to_string(),
                        }
                    }
                }
            }
        }
    }
}

/// Live-preview a Shop card's full stats, skill, aura & orb when the player hovers over it.
pub fn sync_shop_hover_preview(
    query: Query<(&Interaction, &UiAction), With<Button>>,
    mut session: ResMut<GameSession>,
) {
    let mut hovered_id = None;
    for (interaction, action) in &query {
        if matches!(interaction, Interaction::Hovered | Interaction::Pressed) {
            if let UiAction::BuyShop(idx) = *action {
                if let Some(offer) = session.player.shop.get(idx) {
                    if !offer.purchased {
                        hovered_id = Some(offer.unit_def_id.clone());
                    }
                }
            }
        }
    }
    if session.hovered_shop_unit != hovered_id {
        session.hovered_shop_unit = hovered_id;
    }
}

/// Intuitive keyboard shortcuts: Space (Start/Speed), R (Refresh), F (Buy XP), M (Mute), C (Codex), H (Guide), Esc (Cancel).
pub fn handle_keyboard_shortcuts(
    keys: Res<ButtonInput<KeyCode>>,
    mut session: ResMut<GameSession>,
) {
    if keys.just_pressed(KeyCode::KeyM) {
        session.audio_muted = !session.audio_muted;
        return;
    }

    if keys.just_pressed(KeyCode::Escape) {
        if session.show_codex {
            session.show_codex = false;
        } else if session.show_help {
            session.show_help = false;
        } else {
            session.selected_unit = None;
            session.selected_bag_item = None;
            session.status_banner.clear();
        }
        return;
    }

    if keys.just_pressed(KeyCode::KeyC) {
        session.show_codex = !session.show_codex;
        if session.show_codex {
            session.show_help = false;
        }
        return;
    }

    if keys.just_pressed(KeyCode::KeyH) {
        session.show_help = !session.show_help;
        if session.show_help {
            session.show_codex = false;
        }
        return;
    }

    if session.is_modal_open() {
        return;
    }

    if keys.just_pressed(KeyCode::Space) {
        match session.phase {
            GamePhase::Prep => session.start_combat(),
            GamePhase::Combat => {
                session.speed_multiplier = if session.speed_multiplier < 1.5 {
                    2.0
                } else {
                    1.0
                };
            }
            _ => {}
        }
    }

    if session.phase == GamePhase::Prep {
        if keys.just_pressed(KeyCode::KeyR) {
            let res = {
                let GameSession {
                    player,
                    rng,
                    config,
                    ..
                } = &mut *session;
                player.refresh_shop(config, rng)
            };
            if let Err(e) = res {
                session.status_banner = e.to_string();
            }
        }
        if keys.just_pressed(KeyCode::KeyF) {
            if let Err(e) = session.player.buy_xp() {
                session.status_banner = e.to_string();
            }
        }
    }
}
