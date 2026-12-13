mod audio;
mod i18n;
mod portraits;
mod scene;
mod state;
mod theme;
mod ui;

use bevy::prelude::*;
use game_core::fixed_math::TICK_DURATION_MS;

use crate::audio::{
    flush_sfx_queue, load_audio_assets, sync_bgm_playback, SfxKind, SfxQueue,
};
use crate::i18n::load_ui_font;
use crate::portraits::load_portrait_assets;
use crate::scene::board::{
    draw_formation_gizmos, hex_board_interaction, orbit_camera_control, setup_3d_scene,
    sync_scene_theme, update_hex_tile_materials,
};
use crate::scene::visuals::{
    animate_hero_details, animate_vfx, setup_vfx_assets, spawn_combat_vfx, sync_unit_visuals,
    VisualRegistry,
};
use crate::state::{GamePhase, GameSession};
use crate::ui::actions::{handle_keyboard_shortcuts, handle_ui_actions, sync_shop_hover_preview};
use crate::ui::blessing_modal::sync_blessing_modal;
use crate::ui::codex::{handle_codex_unit_clicks, sync_codex_modal};
use crate::ui::refresh::{refresh_hud_texts, sync_help_modal, sync_ui_portraits};
use crate::ui::{button_hover_feedback, setup_hud, sync_hud_theme};

fn init_ui_font(mut commands: Commands, mut fonts: ResMut<Assets<Font>>) {
    let ui_font = load_ui_font(&mut fonts);
    commands.insert_resource(ui_font);
}

/// Steps the deterministic 20Hz `game_core::BattleSimulation` during Combat phase.
fn tick_deterministic_combat(
    time: Res<Time>,
    mut session: ResMut<GameSession>,
    mut sfx: ResMut<SfxQueue>,
) {
    if session.phase != GamePhase::Combat {
        return;
    }

    let step_sec = (TICK_DURATION_MS as f32) / 1000.0;
    session.tick_accumulator += time.delta_secs() * session.speed_multiplier;

    let mut finished_result = None;
    let mut new_events = Vec::new();
    let mut latest_snapshots = None;

    {
        let GameSession {
            simulation,
            tick_accumulator,
            ..
        } = &mut *session;
        if let Some(sim) = simulation.as_mut() {
            while *tick_accumulator >= step_sec && sim.finished.is_none() {
                *tick_accumulator -= step_sec;
                let evs = sim.step_tick();
                new_events.extend(evs);
            }
            latest_snapshots = Some(sim.snapshot_units());
            if let Some(res) = sim.finished {
                finished_result = Some(res);
            }
        }
    }

    session.pending_vfx_events.extend(new_events);
    if let Some(snaps) = latest_snapshots {
        session.cached_snapshots = snaps;
    }
    if let Some(res) = finished_result {
        let won = session.finish_combat(res);
        sfx.push(if won {
            SfxKind::Victory
        } else {
            SfxKind::Defeat
        });
    }
}

fn resolve_asset_dir() -> String {
    let candidates = [
        std::path::PathBuf::from("assets"),
        std::path::PathBuf::from("../../assets"),
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets"),
    ];
    for p in candidates {
        if p.join("portraits").is_dir() && p.join("audio").is_dir() {
            if let Ok(canon) = std::fs::canonicalize(&p) {
                return canon.to_string_lossy().into_owned();
            }
            return p.to_string_lossy().into_owned();
        }
    }
    "assets".to_string()
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let session = GameSession::new_roguelike()?;
    let initial_clear = session.theme.palette().clear_color;
    let asset_dir = resolve_asset_dir();

    App::new()
        .add_plugins(
            DefaultPlugins
                .set(AssetPlugin {
                    file_path: asset_dir,
                    ..default()
                })
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Wuxing Auto-Chess v0.1 — 五行自走棋 (Pure Rust + Bevy 3D)".into(),
                        resolution: (1440.0_f32, 860.0_f32).into(),
                        ..default()
                    }),
                    ..default()
                }),
        )
        .insert_resource(ClearColor(initial_clear))
        .insert_resource(session)
        .init_resource::<VisualRegistry>()
        .init_resource::<SfxQueue>()
        .add_systems(
            Startup,
            (
                init_ui_font,
                load_audio_assets,
                load_portrait_assets,
                setup_3d_scene,
                setup_vfx_assets,
                setup_hud,
            )
                .chain(),
        )
        .add_systems(
            Update,
            (
                (
                    orbit_camera_control,
                    hex_board_interaction,
                    handle_ui_actions,
                    sync_shop_hover_preview,
                    handle_codex_unit_clicks,
                    handle_keyboard_shortcuts,
                    button_hover_feedback,
                    sync_scene_theme,
                    sync_hud_theme,
                    tick_deterministic_combat,
                )
                    .chain(),
                (
                    update_hex_tile_materials,
                    draw_formation_gizmos,
                    sync_unit_visuals,
                    animate_hero_details,
                    spawn_combat_vfx,
                    animate_vfx,
                    refresh_hud_texts,
                    sync_ui_portraits,
                    sync_help_modal,
                    sync_codex_modal,
                    sync_blessing_modal,
                    sync_bgm_playback,
                    flush_sfx_queue,
                )
                    .chain(),
            )
                .chain(),
        )
        .run();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::resolve_asset_dir;
    use game_core::config::GameConfig;
    use std::path::Path;

    #[test]
    fn test_all_v01_portraits_and_audio_assets_exist() -> Result<(), Box<dyn std::error::Error>> {
        let dir = resolve_asset_dir();
        let root = Path::new(&dir);
        let cfg = GameConfig::load_embedded()?;
        for unit in &cfg.unit_list {
            let p = root.join("portraits").join(format!("{}.png", unit.id));
            assert!(p.is_file(), "missing hero portrait: {}", p.display());
        }
        for wav in [
            "bgm_prep.wav",
            "bgm_combat.wav",
            "sfx_buy.wav",
            "sfx_star_up.wav",
            "sfx_deploy.wav",
            "sfx_craft.wav",
            "sfx_attack_melee.wav",
            "sfx_attack_ranged.wav",
            "sfx_spell.wav",
            "sfx_freeze.wav",
            "sfx_victory.wav",
            "sfx_defeat.wav",
        ] {
            let a = root.join("audio").join(wav);
            assert!(a.is_file(), "missing audio asset: {}", a.display());
        }
        Ok(())
    }
}
