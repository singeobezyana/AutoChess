use std::collections::HashMap;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use game_core::combat::{CombatEvent, Team, UnitRenderSnapshot};
use game_core::elements::Element;

use crate::audio::{SfxKind, SfxQueue};
use crate::portraits::PortraitAssets;
use crate::scene::board::OrbitCamera;
use crate::scene::piece_builder::{
    default_facing, spawn_hero_piece, star_scale, FloatingCrystal, HealthBarBillboard, HpBarFill,
    ManaBarFill, PieceSpec, ShieldBarFill, UnitVisualRoot,
};
use crate::state::{GamePhase, GameSession};
use crate::theme::{element_color, hex_to_world};

#[derive(Component)]
pub struct ProjectileVfx {
    pub start: Vec3,
    pub end: Vec3,
    pub elapsed: f32,
    pub duration: f32,
}

#[derive(Component)]
pub struct RingVfx {
    pub elapsed: f32,
    pub duration: f32,
    pub max_scale: f32,
}

#[derive(Resource, Default)]
pub struct VisualRegistry {
    pub entities: HashMap<u32, Entity>,
    pub last_phase: Option<GamePhase>,
    pub last_prep_hash: u64,
    /// Brief forward lunge offsets (unit_key -> (lunge_vec, remaining_sec)) on attack.
    pub attack_lunges: HashMap<u32, (Vec3, f32)>,
}

/// Pre-allocated VFX meshes & materials reused across all combat hits/spells.
#[derive(Resource)]
pub struct VfxAssets {
    pub projectile_mesh: Handle<Mesh>,
    pub ring_mesh: Handle<Mesh>,
    pub projectile_mats: HashMap<Element, Handle<StandardMaterial>>,
    pub ring_mats: HashMap<Element, Handle<StandardMaterial>>,
}

pub fn setup_vfx_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let projectile_mesh = meshes.add(Sphere::new(0.20));
    let ring_mesh = meshes.add(Torus::new(0.62, 0.08));
    let mut projectile_mats = HashMap::new();
    let mut ring_mats = HashMap::new();

    for elem in [
        Element::Metal,
        Element::Wood,
        Element::Water,
        Element::Fire,
        Element::Earth,
        Element::Chaos,
    ] {
        let col = element_color(elem);
        projectile_mats.insert(
            elem,
            materials.add(StandardMaterial {
                base_color: col,
                emissive: LinearRgba::from(col) * 2.6,
                unlit: true,
                ..default()
            }),
        );
        ring_mats.insert(
            elem,
            materials.add(StandardMaterial {
                base_color: col,
                emissive: LinearRgba::from(col) * 3.0,
                unlit: true,
                ..default()
            }),
        );
    }

    commands.insert_resource(VfxAssets {
        projectile_mesh,
        ring_mesh,
        projectile_mats,
        ring_mats,
    });
}

type RootTfQuery<'w, 's> = Query<'w, 's, &'static mut Transform, With<UnitVisualRoot>>;
type BarTfQuery<'w, 's, Bar> = Query<'w, 's, (&'static Bar, &'static mut Transform)>;

type UnitTransformSet<'w, 's> = ParamSet<
    'w,
    's,
    (
        RootTfQuery<'w, 's>,
        BarTfQuery<'w, 's, HpBarFill>,
        BarTfQuery<'w, 's, ManaBarFill>,
        BarTfQuery<'w, 's, ShieldBarFill>,
    ),
>;

#[derive(SystemParam)]
pub struct UnitTransformQueries<'w, 's> {
    transforms: UnitTransformSet<'w, 's>,
}

