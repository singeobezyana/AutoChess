use bevy::prelude::*;
use game_core::combat::Team;
use game_core::elements::Element;
use game_core::stats::PrimaryAttr;

use crate::theme::element_color;

#[derive(Component)]
pub struct UnitVisualRoot {
    pub team: Team,
}

#[derive(Component)]
pub struct HealthBarBillboard;

#[derive(Component)]
pub struct FloatingCrystal {
    pub base_y: f32,
    pub phase: f32,
}

#[derive(Component)]
pub struct HpBarFill {
    pub key: u32,
}

#[derive(Component)]
pub struct ManaBarFill {
    pub key: u32,
}

#[derive(Component)]
pub struct ShieldBarFill {
    pub key: u32,
}

pub struct PieceSpec {
    pub key: u32,
    pub team: Team,
    pub star: u8,
    pub element: Element,
    pub primary_attr: PrimaryAttr,
    pub attack_range: u32,
    pub pos: Vec3,
    pub hp_ratio: f32,
    pub mana_ratio: f32,
    pub shield_ratio: f32,
    pub alive: bool,
    pub has_aura: bool,
    pub in_wuxing_cycle: bool,
    pub stunned: bool,
    pub portrait: Option<Handle<Image>>,
}

pub fn star_scale(star: u8) -> f32 {
    match star {
        1 => 1.32,
        2 => 1.48,
        _ => 1.66,
    }
}

/// Forward facing rotation: Player faces UPWARD (-Z, 0 rad), Enemy faces DOWNWARD (+Z, PI rad).
pub fn default_facing(team: Team) -> Quat {
    match team {
        Team::Player => Quat::IDENTITY,
        Team::Enemy => Quat::from_rotation_y(std::f32::consts::PI),
    }
}

enum StrikerStyle {
    Melee,
    Ranged,
}

struct PiecePalette {
    body: Handle<StandardMaterial>,
    armor: Handle<StandardMaterial>,
    trim: Handle<StandardMaterial>,
    glow: Handle<StandardMaterial>,
    team: Handle<StandardMaterial>,
    plinth: Handle<StandardMaterial>,
    cape: Handle<StandardMaterial>,
}

fn spawn_part(
    p: &mut ChildBuilder,
    mesh: Handle<Mesh>,
    mat: &Handle<StandardMaterial>,
    tf: Transform,
) {
    p.spawn((Mesh3d(mesh), MeshMaterial3d(mat.clone()), tf));
}

fn spawn_mirrored_x(
    p: &mut ChildBuilder,
    mesh: &Handle<Mesh>,
    mat: &Handle<StandardMaterial>,
    offset_x: f32,
    y: f32,
    z: f32,
    rot_x: f32,
) {
    for sx in [-offset_x, offset_x] {
        p.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_xyz(sx, y, z).with_rotation(Quat::from_rotation_x(rot_x)),
        ));
    }
}

fn spawn_floating(
    p: &mut ChildBuilder,
    mesh: Handle<Mesh>,
    mat: &Handle<StandardMaterial>,
    tf: Transform,
    base_y: f32,
    phase: f32,
) {
    p.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(mat.clone()),
        tf,
        FloatingCrystal { base_y, phase },
    ));
}

fn build_piece_palette(
    materials: &mut Assets<StandardMaterial>,
    spec: &PieceSpec,
) -> PiecePalette {
    let elem_col = element_color(spec.element);
    let elem_lin = LinearRgba::from(elem_col);
    let team_col = match spec.team {
        Team::Player => Color::srgb(0.14, 0.82, 1.0),
        Team::Enemy => Color::srgb(1.0, 0.22, 0.28),
    };
    let star_col = match spec.star {
        1 => Color::srgb(0.92, 0.72, 0.36),
        2 => Color::srgb(0.90, 0.95, 1.0),
        _ => Color::srgb(1.0, 0.86, 0.16),
    };
    let armor_col = match spec.team {
        Team::Player => Color::srgb(0.24, 0.32, 0.44),
        Team::Enemy => Color::srgb(0.32, 0.18, 0.22),
    };
    let cape_col = match spec.team {
        Team::Player => Color::srgb(0.12, 0.46, 0.76),
        Team::Enemy => Color::srgb(0.68, 0.14, 0.20),
    };

    PiecePalette {
        body: materials.add(StandardMaterial {
            base_color: elem_col,
            metallic: if spec.element == Element::Metal { 0.76 } else { 0.26 },
            perceptual_roughness: 0.30,
            emissive: if spec.in_wuxing_cycle {
                LinearRgba::rgb(0.55, 0.18, 0.85)
            } else {
                elem_lin * 0.14
            },
            ..default()
        }),
        armor: materials.add(StandardMaterial {
            base_color: armor_col,
            metallic: 0.62,
            perceptual_roughness: 0.34,
            ..default()
        }),
        trim: materials.add(StandardMaterial {
            base_color: star_col,
            metallic: 0.88,
            perceptual_roughness: 0.16,
            emissive: LinearRgba::from(star_col) * 0.22,
            ..default()
        }),
        glow: materials.add(StandardMaterial {
            base_color: elem_col,
            emissive: elem_lin * 2.8,
            unlit: true,
            ..default()
        }),
        team: materials.add(StandardMaterial {
            base_color: team_col,
            emissive: LinearRgba::from(team_col) * 0.95,
            perceptual_roughness: 0.22,
            ..default()
        }),
        plinth: materials.add(StandardMaterial {
            base_color: Color::srgb(0.12, 0.15, 0.20),
            metallic: 0.50,
            perceptual_roughness: 0.48,
            ..default()
        }),
        cape: materials.add(StandardMaterial {
            base_color: cape_col,
            perceptual_roughness: 0.65,
            ..default()
        }),
    }
}

