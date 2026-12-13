use bevy::audio::Volume;
use bevy::prelude::*;

use crate::state::{GamePhase, GameSession};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SfxKind {
    Buy,
    StarUp,
    Deploy,
    Craft,
    AttackMelee,
    AttackRanged,
    Spell,
    Freeze,
    Victory,
    Defeat,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveBgmMode {
    Prep,
    Combat,
}

#[derive(Component)]
pub struct BgmPlayer;

#[derive(Resource)]
pub struct AudioAssets {
    pub bgm_prep: Handle<AudioSource>,
    pub bgm_combat: Handle<AudioSource>,
    pub sfx_buy: Handle<AudioSource>,
    pub sfx_star_up: Handle<AudioSource>,
    pub sfx_deploy: Handle<AudioSource>,
    pub sfx_craft: Handle<AudioSource>,
    pub sfx_attack_melee: Handle<AudioSource>,
    pub sfx_attack_ranged: Handle<AudioSource>,
    pub sfx_spell: Handle<AudioSource>,
    pub sfx_freeze: Handle<AudioSource>,
    pub sfx_victory: Handle<AudioSource>,
    pub sfx_defeat: Handle<AudioSource>,
}

#[derive(Resource, Default)]
pub struct SfxQueue {
    pub pending: Vec<SfxKind>,
}

impl SfxQueue {
    pub fn push(&mut self, sfx: SfxKind) {
        self.pending.push(sfx);
    }
}

pub fn load_audio_assets(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(AudioAssets {
        bgm_prep: asset_server.load("audio/bgm_prep.wav"),
        bgm_combat: asset_server.load("audio/bgm_combat.wav"),
        sfx_buy: asset_server.load("audio/sfx_buy.wav"),
        sfx_star_up: asset_server.load("audio/sfx_star_up.wav"),
        sfx_deploy: asset_server.load("audio/sfx_deploy.wav"),
        sfx_craft: asset_server.load("audio/sfx_craft.wav"),
        sfx_attack_melee: asset_server.load("audio/sfx_attack_melee.wav"),
        sfx_attack_ranged: asset_server.load("audio/sfx_attack_ranged.wav"),
        sfx_spell: asset_server.load("audio/sfx_spell.wav"),
        sfx_freeze: asset_server.load("audio/sfx_freeze.wav"),
        sfx_victory: asset_server.load("audio/sfx_victory.wav"),
        sfx_defeat: asset_server.load("audio/sfx_defeat.wav"),
    });
}

/// Automatically loops Prep or Combat BGM and honors the Mute toggle (`M` key or top-bar button).
pub fn sync_bgm_playback(
    mut commands: Commands,
    session: Res<GameSession>,
    assets: Res<AudioAssets>,
    bgm_q: Query<Entity, With<BgmPlayer>>,
    mut last_state: Local<Option<(ActiveBgmMode, bool)>>,
) {
    let desired_mode = if session.phase == GamePhase::Combat {
        ActiveBgmMode::Combat
    } else {
        ActiveBgmMode::Prep
    };
    let desired = (desired_mode, session.audio_muted);
    if *last_state == Some(desired) {
        return;
    }
    *last_state = Some(desired);

    for ent in &bgm_q {
        commands.entity(ent).despawn();
    }

    if session.audio_muted {
        return;
    }

    let track = match desired_mode {
        ActiveBgmMode::Prep => assets.bgm_prep.clone(),
        ActiveBgmMode::Combat => assets.bgm_combat.clone(),
    };
    let vol = match desired_mode {
        ActiveBgmMode::Prep => 0.32,
        ActiveBgmMode::Combat => 0.38,
    };

    commands.spawn((
        AudioPlayer::new(track),
        PlaybackSettings::LOOP.with_volume(Volume::new(vol)),
        BgmPlayer,
    ));
}

/// Play queued UI & combat SFX with lightweight rate-limiting so rapid 2x combat never clips.
pub fn flush_sfx_queue(
    mut commands: Commands,
    time: Res<Time>,
    session: Res<GameSession>,
    assets: Res<AudioAssets>,
    mut queue: ResMut<SfxQueue>,
    mut last_attack_t: Local<f32>,
    mut last_spell_t: Local<f32>,
) {
    let pending = std::mem::take(&mut queue.pending);
    if session.audio_muted || pending.is_empty() {
        return;
    }

    let now = time.elapsed_secs();
    for kind in pending {
        match kind {
            SfxKind::AttackMelee | SfxKind::AttackRanged => {
                if now - *last_attack_t < 0.11 {
                    continue;
                }
                *last_attack_t = now;
            }
            SfxKind::Spell | SfxKind::Freeze => {
                if now - *last_spell_t < 0.14 {
                    continue;
                }
                *last_spell_t = now;
            }
            _ => {}
        }

        let (handle, vol) = match kind {
            SfxKind::Buy => (&assets.sfx_buy, 0.55),
            SfxKind::StarUp => (&assets.sfx_star_up, 0.70),
            SfxKind::Deploy => (&assets.sfx_deploy, 0.55),
            SfxKind::Craft => (&assets.sfx_craft, 0.65),
            SfxKind::AttackMelee => (&assets.sfx_attack_melee, 0.34),
            SfxKind::AttackRanged => (&assets.sfx_attack_ranged, 0.28),
            SfxKind::Spell => (&assets.sfx_spell, 0.45),
            SfxKind::Freeze => (&assets.sfx_freeze, 0.42),
            SfxKind::Victory => (&assets.sfx_victory, 0.72),
            SfxKind::Defeat => (&assets.sfx_defeat, 0.68),
        };

        commands.spawn((
            AudioPlayer::new(handle.clone()),
            PlaybackSettings::DESPAWN.with_volume(Volume::new(vol)),
        ));
    }
}
