use bevy::input::mouse::{MouseMotion, MouseWheel};
use bevy::prelude::*;
use game_core::board::{all_board_hexes, is_player_deploy_hex, is_valid_board_hex};
use game_core::economy::UnitLocation;
use hexx::Hex;

use crate::audio::{SfxKind, SfxQueue};

use crate::state::{GamePhase, GameSession, InspectedTarget};
use crate::theme::{element_color, hex_to_world, world_to_hex, ThemeId, HEX_RADIUS};

#[derive(Component)]
pub struct HexTile {
    pub hex: Hex,
    pub is_player_side: bool,
}

#[derive(Component)]
pub struct OrbitCamera {
    pub focus: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
}

#[derive(Component)]
pub struct SunLight;

#[derive(Component)]
pub struct SelectionRing;

#[derive(Resource)]
pub struct BoardMaterials {
    pub pedestal: Handle<StandardMaterial>,
    pub player_tile: Handle<StandardMaterial>,
    pub enemy_tile: Handle<StandardMaterial>,
    pub hover_tile: Handle<StandardMaterial>,
    pub selected_tile: Handle<StandardMaterial>,
    pub drop_target_tile: Handle<StandardMaterial>,
    pub equip_target_tile: Handle<StandardMaterial>,
    pub lava_tile: Handle<StandardMaterial>,
}

fn spawn_arena_prop(
    commands: &mut Commands,
    mesh: &Handle<Mesh>,
    mat: &Handle<StandardMaterial>,
    tf: Transform,
) {
    commands.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(mat.clone()), tf));
}