/// Build an articulated, heroic War3-style 3D champion facing forward (-Z for Player = UPWARD).
pub fn spawn_hero_piece(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    spec: &PieceSpec,
) -> Entity {
    let pal = build_piece_palette(materials, spec);

    let hp_color = match spec.team {
        Team::Player => Color::srgb(0.18, 0.96, 0.44),
        Team::Enemy => Color::srgb(1.0, 0.24, 0.26),
    };
    let hp_mat = materials.add(StandardMaterial {
        base_color: hp_color,
        unlit: true,
        ..default()
    });
    let mana_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.72, 1.0),
        unlit: true,
        ..default()
    });
    let shield_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.98, 1.0),
        unlit: true,
        ..default()
    });
    let bar_bg_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.05, 0.06, 0.09),
        unlit: true,
        ..default()
    });

    let portrait_mat = spec.portrait.as_ref().map(|img| {
        materials.add(StandardMaterial {
            base_color: Color::WHITE,
            base_color_texture: Some(img.clone()),
            unlit: true,
            ..default()
        })
    });

    commands
        .spawn((
            Transform::from_translation(spec.pos)
                .with_rotation(default_facing(spec.team))
                .with_scale(Vec3::splat(star_scale(spec.star))),
            Visibility::default(),
            UnitVisualRoot { team: spec.team },
        ))
        .with_children(|p| {
            spawn_base_and_stars(p, meshes, &pal, spec);
            spawn_articulated_legs(p, meshes, &pal);
            match spec.primary_attr {
                PrimaryAttr::Str => spawn_vanguard_hero(p, meshes, &pal),
                PrimaryAttr::Agi => {
                    let style = if spec.attack_range > 1 {
                        StrikerStyle::Ranged
                    } else {
                        StrikerStyle::Melee
                    };
                    spawn_striker_hero(p, meshes, &pal, style);
                }
                PrimaryAttr::Int => spawn_archon_hero(p, meshes, &pal, spec.key as f32),
            }
            spawn_health_billboard(
                p,
                meshes,
                spec.key,
                bar_bg_mat,
                hp_mat,
                shield_mat,
                mana_mat,
                portrait_mat,
            );
        })
        .id()
}

fn spawn_base_and_stars(
    p: &mut ChildBuilder,
    meshes: &mut Assets<Mesh>,
    pal: &PiecePalette,
    spec: &PieceSpec,
) {
    // Sleek low-profile hexagonal metal plinth
    let plinth_mesh = meshes.add(Extrusion::new(RegularPolygon::new(0.68, 6), 0.11));
    spawn_part(
        p,
        plinth_mesh,
        &pal.plinth,
        Transform::from_xyz(0.0, 0.055, 0.0)
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
    );
    // Crisp glowing team rim ring
    spawn_part(
        p,
        meshes.add(Torus::new(0.66, 0.036)),
        &pal.team,
        Transform::from_xyz(0.0, 0.11, 0.0),
    );
    // Forward attack chevron (-Z)
    spawn_part(
        p,
        meshes.add(Cone::new(0.11, 0.24)),
        &pal.team,
        Transform::from_xyz(0.0, 0.12, -0.72)
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
    );

    // 1 / 2 / 3 large Golden Star Diamonds along the front rim
    let star_count = spec.star.clamp(1, 3);
    for i in 0..star_count {
        let ox = (f32::from(i) - f32::from(star_count - 1) * 0.5) * 0.26;
        spawn_part(
            p,
            meshes.add(Cuboid::new(0.13, 0.13, 0.13)),
            &pal.trim,
            Transform::from_xyz(ox, 0.18, 0.56)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.78, 0.78, 0.0)),
        );
    }

    if spec.has_aura {
        spawn_part(
            p,
            meshes.add(Torus::new(0.80, 0.024)),
            &pal.glow,
            Transform::from_xyz(0.0, 0.04, 0.0),
        );
    }
    if spec.in_wuxing_cycle {
        spawn_part(
            p,
            meshes.add(Torus::new(0.72, 0.04)),
            &pal.glow,
            Transform::from_xyz(0.0, 1.02, 0.0).with_rotation(Quat::from_rotation_x(0.30)),
        );
    }
}