/// Synchronize 3D sculpted chess heroes with Prep board or live Combat snapshots.
pub fn sync_unit_visuals(
    mut commands: Commands,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    session: Res<GameSession>,
    portraits: Res<PortraitAssets>,
    mut registry: ResMut<VisualRegistry>,
    mut unit_tfs: UnitTransformQueries,
) {
    let mut specs: Vec<PieceSpec> = Vec::new();

    match session.phase {
        GamePhase::Prep | GamePhase::Victory | GamePhase::Defeat => {
            let form = session.player.compute_board_formation(&session.config);
            for (hex, u) in &session.player.board {
                if let Some(def) = session.config.unit(&u.unit_def_id) {
                    specs.push(PieceSpec {
                        key: u.instance_id,
                        team: Team::Player,
                        star: u.star,
                        element: def.element,
                        primary_attr: def.primary_attr,
                        attack_range: def.attack_range,
                        pos: hex_to_world(&session.layout, *hex, 0.0),
                        hp_ratio: 1.0,
                        mana_ratio: 0.0,
                        shield_ratio: 0.0,
                        alive: true,
                        has_aura: def.innate_aura.is_some(),
                        in_wuxing_cycle: form.wuxing_cycle_units.contains(&u.instance_id),
                        stunned: false,
                        portrait: portraits.get(&def.id),
                    });
                }
            }
            for (i, p) in session.current_enemy_placements().iter().enumerate() {
                if let Some(def) = session.config.unit(&p.unit_def_id) {
                    specs.push(PieceSpec {
                        key: 100_000 + i as u32,
                        team: Team::Enemy,
                        star: p.star,
                        element: def.element,
                        primary_attr: def.primary_attr,
                        attack_range: def.attack_range,
                        pos: hex_to_world(&session.layout, p.hex, 0.0),
                        hp_ratio: 1.0,
                        mana_ratio: 0.0,
                        shield_ratio: 0.0,
                        alive: true,
                        has_aura: def.innate_aura.is_some(),
                        in_wuxing_cycle: false,
                        stunned: false,
                        portrait: portraits.get(&def.id),
                    });
                }
            }
        }
        GamePhase::Combat => {
            for snap in &session.cached_snapshots {
                specs.push(snapshot_to_spec(&session, &portraits, snap));
            }
        }
    }

    let mut roster_hash = session.phase as u64 * 1_000_003;
    for s in &specs {
        roster_hash = roster_hash
            .wrapping_mul(31)
            .wrapping_add(u64::from(s.key) * 17 + u64::from(s.star) + u64::from(s.in_wuxing_cycle) * 7);
    }

    let need_rebuild = registry.last_phase != Some(session.phase)
        || (session.phase != GamePhase::Combat && registry.last_prep_hash != roster_hash);

    if need_rebuild {
        for (_, ent) in registry.entities.drain() {
            commands.entity(ent).despawn_recursive();
        }
        registry.attack_lunges.clear();
        registry.last_phase = Some(session.phase);
        registry.last_prep_hash = roster_hash;

        for s in &specs {
            let ent = spawn_hero_piece(&mut commands, &mut meshes, &mut materials, s);
            registry.entities.insert(s.key, ent);
        }
        return;
    }

    // Decay attack lunges
    let dt = time.delta_secs();
    registry.attack_lunges.retain(|_, (_, rem)| {
        *rem -= dt;
        *rem > 0.0
    });

    let spec_map: HashMap<u32, &PieceSpec> = specs.iter().map(|s| (s.key, s)).collect();

    {
        let mut root_q = unit_tfs.transforms.p0();
        for (&key, &ent) in &registry.entities {
            if let Some(spec) = spec_map.get(&key) {
                if let Ok(mut tf) = root_q.get_mut(ent) {
                    let target_scale = if spec.alive {
                        star_scale(spec.star)
                    } else {
                        0.01
                    };
                    let lunge = registry
                        .attack_lunges
                        .get(&key)
                        .map(|&(v, rem)| v * (rem / 0.16).clamp(0.0, 1.0))
                        .unwrap_or(Vec3::ZERO);
                    tf.translation = tf.translation.lerp(spec.pos + lunge, 0.38);
                    tf.scale = Vec3::splat(target_scale);
                    let base_rot = default_facing(spec.team);
                    tf.rotation = if spec.stunned {
                        base_rot * Quat::from_rotation_z(0.20)
                    } else {
                        base_rot
                    };
                }
            }
        }
    }

    let half_bar = 0.64;
    for (bar, mut tf) in &mut unit_tfs.transforms.p1() {
        if let Some(spec) = spec_map.get(&bar.key) {
            let ratio = spec.hp_ratio.clamp(0.001, 1.0);
            tf.scale.x = ratio;
            tf.translation.x = -(1.0 - ratio) * half_bar;
        }
    }
    for (bar, mut tf) in &mut unit_tfs.transforms.p2() {
        if let Some(spec) = spec_map.get(&bar.key) {
            let ratio = spec.mana_ratio.clamp(0.001, 1.0);
            tf.scale.x = ratio;
            tf.translation.x = -(1.0 - ratio) * half_bar;
        }
    }
    for (bar, mut tf) in &mut unit_tfs.transforms.p3() {
        if let Some(spec) = spec_map.get(&bar.key) {
            let ratio = spec.shield_ratio.clamp(0.0, 1.0);
            tf.scale.x = ratio.max(0.001);
            tf.translation.x = -(1.0 - ratio) * half_bar;
        }
    }
}