pub fn setup_3d_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    session: Res<GameSession>,
) {
    let pal = session.theme.palette();

    let orbit = OrbitCamera {
        focus: Vec3::new(0.0, 0.35, 0.85),
        yaw: 0.0,
        pitch: 0.72,
        distance: 14.8,
    };
    let cam_pos = compute_camera_pos(&orbit);
    commands.spawn((
        Camera3d::default(),
        Transform::from_translation(cam_pos).looking_at(orbit.focus, Vec3::Y),
        orbit,
    ));

    // Warm key sun light + cool rim backlight for crisp 3D hero silhouettes
    commands.spawn((
        DirectionalLight {
            illuminance: pal.sun_illuminance,
            shadows_enabled: true,
            color: pal.sun_color,
            ..default()
        },
        Transform::from_xyz(9.0, 18.0, 12.0).looking_at(Vec3::ZERO, Vec3::Y),
        SunLight,
    ));
    commands.spawn((
        DirectionalLight {
            illuminance: 4_800.0,
            shadows_enabled: false,
            color: Color::srgb(0.65, 0.82, 1.0),
            ..default()
        },
        Transform::from_xyz(-8.0, 10.0, -14.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.insert_resource(AmbientLight {
        color: pal.ambient_color,
        brightness: pal.ambient_brightness,
    });

    let pedestal = materials.add(StandardMaterial {
        base_color: pal.pedestal_color,
        perceptual_roughness: 0.88,
        ..default()
    });

    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(52.0, 52.0))),
        MeshMaterial3d(pedestal.clone()),
        Transform::from_xyz(0.0, -0.34, 0.0),
    ));

    // Sculpted Temple Arena Platform + Gold Border Trim + 4 Corner Elemental Braziers
    let frame_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.12, 0.17),
        metallic: 0.55,
        perceptual_roughness: 0.42,
        ..default()
    });
    let trim_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.62, 0.30),
        metallic: 0.82,
        perceptual_roughness: 0.25,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(18.6, 0.26, 13.8))),
        MeshMaterial3d(frame_mat),
        Transform::from_xyz(0.0, -0.23, 0.0),
    ));
    let long_rail = meshes.add(Cuboid::new(18.8, 0.10, 0.18));
    let side_rail = meshes.add(Cuboid::new(0.18, 0.10, 13.8));
    for sz in [-6.9, 6.9] {
        spawn_arena_prop(&mut commands, &long_rail, &trim_mat, Transform::from_xyz(0.0, -0.06, sz));
    }
    for sx in [-9.3, 9.3] {
        spawn_arena_prop(&mut commands, &side_rail, &trim_mat, Transform::from_xyz(sx, -0.06, 0.0));
    }

    // 4 Corner Elemental Pillars with glowing crystals framing the battlefield
    let pillar_mesh = meshes.add(Cylinder::new(0.36, 1.55));
    let flame_mesh = meshes.add(Cuboid::new(0.36, 0.36, 0.36));
    let corners = [
        (-9.1, -6.7, game_core::elements::Element::Fire),
        (9.1, -6.7, game_core::elements::Element::Metal),
        (-9.1, 6.7, game_core::elements::Element::Water),
        (9.1, 6.7, game_core::elements::Element::Wood),
    ];
    for (cx, cz, elem) in corners {
        let c = element_color(elem);
        let flame_mat = materials.add(StandardMaterial {
            base_color: c,
            emissive: LinearRgba::from(c) * 2.5,
            unlit: true,
            ..default()
        });
        spawn_arena_prop(&mut commands, &pillar_mesh, &trim_mat, Transform::from_xyz(cx, 0.56, cz));
        spawn_arena_prop(
            &mut commands,
            &flame_mesh,
            &flame_mat,
            Transform::from_xyz(cx, 1.58, cz)
                .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.78, 0.78, 0.0)),
        );
    }

    // Glowing Center Frontline Divider (z = 0.0): Enemy TOP (-Z) vs Player BOTTOM (+Z)
    let divider_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.88, 1.0),
        emissive: LinearRgba::rgb(0.35, 1.1, 1.6),
        unlit: true,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(17.4, 0.04, 0.09))),
        MeshMaterial3d(divider_mat),
        Transform::from_xyz(0.0, 0.04, 0.0),
    ));

    let board_mats = BoardMaterials {
        pedestal,
        player_tile: materials.add(StandardMaterial {
            base_color: pal.player_tile,
            perceptual_roughness: 0.60,
            metallic: 0.16,
            ..default()
        }),
        enemy_tile: materials.add(StandardMaterial {
            base_color: pal.enemy_tile,
            perceptual_roughness: 0.60,
            metallic: 0.16,
            ..default()
        }),
        hover_tile: materials.add(StandardMaterial {
            base_color: pal.hover_tile,
            emissive: LinearRgba::rgb(0.18, 0.36, 0.24),
            perceptual_roughness: 0.35,
            ..default()
        }),
        selected_tile: materials.add(StandardMaterial {
            base_color: pal.selected_tile,
            emissive: LinearRgba::rgb(0.52, 0.38, 0.06),
            perceptual_roughness: 0.26,
            ..default()
        }),
        drop_target_tile: materials.add(StandardMaterial {
            base_color: Color::srgb(0.20, 0.72, 0.44),
            emissive: LinearRgba::rgb(0.10, 0.38, 0.20),
            perceptual_roughness: 0.38,
            ..default()
        }),
        equip_target_tile: materials.add(StandardMaterial {
            base_color: Color::srgb(0.92, 0.68, 0.18),
            emissive: LinearRgba::rgb(0.42, 0.28, 0.04),
            perceptual_roughness: 0.30,
            ..default()
        }),
        lava_tile: materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.28, 0.06),
            emissive: LinearRgba::rgb(1.4, 0.35, 0.04),
            perceptual_roughness: 0.4,
            ..default()
        }),
    };

    let hex_mesh = meshes.add(Extrusion::new(RegularPolygon::new(HEX_RADIUS * 0.94, 6), 0.22));
    let flat_rot = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);

    for hex in all_board_hexes() {
        let is_player = is_player_deploy_hex(hex);
        let pos = hex_to_world(&session.layout, hex, -0.11);
        let mat = if is_player {
            &board_mats.player_tile
        } else {
            &board_mats.enemy_tile
        };
        commands.spawn((
            Mesh3d(hex_mesh.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_translation(pos).with_rotation(flat_rot),
            HexTile {
                hex,
                is_player_side: is_player,
            },
        ));
    }

    // Floating rotating 3D selection ring placed under the currently selected board unit
    let ring_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.86, 0.24),
        emissive: LinearRgba::rgb(1.6, 1.2, 0.18),
        unlit: true,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Torus::new(0.94, 0.065))),
        MeshMaterial3d(ring_mat),
        Transform::from_xyz(0.0, 0.20, 0.0),
        Visibility::Hidden,
        SelectionRing,
    ));

    commands.insert_resource(board_mats);
}