/// Wide heroic stance armored boots & legs (replaces bowling-pin cone).
fn spawn_articulated_legs(p: &mut ChildBuilder, meshes: &mut Assets<Mesh>, pal: &PiecePalette) {
    let boot = meshes.add(Cuboid::new(0.20, 0.14, 0.30));
    let leg = meshes.add(Cuboid::new(0.18, 0.42, 0.20));
    spawn_mirrored_x(p, &boot, &pal.trim, 0.19, 0.18, -0.04, 0.0);
    spawn_mirrored_x(p, &leg, &pal.armor, 0.19, 0.44, 0.0, 0.0);
    // Armored waist belt
    spawn_part(
        p,
        meshes.add(Cuboid::new(0.56, 0.14, 0.34)),
        &pal.trim,
        Transform::from_xyz(0.0, 0.66, 0.0),
    );
}

fn spawn_hero_head(p: &mut ChildBuilder, meshes: &mut Assets<Mesh>, pal: &PiecePalette, y: f32) {
    // Sculpted helmet/head + bright dual eyes facing forward (-Z)
    spawn_part(
        p,
        meshes.add(Cuboid::new(0.42, 0.40, 0.40)),
        &pal.armor,
        Transform::from_xyz(0.0, y, 0.0),
    );
    let eye = meshes.add(Cuboid::new(0.10, 0.06, 0.06));
    spawn_mirrored_x(p, &eye, &pal.glow, 0.10, y + 0.03, -0.21, 0.0);
}

/// STR Vanguard: Heavy horned/crested War3 knight with armored pauldrons, cape, kite shield, and warhammer.
fn spawn_vanguard_hero(p: &mut ChildBuilder, meshes: &mut Assets<Mesh>, pal: &PiecePalette) {
    // Broad armored chest + elemental core + heroic team cape
    spawn_part(
        p,
        meshes.add(Cuboid::new(0.68, 0.60, 0.42)),
        &pal.body,
        Transform::from_xyz(0.0, 1.02, 0.0),
    );
    spawn_part(
        p,
        meshes.add(Cuboid::new(0.28, 0.28, 0.08)),
        &pal.glow,
        Transform::from_xyz(0.0, 1.06, -0.22),
    );
    spawn_part(
        p,
        meshes.add(Cuboid::new(0.56, 0.78, 0.08)),
        &pal.cape,
        Transform::from_xyz(0.0, 0.86, 0.28).with_rotation(Quat::from_rotation_x(0.22)),
    );

    // Oversized beveled shoulder pauldrons & armored arms
    let pauldron = meshes.add(Cuboid::new(0.32, 0.30, 0.38));
    let arm = meshes.add(Cuboid::new(0.18, 0.42, 0.18));
    spawn_mirrored_x(p, &pauldron, &pal.trim, 0.46, 1.24, 0.0, 0.0);
    spawn_mirrored_x(p, &arm, &pal.armor, 0.46, 0.94, -0.10, -0.35);

    // Horned Mountain-King / Paladin helm
    spawn_hero_head(p, meshes, pal, 1.54);
    spawn_part(
        p,
        meshes.add(Cone::new(0.08, 0.34)),
        &pal.trim,
        Transform::from_xyz(-0.26, 1.72, -0.02).with_rotation(Quat::from_rotation_z(0.65)),
    );
    spawn_part(
        p,
        meshes.add(Cone::new(0.08, 0.34)),
        &pal.trim,
        Transform::from_xyz(0.26, 1.72, -0.02).with_rotation(Quat::from_rotation_z(-0.65)),
    );

    // Forward-left Tower Kite Shield
    spawn_part(
        p,
        meshes.add(Cuboid::new(0.46, 0.82, 0.10)),
        &pal.trim,
        Transform::from_xyz(-0.54, 0.94, -0.34).with_rotation(Quat::from_rotation_y(0.32)),
    );
    spawn_part(
        p,
        meshes.add(Cuboid::new(0.28, 0.54, 0.12)),
        &pal.body,
        Transform::from_xyz(-0.54, 0.94, -0.35).with_rotation(Quat::from_rotation_y(0.32)),
    );

    // Forward-right War3 Heavy Battlehammer / Greatsword
    spawn_part(
        p,
        meshes.add(Cylinder::new(0.05, 1.05)),
        &pal.armor,
        Transform::from_xyz(0.54, 1.12, -0.28).with_rotation(Quat::from_rotation_x(-0.40)),
    );
    spawn_part(
        p,
        meshes.add(Cuboid::new(0.26, 0.44, 0.26)),
        &pal.glow,
        Transform::from_xyz(0.54, 1.56, -0.46).with_rotation(Quat::from_rotation_x(-0.40)),
    );
}