type BillboardQuery<'w, 's> = Query<
    'w,
    's,
    (&'static Parent, &'static mut Transform),
    (With<HealthBarBillboard>, Without<FloatingCrystal>),
>;

/// Keep 3D health/mana bars billboarded cleanly toward the orbit camera and animate mage crystals.
pub fn animate_hero_details(
    time: Res<Time>,
    cam_q: Query<&OrbitCamera>,
    roots: Query<&UnitVisualRoot>,
    mut bars: BillboardQuery,
    mut crystals: Query<(&FloatingCrystal, &mut Transform), Without<HealthBarBillboard>>,
) {
    let t = time.elapsed_secs();
    for (crystal, mut tf) in &mut crystals {
        tf.translation.y = crystal.base_y + (t * 2.8 + crystal.phase).sin() * 0.06;
        tf.rotate_y(time.delta_secs() * 1.4);
    }

    let Ok(cam) = cam_q.get_single() else {
        return;
    };
    let cam_yaw = Quat::from_rotation_y(cam.yaw);
    for (parent, mut tf) in &mut bars {
        let parent_rot = roots
            .get(parent.get())
            .map(|r| default_facing(r.team))
            .unwrap_or(Quat::IDENTITY);
        tf.rotation = parent_rot.inverse() * cam_yaw;
    }
}

fn snapshot_to_spec(
    session: &GameSession,
    portraits: &PortraitAssets,
    snap: &UnitRenderSnapshot,
) -> PieceSpec {
    let from = hex_to_world(&session.layout, snap.visual_from_hex, 0.0);
    let to = hex_to_world(&session.layout, snap.hex, 0.0);
    let t = f32::from(snap.move_progress_pct) / 100.0;
    let pos = from.lerp(to, t);

    let attack_range = session
        .config
        .unit(&snap.unit_def_id)
        .map(|d| d.attack_range)
        .unwrap_or(1);

    let hp_ratio = if snap.max_hp > 0 {
        snap.hp as f32 / snap.max_hp as f32
    } else {
        0.0
    };
    let mana_ratio = if snap.max_mana > 0 {
        snap.mana as f32 / snap.max_mana as f32
    } else {
        0.0
    };
    let shield_ratio = if snap.max_hp > 0 && snap.shield > 0 {
        (snap.shield as f32 / snap.max_hp as f32).min(1.0)
    } else {
        0.0
    };

    PieceSpec {
        key: snap.runtime_id,
        team: snap.team,
        star: snap.star,
        element: snap.element,
        primary_attr: snap.primary_attr,
        attack_range,
        pos,
        hp_ratio,
        mana_ratio,
        shield_ratio,
        alive: snap.alive,
        has_aura: snap.has_aura,
        in_wuxing_cycle: snap.in_wuxing_cycle,
        stunned: snap.stunned,
        portrait: portraits.get(&snap.unit_def_id),
    }
}