/// Live-update 3D lighting, background clear color, pedestal, and hex materials when theme changes.
pub fn sync_scene_theme(
    session: Res<GameSession>,
    mut last_theme: Local<Option<ThemeId>>,
    mut clear_color: ResMut<ClearColor>,
    mut ambient: ResMut<AmbientLight>,
    mut sun_q: Query<&mut DirectionalLight, With<SunLight>>,
    mats: Res<BoardMaterials>,
    mut std_mats: ResMut<Assets<StandardMaterial>>,
) {
    if *last_theme == Some(session.theme) {
        return;
    }
    *last_theme = Some(session.theme);

    let pal = session.theme.palette();
    clear_color.0 = pal.clear_color;
    ambient.color = pal.ambient_color;
    ambient.brightness = pal.ambient_brightness;

    if let Ok(mut sun) = sun_q.get_single_mut() {
        sun.color = pal.sun_color;
        sun.illuminance = pal.sun_illuminance;
    }
    if let Some(m) = std_mats.get_mut(&mats.pedestal) {
        m.base_color = pal.pedestal_color;
    }
    if let Some(m) = std_mats.get_mut(&mats.player_tile) {
        m.base_color = pal.player_tile;
    }
    if let Some(m) = std_mats.get_mut(&mats.enemy_tile) {
        m.base_color = pal.enemy_tile;
    }
    if let Some(m) = std_mats.get_mut(&mats.hover_tile) {
        m.base_color = pal.hover_tile;
    }
    if let Some(m) = std_mats.get_mut(&mats.selected_tile) {
        m.base_color = pal.selected_tile;
    }
}

fn compute_camera_pos(o: &OrbitCamera) -> Vec3 {
    let x = o.distance * o.pitch.cos() * o.yaw.sin();
    let y = o.distance * o.pitch.sin();
    let z = o.distance * o.pitch.cos() * o.yaw.cos();
    o.focus + Vec3::new(x, y, z)
}

pub fn orbit_camera_control(
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut motion_evr: EventReader<MouseMotion>,
    mut wheel_evr: EventReader<MouseWheel>,
    time: Res<Time>,
    mut query: Query<(&mut OrbitCamera, &mut Transform)>,
) {
    let Ok((mut orbit, mut transform)) = query.get_single_mut() else {
        return;
    };

    if mouse_buttons.pressed(MouseButton::Right) {
        for ev in motion_evr.read() {
            orbit.yaw -= ev.delta.x * 0.006;
            orbit.pitch = (orbit.pitch + ev.delta.y * 0.005).clamp(0.35, 1.38);
        }
    } else {
        motion_evr.clear();
    }

    for ev in wheel_evr.read() {
        orbit.distance = (orbit.distance - ev.y * 0.9).clamp(8.0, 26.0);
    }

    let dt = time.delta_secs();
    let pan_speed = 8.0 * dt;
    let mut pan = Vec3::ZERO;
    if keys.pressed(KeyCode::KeyW) {
        pan.z -= pan_speed;
    }
    if keys.pressed(KeyCode::KeyS) {
        pan.z += pan_speed;
    }
    if keys.pressed(KeyCode::KeyA) {
        pan.x -= pan_speed;
    }
    if keys.pressed(KeyCode::KeyD) {
        pan.x += pan_speed;
    }
    orbit.focus.x = (orbit.focus.x + pan.x).clamp(-6.0, 6.0);
    orbit.focus.z = (orbit.focus.z + pan.z).clamp(-6.0, 6.0);

    transform.translation = compute_camera_pos(&orbit);
    transform.look_at(orbit.focus, Vec3::Y);
}