/// AGI Striker/Ranger: Sleek War3 Blademaster (banner + twin katanas) or Ranger (hood + energy longbow).
fn spawn_striker_hero(
    p: &mut ChildBuilder,
    meshes: &mut Assets<Mesh>,
    pal: &PiecePalette,
    style: StrikerStyle,
) {
    // Sleek agile torso + scarf cape
    spawn_part(
        p,
        meshes.add(Cuboid::new(0.54, 0.56, 0.34)),
        &pal.body,
        Transform::from_xyz(0.0, 1.00, 0.0),
    );
    let shoulder = meshes.add(Cuboid::new(0.26, 0.16, 0.28));
    let arm = meshes.add(Cuboid::new(0.15, 0.40, 0.15));
    spawn_mirrored_x(p, &shoulder, &pal.trim, 0.38, 1.22, 0.0, 0.0);
    spawn_mirrored_x(p, &arm, &pal.armor, 0.38, 0.94, -0.14, -0.52);

    spawn_hero_head(p, meshes, pal, 1.50);

    match style {
        StrikerStyle::Ranged => {
            // Ranger pointed hood + quiver on back
            spawn_part(
                p,
                meshes.add(Cone::new(0.32, 0.38)),
                &pal.cape,
                Transform::from_xyz(0.0, 1.76, 0.06).with_rotation(Quat::from_rotation_x(0.28)),
            );
            spawn_part(
                p,
                meshes.add(Cylinder::new(0.10, 0.56)),
                &pal.trim,
                Transform::from_xyz(0.16, 1.12, 0.26).with_rotation(Quat::from_rotation_z(-0.28)),
            );
            // Forward-held Energy Recurve Bow + glowing drawn arrow
            spawn_part(
                p,
                meshes.add(Torus::new(0.48, 0.05)),
                &pal.trim,
                Transform::from_xyz(-0.36, 1.06, -0.44).with_rotation(Quat::from_euler(
                    EulerRot::XYZ,
                    0.0,
                    0.35,
                    std::f32::consts::FRAC_PI_2,
                )),
            );
            spawn_part(
                p,
                meshes.add(Cylinder::new(0.035, 0.88)),
                &pal.glow,
                Transform::from_xyz(-0.18, 1.06, -0.52)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            );
        }
        StrikerStyle::Melee => {
            // Classic War3 Blademaster back battle banner + twin glowing katanas
            spawn_part(
                p,
                meshes.add(Cylinder::new(0.03, 1.15)),
                &pal.trim,
                Transform::from_xyz(0.0, 1.48, 0.28),
            );
            spawn_part(
                p,
                meshes.add(Cuboid::new(0.42, 0.54, 0.04)),
                &pal.cape,
                Transform::from_xyz(0.0, 1.82, 0.30),
            );
            spawn_part(
                p,
                meshes.add(Cuboid::new(0.07, 1.02, 0.14)),
                &pal.glow,
                Transform::from_xyz(-0.44, 1.04, -0.42)
                    .with_rotation(Quat::from_euler(EulerRot::XYZ, -0.88, 0.22, 0.18)),
            );
            spawn_part(
                p,
                meshes.add(Cuboid::new(0.07, 1.02, 0.14)),
                &pal.glow,
                Transform::from_xyz(0.44, 1.04, -0.42)
                    .with_rotation(Quat::from_euler(EulerRot::XYZ, -0.88, -0.22, -0.18)),
            );
        }
    }
}