/// Spawn 3D projectiles, spell shockwaves, attack lunges, combat SFX, and chain lightning from CombatEvents.
pub fn spawn_combat_vfx(
    mut commands: Commands,
    vfx_assets: Res<VfxAssets>,
    mut registry: ResMut<VisualRegistry>,
    mut session: ResMut<GameSession>,
    mut sfx: ResMut<SfxQueue>,
    mut gizmos: Gizmos,
) {
    let events = std::mem::take(&mut session.pending_vfx_events);
    for ev in events {
        match ev {
            CombatEvent::UnitAttacked {
                attacker_id,
                attacker_hex,
                target_hex,
                element,
                is_ranged,
                ..
            } => {
                sfx.push(if is_ranged {
                    SfxKind::AttackRanged
                } else {
                    SfxKind::AttackMelee
                });
                let start = hex_to_world(&session.layout, attacker_hex, 1.15);
                let end = hex_to_world(&session.layout, target_hex, 1.0);
                let dir = (end - start).normalize_or_zero();
                registry
                    .attack_lunges
                    .insert(attacker_id, (Vec3::new(dir.x, 0.0, dir.z) * 0.42, 0.16));

                if let Some(mat) = vfx_assets.projectile_mats.get(&element) {
                    commands.spawn((
                        Mesh3d(vfx_assets.projectile_mesh.clone()),
                        MeshMaterial3d(mat.clone()),
                        Transform::from_translation(start),
                        ProjectileVfx {
                            start,
                            end,
                            elapsed: 0.0,
                            duration: 0.22,
                        },
                    ));
                }
            }
            CombatEvent::SpellCast {
                caster_id,
                caster_hex,
                element,
                spell_name,
                ..
            } => {
                sfx.push(SfxKind::Spell);
                let pos = hex_to_world(&session.layout, caster_hex, 0.30);
                if let Some(mat) = vfx_assets.ring_mats.get(&element) {
                    commands.spawn((
                        Mesh3d(vfx_assets.ring_mesh.clone()),
                        MeshMaterial3d(mat.clone()),
                        Transform::from_translation(pos),
                        RingVfx {
                            elapsed: 0.0,
                            duration: 0.45,
                            max_scale: 3.4,
                        },
                    ));
                }
                let log_msg = {
                    let caster_name = session
                        .cached_snapshots
                        .iter()
                        .find(|s| s.runtime_id == caster_id)
                        .map(|s| session.unit_display_name(&s.unit_def_id))
                        .unwrap_or("Unit");
                    if session.language.is_cjk_names() {
                        format!("{caster_name}: [{spell_name}]")
                    } else {
                        format!(
                            "{caster_name} [{}]",
                            session.language.element_name(element)
                        )
                    }
                };
                session.push_log(log_msg);
            }
            CombatEvent::ChainLightning { targets, .. } => {
                let pts: Vec<Vec3> = targets
                    .iter()
                    .map(|(_, h)| hex_to_world(&session.layout, *h, 1.3))
                    .collect();
                for pair in pts.windows(2) {
                    gizmos.line(pair[0], pair[1], Color::srgb(0.65, 0.88, 1.0));
                }
            }
            CombatEvent::UnitFrozen { unit_id, .. } => {
                sfx.push(SfxKind::Freeze);
                session.push_log(format!("✦ Freeze #{unit_id}"));
            }
            CombatEvent::UnitRevived { unit_id, hex, .. } => {
                sfx.push(SfxKind::StarUp);
                let pos = hex_to_world(&session.layout, hex, 0.35);
                if let Some(mat) = vfx_assets.ring_mats.get(&Element::Fire) {
                    commands.spawn((
                        Mesh3d(vfx_assets.ring_mesh.clone()),
                        MeshMaterial3d(mat.clone()),
                        Transform::from_translation(pos),
                        RingVfx {
                            elapsed: 0.0,
                            duration: 0.55,
                            max_scale: 4.0,
                        },
                    ));
                }
                session.push_log(format!("★ Phoenix Rebirth #{unit_id}!"));
            }
            CombatEvent::LavaSpawned { .. } => {
                session.push_log("▲ Lava hex!".to_string());
            }
            _ => {}
        }
    }
}

pub fn animate_vfx(
    mut commands: Commands,
    time: Res<Time>,
    mut proj_q: Query<(Entity, &mut ProjectileVfx, &mut Transform)>,
    mut ring_q: Query<(Entity, &mut RingVfx, &mut Transform), Without<ProjectileVfx>>,
) {
    let dt = time.delta_secs();
    for (ent, mut p, mut tf) in &mut proj_q {
        p.elapsed += dt;
        let t = (p.elapsed / p.duration).clamp(0.0, 1.0);
        let arc = (t * std::f32::consts::PI).sin() * 0.72;
        tf.translation = p.start.lerp(p.end, t) + Vec3::Y * arc;
        if p.elapsed >= p.duration {
            commands.entity(ent).despawn();
        }
    }

    for (ent, mut r, mut tf) in &mut ring_q {
        r.elapsed += dt;
        let t = (r.elapsed / r.duration).clamp(0.0, 1.0);
        let s = 0.6 + t * r.max_scale;
        tf.scale = Vec3::new(s, 1.0, s);
        if r.elapsed >= r.duration {
            commands.entity(ent).despawn();
        }
    }
}