/// Raycast mouse cursor onto y=0 board plane to hover, deploy, swap, equip, or inspect enemies.
pub fn hex_board_interaction(
    windows: Query<&Window>,
    camera_q: Query<(&Camera, &GlobalTransform), With<OrbitCamera>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    ui_interactions: Query<&Interaction, With<Button>>,
    mut session: ResMut<GameSession>,
    mut sfx: ResMut<SfxQueue>,
) {
    if session.is_modal_open() {
        session.hovered_hex = None;
        return;
    }

    let hovering_ui = ui_interactions
        .iter()
        .any(|i| matches!(i, Interaction::Hovered | Interaction::Pressed));

    let Ok(window) = windows.get_single() else {
        return;
    };
    let Ok((camera, cam_transform)) = camera_q.get_single() else {
        return;
    };

    let Some(cursor_pos) = window.cursor_position() else {
        session.hovered_hex = None;
        return;
    };

    if hovering_ui {
        session.hovered_hex = None;
        return;
    }

    let Ok(ray) = camera.viewport_to_world(cam_transform, cursor_pos) else {
        return;
    };

    if ray.direction.y.abs() < 1e-4 {
        return;
    }
    let t = -ray.origin.y / ray.direction.y;
    if t <= 0.0 {
        session.hovered_hex = None;
        return;
    }
    let hit = ray.origin + *ray.direction * t;
    let hex = world_to_hex(&session.layout, hit);

    session.hovered_hex = is_valid_board_hex(hex).then_some(hex);

    if session.phase != GamePhase::Prep || !mouse_buttons.just_pressed(MouseButton::Left) {
        return;
    }

    let Some(clicked_hex) = session.hovered_hex else {
        return;
    };

    // Clicking enemy side inspects the enemy wave preview unit!
    if !is_player_deploy_hex(clicked_hex) {
        if let Some(enemy) = session
            .current_enemy_placements()
            .into_iter()
            .find(|p| p.hex == clicked_hex)
        {
            session.selected_unit = None;
            session.selected_bag_item = None;
            session.inspected = Some(InspectedTarget::EnemyPreview(enemy));
        }
        return;
    }

    // Equip selected item onto clicked player unit
    if let Some(bag_idx) = session.selected_bag_item {
        if session.player.board.iter().any(|(h, _)| *h == clicked_hex) {
            match session
                .player
                .equip_item(bag_idx, UnitLocation::Board(clicked_hex))
            {
                Ok(item) => {
                    let name = session.item_display_name(item).to_string();
                    session.status_banner = session.language.msg_equipped(&name);
                    session.push_log(format!("+ {name}"));
                    session.selected_bag_item = None;
                    session.inspected = Some(InspectedTarget::Owned(UnitLocation::Board(clicked_hex)));
                    sfx.push(SfxKind::Craft);
                }
                Err(e) => {
                    session.status_banner = e.to_string();
                }
            }
            return;
        }
    }

    // Move / swap / select player unit
    if let Some(from_loc) = session.selected_unit {
        let to_loc = UnitLocation::Board(clicked_hex);
        if from_loc == to_loc {
            session.selected_unit = None;
            session.status_banner.clear();
        } else {
            match session.player.move_unit(from_loc, to_loc) {
                Ok(()) => {
                    session.selected_unit = None;
                    session.inspected = Some(InspectedTarget::Owned(to_loc));
                    session.status_banner.clear();
                    sfx.push(SfxKind::Deploy);
                }
                Err(e) => {
                    session.status_banner = e.to_string();
                }
            }
        }
    } else if session.player.board.iter().any(|(h, _)| *h == clicked_hex) {
        let loc = UnitLocation::Board(clicked_hex);
        session.selected_unit = Some(loc);
        session.inspected = Some(InspectedTarget::Owned(loc));
        session.status_banner.clear();
    }
}