/// INT Archon/Mage: Flared archmage mantle, flowing cape, floating halo crown, dual shoulder orbs, and crystal staff.
fn spawn_archon_hero(
    p: &mut ChildBuilder,
    meshes: &mut Assets<Mesh>,
    pal: &PiecePalette,
    phase: f32,
) {
    // Layered archmage robe skirt + armored tunic + high collar + cape
    spawn_part(
        p,
        meshes.add(Cylinder::new(0.36, 0.58)),
        &pal.body,
        Transform::from_xyz(0.0, 0.98, 0.0),
    );
    spawn_part(
        p,
        meshes.add(Cuboid::new(0.58, 0.84, 0.08)),
        &pal.cape,
        Transform::from_xyz(0.0, 0.88, 0.26).with_rotation(Quat::from_rotation_x(0.18)),
    );
    spawn_part(
        p,
        meshes.add(Torus::new(0.36, 0.075)),
        &pal.trim,
        Transform::from_xyz(0.0, 1.28, 0.04).with_rotation(Quat::from_rotation_x(-0.24)),
    );

    spawn_hero_head(p, meshes, pal, 1.52);

    // Floating arcane halo crown above head
    spawn_floating(
        p,
        meshes.add(Torus::new(0.30, 0.04)),
        &pal.trim,
        Transform::from_xyz(0.0, 1.90, 0.0),
        1.90,
        phase,
    );

    // Twin floating elemental shoulder runes
    for (idx, sx) in [-0.52_f32, 0.52_f32].iter().enumerate() {
        spawn_floating(
            p,
            meshes.add(Sphere::new(0.13)),
            &pal.glow,
            Transform::from_xyz(*sx, 1.48, 0.0),
            1.48,
            phase + (idx as f32) * 1.8,
        );
    }

    // Tall ornate wizard staff held forward-right with glowing spinning elemental crystal
    spawn_part(
        p,
        meshes.add(Cylinder::new(0.048, 1.72)),
        &pal.trim,
        Transform::from_xyz(0.52, 1.06, -0.32).with_rotation(Quat::from_rotation_x(-0.18)),
    );
    spawn_floating(
        p,
        meshes.add(Cuboid::new(0.28, 0.28, 0.28)),
        &pal.glow,
        Transform::from_xyz(0.52, 2.02, -0.48)
            .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.78, 0.78, 0.0)),
        2.02,
        phase + 0.9,
    );
}

#[allow(clippy::too_many_arguments, reason = "Internal helper grouping bar material handles for one billboard entity")]
fn spawn_health_billboard(
    p: &mut ChildBuilder,
    meshes: &mut Assets<Mesh>,
    key: u32,
    bar_bg_mat: Handle<StandardMaterial>,
    hp_mat: Handle<StandardMaterial>,
    shield_mat: Handle<StandardMaterial>,
    mana_mat: Handle<StandardMaterial>,
    portrait_mat: Option<Handle<StandardMaterial>>,
) {
    let bar_y = 2.46;
    p.spawn((
        Transform::from_xyz(0.0, bar_y, 0.0),
        Visibility::default(),
        HealthBarBillboard,
    ))
    .with_children(|bar| {
        if let Some(pmat) = portrait_mat {
            bar.spawn((
                Mesh3d(meshes.add(Rectangle::new(0.46, 0.46))),
                MeshMaterial3d(pmat),
                Transform::from_xyz(-0.96, 0.0, 0.02),
            ));
        }
        bar.spawn((
            Mesh3d(meshes.add(Cuboid::new(1.38, 0.27, 0.04))),
            MeshMaterial3d(bar_bg_mat),
            Transform::IDENTITY,
        ));
        bar.spawn((
            Mesh3d(meshes.add(Cuboid::new(1.30, 0.12, 0.06))),
            MeshMaterial3d(hp_mat),
            Transform::from_xyz(0.0, 0.05, 0.015),
            HpBarFill { key },
        ));
        bar.spawn((
            Mesh3d(meshes.add(Cuboid::new(1.30, 0.05, 0.07))),
            MeshMaterial3d(shield_mat),
            Transform::from_xyz(0.0, 0.115, 0.022).with_scale(Vec3::new(0.001, 1.0, 1.0)),
            ShieldBarFill { key },
        ));
        bar.spawn((
            Mesh3d(meshes.add(Cuboid::new(1.30, 0.07, 0.06))),
            MeshMaterial3d(mana_mat),
            Transform::from_xyz(0.0, -0.06, 0.015).with_scale(Vec3::new(0.001, 1.0, 1.0)),
            ManaBarFill { key },
        ));
    });
}