/// Update hex tile materials for hover, selection, valid drop targets, equippable units, and Lava hazards.
pub fn update_hex_tile_materials(
    time: Res<Time>,
    session: Res<GameSession>,
    mats: Res<BoardMaterials>,
    mut tiles: Query<(&HexTile, &mut MeshMaterial3d<StandardMaterial>)>,
    mut ring_q: Query<(&mut Transform, &mut Visibility), With<SelectionRing>>,
) {
    let selected_hex = match session.selected_unit {
        Some(UnitLocation::Board(h)) => Some(h),
        _ => None,
    };
    let unit_selected = session.phase == GamePhase::Prep && session.selected_unit.is_some();
    let item_selected = session.phase == GamePhase::Prep && session.selected_bag_item.is_some();
    let has_board_cap = session.player.board.len() < session.player.max_board_units();
    let moving_from_board = matches!(session.selected_unit, Some(UnitLocation::Board(_)));

    for (tile, mut mat) in &mut tiles {
        let is_lava = session
            .simulation
            .as_ref()
            .is_some_and(|sim| sim.lava_tiles.iter().any(|l| l.hex == tile.hex));
        let has_player_unit = tile.is_player_side
            && session.player.board.iter().any(|(h, _)| *h == tile.hex);

        let target_mat = if is_lava {
            &mats.lava_tile
        } else if selected_hex == Some(tile.hex) {
            &mats.selected_tile
        } else if session.hovered_hex == Some(tile.hex)
            && tile.is_player_side
            && session.phase == GamePhase::Prep
        {
            &mats.hover_tile
        } else if item_selected && has_player_unit {
            &mats.equip_target_tile
        } else if unit_selected
            && tile.is_player_side
            && (has_player_unit || has_board_cap || moving_from_board)
        {
            &mats.drop_target_tile
        } else if tile.is_player_side {
            &mats.player_tile
        } else {
            &mats.enemy_tile
        };
        mat.0 = target_mat.clone();
    }

    // Animate 3D SelectionRing under selected board unit
    if let Ok((mut tf, mut vis)) = ring_q.get_single_mut() {
        if let Some(hex) = selected_hex.filter(|_| session.phase == GamePhase::Prep) {
            let bob = (time.elapsed_secs() * 4.0).sin() * 0.04;
            tf.translation = hex_to_world(&session.layout, hex, 0.18 + bob);
            tf.rotation = Quat::from_rotation_y(time.elapsed_secs() * 2.0);
            *vis = Visibility::Visible;
        } else {
            *vis = Visibility::Hidden;
        }
    }
}

/// Draw glowing 3D Five-Element Generation Link beams and upward attack-direction chevrons.
pub fn draw_formation_gizmos(session: Res<GameSession>, mut gizmos: Gizmos) {
    if session.phase == GamePhase::Prep {
        // Subtle upward attack-direction arrows along the frontline (Player bottom -> Enemy top)
        let arrow_col = Color::srgba(0.28, 0.85, 1.0, 0.65);
        for x in [-4.5_f32, 0.0, 4.5] {
            gizmos.arrow(
                Vec3::new(x, 0.08, 0.62),
                Vec3::new(x, 0.08, -0.58),
                arrow_col,
            );
        }
    }

    let formation = match session.phase {
        GamePhase::Prep => session.player.compute_board_formation(&session.config),
        GamePhase::Combat => session
            .simulation
            .as_ref()
            .map(|s| s.player_formation.clone())
            .unwrap_or_default(),
        _ => return,
    };

    let cycle_active = formation.is_wuxing_cycle_active();
    for link in &formation.links {
        let a = hex_to_world(&session.layout, link.source_hex, 0.16);
        let b = hex_to_world(&session.layout, link.target_hex, 0.16);
        let color = if cycle_active {
            Color::srgb(0.95, 0.50, 1.0)
        } else {
            element_color(link.source_elem)
        };
        gizmos.arrow(a, b, color);
        gizmos.line(a + Vec3::Y * 0.04, b + Vec3::Y * 0.04, color);
    }
}
