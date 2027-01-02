use avian3d::prelude::{Collider, RigidBody};
use bevy::{audio::{AudioPlayer, PlaybackSettings}, light::CascadeShadowConfigBuilder, prelude::*};

use super::components::{
    Apple, ChallengeKind, CourseChunk, CourseRuntime, GameEntity, GameProgress, GameSettings,
    GoldenApple, Hazard, PowerUp, PowerUpKind, Skater, WindmillRotor,
};
use super::network::{push_world_event, CoopSession, PendingWorldEvents, SessionRole};

const CHUNK_LENGTH: f32 = 48.0;
const ROAD_WIDTH: f32 = 8.0;
const KEEP_AHEAD: f32 = 144.0;
const KEEP_BEHIND: f32 = 96.0;

#[derive(Resource)]
pub struct CourseAssets {
    ground_mesh: Handle<Mesh>,
    road_mesh: Handle<Mesh>,
    edge_mesh: Handle<Mesh>,
    dash_mesh: Handle<Mesh>,
    hill_mesh: Handle<Mesh>,
    trunk_mesh: Handle<Mesh>,
    branch_mesh: Handle<Mesh>,
    bark_band_mesh: Handle<Mesh>,
    root_mesh: Handle<Mesh>,
    canopy_mesh: Handle<Mesh>,
    bush_mesh: Handle<Mesh>,
    grass_blade_mesh: Handle<Mesh>,
    flower_stem_mesh: Handle<Mesh>,
    flower_petal_mesh: Handle<Mesh>,
    apple_mesh: Handle<Mesh>,
    stem_mesh: Handle<Mesh>,
    leaf_mesh: Handle<Mesh>,
    golden_apple_material: Handle<StandardMaterial>,
    stone_mesh: Handle<Mesh>,
    stone_material: Handle<StandardMaterial>,
    mushroom_stem_mesh: Handle<Mesh>,
    mushroom_cap_mesh: Handle<Mesh>,
    mushroom_cap_material: Handle<StandardMaterial>,
    cloud_mesh: Handle<Mesh>,
    crate_mesh: Handle<Mesh>,
    fence_post_mesh: Handle<Mesh>,
    fence_rail_mesh: Handle<Mesh>,
    barn_wall_mesh: Handle<Mesh>,
    barn_door_mesh: Handle<Mesh>,
    barn_roof_panel_mesh: Handle<Mesh>,
    barn_ridge_mesh: Handle<Mesh>,
    barn_window_mesh: Handle<Mesh>,
    barn_window_trim_mesh: Handle<Mesh>,
    barn_window_material: Handle<StandardMaterial>,
    windmill_tower_mesh: Handle<Mesh>,
    windmill_blade_mesh: Handle<Mesh>,
    windmill_band_mesh: Handle<Mesh>,
    windmill_cap_mesh: Handle<Mesh>,
    sign_post_mesh: Handle<Mesh>,
    sign_board_mesh: Handle<Mesh>,
    sign_icon_mesh: Handle<Mesh>,
    powerup_mesh: Handle<Mesh>,
    ground: Handle<StandardMaterial>,
    road: Handle<StandardMaterial>,
    road_edge: Handle<StandardMaterial>,
    dash: Handle<StandardMaterial>,
    bark: Handle<StandardMaterial>,
    foliage: Handle<StandardMaterial>,
    foliage_light: Handle<StandardMaterial>,
    foliage_autumn: Handle<StandardMaterial>,
    foliage_autumn_light: Handle<StandardMaterial>,
    foliage_bloom: Handle<StandardMaterial>,
    ground_autumn: Handle<StandardMaterial>,
    ground_sunlit: Handle<StandardMaterial>,
    road_stone: Handle<StandardMaterial>,
    apple_red: Handle<StandardMaterial>,
    apple_green: Handle<StandardMaterial>,
    leaf: Handle<StandardMaterial>,
    flower_yellow: Handle<StandardMaterial>,
    flower_white: Handle<StandardMaterial>,
    cloud: Handle<StandardMaterial>,
    crate_wood: Handle<StandardMaterial>,
    crate_trim: Handle<StandardMaterial>,
    barn_red: Handle<StandardMaterial>,
    barn_roof: Handle<StandardMaterial>,
    windmill_cream: Handle<StandardMaterial>,
    powerup_shield: Handle<StandardMaterial>,
    powerup_magnet: Handle<StandardMaterial>,
    powerup_boost: Handle<StandardMaterial>,
}

pub fn setup_level(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut progress: ResMut<GameProgress>,
    mut runtime: ResMut<CourseRuntime>,
    settings: Res<GameSettings>,
) {
    progress.begin_run();
    runtime.next_chunk_index = 3;
    runtime.world_offset = 0.0;
    runtime.world_chunk_offset = 0;

    let assets = CourseAssets {
        ground_mesh: meshes.add(Cuboid::new(CHUNK_LENGTH, 0.48, 42.0)),
        road_mesh: meshes.add(Cuboid::new(CHUNK_LENGTH, 0.04, ROAD_WIDTH)),
        edge_mesh: meshes.add(Cuboid::new(CHUNK_LENGTH, 0.04, 0.16)),
        dash_mesh: meshes.add(Cuboid::new(2.4, 0.008, 0.11)),
        hill_mesh: meshes.add(Sphere::new(1.0).mesh().uv(20, 14)),
        trunk_mesh: meshes.add(Cylinder::new(0.24, 2.65)),
        branch_mesh: meshes.add(Cylinder::new(0.075, 1.35)),
        bark_band_mesh: meshes.add(Cylinder::new(0.252, 0.055)),
        root_mesh: meshes.add(Cone::new(0.38, 0.56)),
        canopy_mesh: meshes.add(Sphere::new(1.0).mesh().uv(20, 14)),
        bush_mesh: meshes.add(Sphere::new(1.0).mesh().uv(14, 10)),
        grass_blade_mesh: meshes.add(Cone::new(0.095, 0.48)),
        flower_stem_mesh: meshes.add(Cylinder::new(0.024, 0.28)),
        flower_petal_mesh: meshes.add(Sphere::new(0.075).mesh().uv(10, 8)),
        apple_mesh: meshes.add(Sphere::new(0.34).mesh().uv(24, 16)),
        stem_mesh: meshes.add(Capsule3d::new(0.025, 0.13)),
        leaf_mesh: meshes.add(Sphere::new(0.12).mesh().uv(12, 8)),
        golden_apple_material: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.72, 0.12),
            emissive: Color::srgb(0.58, 0.28, 0.015).into(),
            metallic: 0.18,
            perceptual_roughness: 0.28,
            ..default()
        }),
        stone_mesh: meshes.add(Sphere::new(1.0).mesh().uv(12, 8)),
        stone_material: materials.add(StandardMaterial {
            base_color: Color::srgb(0.42, 0.43, 0.38),
            perceptual_roughness: 0.98,
            ..default()
        }),
        mushroom_stem_mesh: meshes.add(Cylinder::new(0.095, 0.24)),
        mushroom_cap_mesh: meshes.add(Sphere::new(1.0).mesh().uv(12, 8)),
        mushroom_cap_material: materials.add(StandardMaterial {
            base_color: Color::srgb(0.76, 0.20, 0.12),
            perceptual_roughness: 0.72,
            ..default()
        }),
        cloud_mesh: meshes.add(Sphere::new(1.0).mesh().uv(16, 12)),
        crate_mesh: meshes.add(Cuboid::new(1.15, 1.15, 1.15)),
        fence_post_mesh: meshes.add(Cuboid::new(0.18, 1.02, 0.18)),
        fence_rail_mesh: meshes.add(Cuboid::new(5.75, 0.14, 0.14)),
        barn_wall_mesh: meshes.add(Cuboid::new(4.5, 2.8, 3.2)),
        barn_door_mesh: meshes.add(Cuboid::new(1.0, 1.8, 0.12)),
        barn_roof_panel_mesh: meshes.add(Cuboid::new(3.0, 0.17, 3.85)),
        barn_ridge_mesh: meshes.add(Cuboid::new(0.18, 0.20, 3.95)),
        barn_window_mesh: meshes.add(Cuboid::new(0.50, 0.52, 0.10)),
        barn_window_trim_mesh: meshes.add(Cuboid::new(0.66, 0.075, 0.09)),
        barn_window_material: materials.add(StandardMaterial {
            base_color: Color::srgb(0.10, 0.20, 0.23),
            metallic: 0.12,
            perceptual_roughness: 0.25,
            ..default()
        }),
        windmill_tower_mesh: meshes.add(Cylinder::new(0.34, 4.2)),
        windmill_blade_mesh: meshes.add(Cuboid::new(0.18, 3.5, 0.24)),
        windmill_band_mesh: meshes.add(Cylinder::new(0.36, 0.11)),
        windmill_cap_mesh: meshes.add(Cone::new(0.49, 0.72)),
        sign_post_mesh: meshes.add(Cylinder::new(0.085, 1.9)),
        sign_board_mesh: meshes.add(Cuboid::new(1.65, 0.74, 0.16)),
        sign_icon_mesh: meshes.add(Sphere::new(0.20).mesh().uv(12, 8)),
        powerup_mesh: meshes.add(Sphere::new(0.32).mesh().uv(20, 14)),
        ground: materials.add(StandardMaterial {
            base_color: Color::srgb(0.31, 0.56, 0.25),
            perceptual_roughness: 0.98,
            ..default()
        }),
        road: materials.add(StandardMaterial {
            base_color: Color::srgb(0.62, 0.47, 0.29),
            perceptual_roughness: 0.96,
            ..default()
        }),
        road_edge: materials.add(Color::srgb(0.97, 0.78, 0.36)),
        dash: materials.add(Color::srgb(0.97, 0.88, 0.62)),
        bark: materials.add(Color::srgb(0.32, 0.19, 0.12)),
        foliage: materials.add(Color::srgb(0.16, 0.43, 0.18)),
        foliage_light: materials.add(Color::srgb(0.36, 0.67, 0.27)),
        foliage_autumn: materials.add(Color::srgb(0.56, 0.25, 0.12)),
        foliage_autumn_light: materials.add(Color::srgb(0.88, 0.52, 0.18)),
        foliage_bloom: materials.add(Color::srgb(0.20, 0.50, 0.27)),
        ground_autumn: materials.add(Color::srgb(0.47, 0.53, 0.27)),
        ground_sunlit: materials.add(Color::srgb(0.38, 0.62, 0.29)),
        road_stone: materials.add(StandardMaterial {
            base_color: Color::srgb(0.48, 0.43, 0.34),
            perceptual_roughness: 0.96,
            ..default()
        }),
        apple_red: materials.add(StandardMaterial {
            base_color: Color::srgb(0.86, 0.16, 0.10),
            perceptual_roughness: 0.34,
            ..default()
        }),
        apple_green: materials.add(StandardMaterial {
            base_color: Color::srgb(0.56, 0.80, 0.18),
            perceptual_roughness: 0.36,
            ..default()
        }),
        leaf: materials.add(Color::srgb(0.13, 0.42, 0.16)),
        flower_yellow: materials.add(Color::srgb(0.98, 0.79, 0.25)),
        flower_white: materials.add(Color::srgb(0.98, 0.94, 0.81)),
        cloud: materials.add(Color::srgb(0.97, 0.97, 0.90)),
        crate_wood: materials.add(StandardMaterial {
            base_color: Color::srgb(0.45, 0.27, 0.15),
            perceptual_roughness: 0.88,
            ..default()
        }),
        crate_trim: materials.add(Color::srgb(0.78, 0.55, 0.29)),
        barn_red: materials.add(StandardMaterial {
            base_color: Color::srgb(0.63, 0.21, 0.15),
            perceptual_roughness: 0.94,
            ..default()
        }),
        barn_roof: materials.add(StandardMaterial {
            base_color: Color::srgb(0.22, 0.29, 0.31),
            perceptual_roughness: 0.88,
            ..default()
        }),
        windmill_cream: materials.add(StandardMaterial {
            base_color: Color::srgb(0.88, 0.81, 0.61),
            perceptual_roughness: 0.90,
            ..default()
        }),
        powerup_shield: materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.72, 0.94),
            emissive: Color::srgb(0.08, 0.34, 0.65).into(),
            perceptual_roughness: 0.30,
            ..default()
        }),
        powerup_magnet: materials.add(StandardMaterial {
            base_color: Color::srgb(0.75, 0.28, 0.94),
            emissive: Color::srgb(0.35, 0.08, 0.58).into(),
            perceptual_roughness: 0.30,
            ..default()
        }),
        powerup_boost: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.68, 0.12),
            emissive: Color::srgb(0.62, 0.25, 0.02).into(),
            perceptual_roughness: 0.28,
            ..default()
        }),
    };

    for index in -1..=2 {
        spawn_course_chunk(&mut commands, &assets, index, index, settings.quality_preset);
    }

    commands.insert_resource(assets);

    commands.spawn((
        DirectionalLight {
            illuminance: 13_000.0,
            shadow_maps_enabled: settings.high_quality_shadows,
            shadow_depth_bias: 0.025,
            shadow_normal_bias: 1.65,
            ..default()
        },
        CascadeShadowConfigBuilder {
            first_cascade_far_bound: 14.0,
            maximum_distance: 76.0,
            ..default()
        }
        .build(),
        Transform::from_rotation(Quat::from_euler(
            EulerRot::XYZ,
            -0.82,
            -0.55,
            0.0,
        )),
        GameEntity,
    ));
}

pub fn stream_course(
    mut commands: Commands,
    mut player_query: Query<
        &mut Transform,
        (With<Skater>, Without<CourseChunk>, Without<Camera3d>),
    >,
    mut runtime: ResMut<CourseRuntime>,
    assets: Res<CourseAssets>,
    mut chunks: Query<
        (Entity, &mut CourseChunk, &mut Transform),
        (Without<Skater>, Without<Camera3d>),
    >,
    mut camera_query: Query<
        &mut Transform,
        (With<Camera3d>, Without<Skater>, Without<CourseChunk>),
    >,
    mut progress: ResMut<GameProgress>,
    session: Res<CoopSession>,
    settings: Res<GameSettings>,
) {
    let mut min_x = f32::MAX;
    let mut max_x = f32::MIN;
    for transform in &mut player_query {
        min_x = min_x.min(transform.translation.x.max(0.0));
        max_x = max_x.max(transform.translation.x.max(0.0));
    }
    if min_x == f32::MAX {
        return;
    }

    // Rebase both skaters and the shared course together so their relative positions stay stable.
    if min_x > 1_024.0 {
        let chunks_to_shift = (min_x / CHUNK_LENGTH).floor() as i64 - 4;
        if chunks_to_shift > 0 {
            let offset = chunks_to_shift as f32 * CHUNK_LENGTH;
            for mut player_transform in &mut player_query {
                player_transform.translation.x -= offset;
            }
            min_x -= offset;
            max_x -= offset;

            for mut camera_transform in &mut camera_query {
                camera_transform.translation.x -= offset;
            }

            for (_, mut chunk, mut transform) in &mut chunks {
                transform.translation.x -= offset;
                chunk.index -= chunks_to_shift;
            }

            runtime.next_chunk_index -= chunks_to_shift;
            runtime.world_offset += offset;
            runtime.world_chunk_offset += chunks_to_shift;
        }
    }

    // Only the host advances shared progress. Clients build the same course locally,
    // then apply the host's authoritative progress snapshots.
    if session.role != SessionRole::Client {
        // Team distance follows the slower skater so nobody is silently left behind.
        let distance = runtime.world_offset + min_x.floor();
        if progress.distance != distance {
            let previous_distance = progress.distance as u32;
            progress.distance = distance;
            let distance_gained = (distance as u32).saturating_sub(previous_distance);
            progress.advance_challenge(ChallengeKind::TravelDistance, distance_gained);
            progress.recalculate_score();
        }
    }

    let keep_ahead = match settings.quality_preset { 0 => 96.0, 1 => 120.0, _ => KEEP_AHEAD };
    let keep_behind = match settings.quality_preset { 0 => 48.0, 1 => 72.0, _ => KEEP_BEHIND };
    while (runtime.next_chunk_index as f32 * CHUNK_LENGTH) - CHUNK_LENGTH * 0.5
        < max_x + keep_ahead
    {
        let local_index = runtime.next_chunk_index;
        let global_index = local_index + runtime.world_chunk_offset;
        spawn_course_chunk(&mut commands, &assets, local_index, global_index, settings.quality_preset);
        runtime.next_chunk_index += 1;
    }

    let remove_before = min_x - keep_behind;
    for (entity, chunk, _) in &mut chunks {
        let chunk_end = chunk.index as f32 * CHUNK_LENGTH + CHUNK_LENGTH * 0.5;
        if chunk_end < remove_before {
            commands.entity(entity).despawn();
        }
    }
}

fn spawn_course_chunk(
    commands: &mut Commands,
    assets: &CourseAssets,
    index: i64,
    global_index: i64,
    quality_preset: u8,
) {
    let center = index as f32 * CHUNK_LENGTH;
    let start = center - CHUNK_LENGTH * 0.5;
    let theme = global_index.div_euclid(4).rem_euclid(3);
    let (ground_material, foliage_dark, foliage_bright, hill_material) = match theme {
        0 => (
            assets.ground.clone(),
            assets.foliage.clone(),
            assets.foliage_light.clone(),
            assets.foliage_light.clone(),
        ),
        1 => (
            assets.ground_autumn.clone(),
            assets.foliage_autumn.clone(),
            assets.foliage_autumn_light.clone(),
            assets.foliage_autumn.clone(),
        ),
        _ => (
            assets.ground_sunlit.clone(),
            assets.foliage_bloom.clone(),
            assets.foliage_light.clone(),
            assets.foliage_bloom.clone(),
        ),
    };
    let road_material = if theme == 2 {
        assets.road_stone.clone()
    } else {
        assets.road.clone()
    };

    // Segment meshes meet edge-to-edge. Coplanar overlaps caused visible z-fighting.
    commands.spawn((
        Name::new(format!("Endless ground chunk {index}")),
        Mesh3d(assets.ground_mesh.clone()),
        MeshMaterial3d(ground_material),
        Transform::from_xyz(center, -0.26, 0.0),
        RigidBody::Static,
        Collider::cuboid(CHUNK_LENGTH, 0.5, 42.0),
        GameEntity,
        CourseChunk { index },
    ));
    commands.spawn((
        Mesh3d(assets.road_mesh.clone()),
        MeshMaterial3d(road_material),
        Transform::from_xyz(center, -0.02, 0.0),
        GameEntity,
        CourseChunk { index },
    ));

    for z in [-3.88, 3.88] {
        commands.spawn((
            Mesh3d(assets.edge_mesh.clone()),
            MeshMaterial3d(assets.road_edge.clone()),
            Transform::from_xyz(center, 0.03, z),
            GameEntity,
            CourseChunk { index },
        ));
    }
    // Three subtle dashed guides make all lanes readable at a glance.
    for z in [-1.22, 0.0, 1.22] {
        for x in (0..7).map(|slot| start + 3.0 + slot as f32 * 6.8) {
            commands.spawn((
                Mesh3d(assets.dash_mesh.clone()),
                MeshMaterial3d(assets.dash.clone()),
                Transform::from_xyz(x, 0.004, z),
                GameEntity,
                CourseChunk { index },
            ));
        }
    }

    // Different scenery rhythms every few chunks keep the endless route from feeling tiled.
    for side in [-1.0_f32, 1.0] {
        let tree_positions = match theme {
            0 => [start + 6.0, start + 23.0, start + 39.0],
            1 => [start + 10.0, start + 28.0, start + 42.0],
            _ => [start + 4.0, start + 20.0, start + 36.0],
        };
        for (slot, x) in tree_positions.into_iter().enumerate() {
            if quality_preset == 0 && slot == 1 { continue; }
            let size = 0.82 + sample(global_index, slot as i64 + (side as i64 * 3)) * 0.38;
            spawn_tree(
                commands,
                assets,
                index,
                x,
                side * 9.5,
                size,
                foliage_dark.clone(),
                foliage_bright.clone(),
            );
        }

        // Continuous fences and flower beds make the route readable at speed.
        let fence = commands
            .spawn((
                Transform::from_xyz(center, 0.0, side * 6.7),
                Visibility::default(),
                GameEntity,
                CourseChunk { index },
            ))
            .id();
        commands.entity(fence).with_children(|parent| {
            for post in 0..=8 {
                let x = -23.0 + post as f32 * 5.75;
                parent.spawn((
                    Mesh3d(assets.fence_post_mesh.clone()),
                    MeshMaterial3d(assets.crate_wood.clone()),
                    Transform::from_xyz(x, 0.51, 0.0),
                ));
            }
            for segment in 0..8 {
                let x = -20.125 + segment as f32 * 5.75;
                for y in [0.34, 0.75] {
                    parent.spawn((
                        Mesh3d(assets.fence_rail_mesh.clone()),
                        MeshMaterial3d(assets.crate_trim.clone()),
                        Transform::from_xyz(x, y, 0.0),
                    ));
                }
            }
        });

        let bush_count = match quality_preset { 0 => 2, 1 => 3, _ => 5 };
        for slot in 0..bush_count {
            let x = start + 4.0 + slot as f32 * (CHUNK_LENGTH - 10.0) / bush_count as f32;
            let position = Vec3::new(x, 0.28, side * 5.2);
            spawn_bush(commands, assets, index, position, theme);
        }

        // Low-poly stones and small mushroom patches make the verge less repetitive.
        for slot in 0..3 {
            let x = start + 6.0 + slot as f32 * 13.5
                + sample(global_index, slot as i64 + (side as i64 * 11)) * 3.0;
            let size = 0.22 + sample(global_index, slot as i64 + 27) * 0.20;
            spawn_piece(
                commands,
                assets.stone_mesh.clone(),
                assets.stone_material.clone(),
                Vec3::new(x, size * 0.42, side * (6.0 + size)),
                Vec3::new(size * 1.35, size * 0.72, size),
                index,
            );
        }
        if global_index.rem_euclid(3) == 1 {
            spawn_mushroom_patch(commands, assets, index, start + 17.0, side * 5.9);
        }

        let grass_count = if quality_preset == 0 { 3 } else if quality_preset == 1 { 5 } else { 7 };
        for tuft in 0..grass_count {
            let x = start + 3.0 + tuft as f32 * (CHUNK_LENGTH - 6.0) / grass_count as f32;
            let z = side * (4.65 + sample(global_index, tuft as i64 + 81) * 2.1);
            spawn_grass_tuft(commands, assets, index, Vec3::new(x, 0.0, z), global_index + tuft as i64);
        }

        let grass_count = if quality_preset == 0 { 3 } else if quality_preset == 1 { 5 } else { 7 };
        for tuft in 0..grass_count {
            let x = start + 3.0 + tuft as f32 * (CHUNK_LENGTH - 6.0) / grass_count as f32;
            let z = side * (4.65 + sample(global_index, tuft as i64 + 81) * 2.1);
            spawn_grass_tuft(commands, assets, index, Vec3::new(x, 0.0, z), global_index + tuft as i64);
        }

        let hill_scale = if theme == 1 { 1.0 } else { 0.86 };
        spawn_piece(
            commands,
            assets.hill_mesh.clone(),
            if side > 0.0 {
                hill_material.clone()
            } else {
                foliage_dark.clone()
            },
            Vec3::new(center + 10.0, -0.65, side * 18.0),
            Vec3::new(13.0 * hill_scale, 4.5, 6.0),
            index,
        );
        let cloud_x = start + 13.0 + sample(global_index, side as i64 + 8) * 21.0;
        spawn_piece(
            commands,
            assets.cloud_mesh.clone(),
            assets.cloud.clone(),
            Vec3::new(cloud_x, 7.0 + sample(global_index, 12) * 1.2, side * 19.0),
            Vec3::new(2.8, 0.68, 0.9),
            index,
        );
    }

    if global_index.rem_euclid(8) == 3 {
        let side = if global_index.rem_euclid(2) == 0 { -1.0 } else { 1.0 };
        spawn_orchard_sign(commands, assets, index, start + 25.0, side * 11.0);
    }

    // Rare landmarks break up the horizon and make long runs easier to read.
    match global_index.rem_euclid(6) {
        2 => spawn_barn(commands, assets, index, start + 24.0, -14.0),
        5 => spawn_windmill(commands, assets, index, start + 24.0, -14.0),
        _ => {}
    }

    // Readable obstacle patterns leave a clear route, but require active lane changes.
    match global_index.rem_euclid(4) {
        1 => spawn_hazard(commands, assets, index, start + 32.0, 0.0),
        2 => {
            let lane = if global_index.rem_euclid(2) == 0 { -1.75 } else { 1.75 };
            spawn_hazard(commands, assets, index, start + 30.0, lane);
        }
        3 => {
            spawn_hazard(commands, assets, index, start + 15.0, -1.75);
            spawn_hazard(commands, assets, index, start + 35.0, 1.75);
        }
        _ => {}
    }

    // Apples are generated per chunk, in several lanes and gentle vertical arcs.
    for slot in 0..9 {
        let x = start + 4.0 + slot as f32 * 5.0;
        let lane = match (slot + global_index.rem_euclid(3) as i32) % 3 {
            0 => -1.75,
            1 => 0.0,
            _ => 1.75,
        };
        let arc = ((slot as f32 / 8.0) * std::f32::consts::PI).sin();
        let y = 1.55 + arc * 0.72;
        let apple = commands
            .spawn((
                Name::new("Endless apple pickup"),
                Mesh3d(assets.apple_mesh.clone()),
                MeshMaterial3d(if (global_index + slot as i64).rem_euclid(2) == 0 {
                    assets.apple_red.clone()
                } else {
                    assets.apple_green.clone()
                }),
                Transform::from_xyz(x, y, lane),
                Apple,
                GameEntity,
                CourseChunk { index },
            ))
            .id();
        commands.entity(apple).with_children(|parent| {
            parent.spawn((
                Mesh3d(assets.stem_mesh.clone()),
                MeshMaterial3d(assets.bark.clone()),
                Transform::from_xyz(0.0, 0.36, 0.0),
            ));
            parent.spawn((
                Mesh3d(assets.leaf_mesh.clone()),
                MeshMaterial3d(assets.leaf.clone()),
                Transform::from_xyz(0.13, 0.37, 0.0)
                    .with_scale(Vec3::new(1.0, 0.34, 0.70))
                    .with_rotation(Quat::from_rotation_z(-0.32)),
            ));
        });
    }

    // A rare glowing golden apple appears in a clear lane once every seven chunks.
    if global_index.rem_euclid(7) == 4 {
        let lane = if global_index.rem_euclid(2) == 0 { -1.75 } else { 1.75 };
        let golden = commands.spawn((
            Name::new("Rare golden apple"),
            Mesh3d(assets.apple_mesh.clone()),
            MeshMaterial3d(assets.golden_apple_material.clone()),
            Transform::from_xyz(start + 10.0, 1.95, lane).with_scale(Vec3::splat(1.18)),
            Apple,
            GoldenApple,
            GameEntity,
            CourseChunk { index },
        )).id();
        commands.entity(golden).with_children(|parent| {
            parent.spawn((
                Mesh3d(assets.stem_mesh.clone()),
                MeshMaterial3d(assets.bark.clone()),
                Transform::from_xyz(0.0, 0.36, 0.0),
            ));
            parent.spawn((
                Mesh3d(assets.leaf_mesh.clone()),
                MeshMaterial3d(assets.leaf.clone()),
                Transform::from_xyz(0.13, 0.37, 0.0)
                    .with_scale(Vec3::new(1.0, 0.34, 0.70))
                    .with_rotation(Quat::from_rotation_z(-0.32)),
            ));
        });
    }

    // Useful one-off power-ups are placed on clear lines between crate patterns.
    match global_index.rem_euclid(5) {
        1 => spawn_powerup(commands, assets, index, start + 23.0, 0.0, PowerUpKind::Shield),
        3 => spawn_powerup(commands, assets, index, start + 23.0, -1.75, PowerUpKind::Magnet),
        4 => spawn_powerup(commands, assets, index, start + 23.0, 1.75, PowerUpKind::Boost),
        _ => {}
    }
}

fn spawn_powerup(
    commands: &mut Commands,
    assets: &CourseAssets,
    index: i64,
    x: f32,
    lane: f32,
    kind: PowerUpKind,
) {
    let material = match kind {
        PowerUpKind::Shield => assets.powerup_shield.clone(),
        PowerUpKind::Magnet => assets.powerup_magnet.clone(),
        PowerUpKind::Boost => assets.powerup_boost.clone(),
    };
    let pickup = commands.spawn((
        Name::new("Orchard power-up"),
        Mesh3d(assets.powerup_mesh.clone()),
        MeshMaterial3d(material),
        Transform::from_xyz(x, 1.55, lane).with_scale(Vec3::splat(1.25)),
        PowerUp(kind),
        GameEntity,
        CourseChunk { index },
    )).id();
    commands.entity(pickup).with_children(|parent| {
        parent.spawn((
            Mesh3d(assets.leaf_mesh.clone()),
            MeshMaterial3d(assets.crate_trim.clone()),
            Transform::from_xyz(0.0, 0.43, 0.0)
                .with_scale(Vec3::new(1.4, 0.42, 1.0)),
        ));
    });
}

fn spawn_hazard(
    commands: &mut Commands,
    assets: &CourseAssets,
    index: i64,
    x: f32,
    lane: f32,
) {
    let obstacle = commands
        .spawn((
            Name::new("Orchard crate obstacle"),
            Transform::from_xyz(x, 0.58, lane),
            Visibility::default(),
            Hazard,
            GameEntity,
            CourseChunk { index },
        ))
        .id();
    commands.entity(obstacle).with_children(|parent| {
        parent.spawn((
            Mesh3d(assets.crate_mesh.clone()),
            MeshMaterial3d(assets.crate_wood.clone()),
        ));
        for z in [-0.42, 0.42] {
            parent.spawn((
                Mesh3d(assets.fence_rail_mesh.clone()),
                MeshMaterial3d(assets.crate_trim.clone()),
                Transform::from_xyz(0.0, 0.0, z)
                    .with_scale(Vec3::new(0.24, 1.0, 1.0)),
            ));
        }
    });
}

fn spawn_orchard_sign(
    commands: &mut Commands,
    assets: &CourseAssets,
    index: i64,
    x: f32,
    z: f32,
) {
    let sign = commands.spawn((
        Name::new("Orchard wayfinding sign"),
        Transform::from_xyz(x, 0.0, z),
        Visibility::default(),
        GameEntity,
        CourseChunk { index },
    )).id();
    commands.entity(sign).with_children(|parent| {
        parent.spawn((
            Mesh3d(assets.sign_post_mesh.clone()),
            MeshMaterial3d(assets.crate_wood.clone()),
            Transform::from_xyz(0.0, 0.95, 0.0),
        ));
        parent.spawn((
            Mesh3d(assets.sign_board_mesh.clone()),
            MeshMaterial3d(assets.foliage.clone()),
            Transform::from_xyz(0.0, 1.48, 0.05),
        ));
        for y in [1.12, 1.84] {
            parent.spawn((
                Mesh3d(assets.barn_window_trim_mesh.clone()),
                MeshMaterial3d(assets.crate_trim.clone()),
                Transform::from_xyz(0.0, y, 0.14).with_scale(Vec3::new(2.2, 1.0, 1.0)),
            ));
        }
        parent.spawn((
            Mesh3d(assets.sign_icon_mesh.clone()),
            MeshMaterial3d(assets.apple_red.clone()),
            Transform::from_xyz(0.0, 1.48, 0.16).with_scale(Vec3::splat(0.58)),
        ));
        parent.spawn((
            Mesh3d(assets.leaf_mesh.clone()),
            MeshMaterial3d(assets.leaf.clone()),
            Transform::from_xyz(0.15, 1.70, 0.17)
                .with_scale(Vec3::new(0.9, 0.28, 0.62))
                .with_rotation(Quat::from_rotation_z(-0.4)),
        ));
    });
}

fn spawn_orchard_sign(
    commands: &mut Commands,
    assets: &CourseAssets,
    index: i64,
    x: f32,
    z: f32,
) {
    let sign = commands.spawn((
        Name::new("Orchard wayfinding sign"),
        Transform::from_xyz(x, 0.0, z),
        Visibility::default(),
        GameEntity,
        CourseChunk { index },
    )).id();
    commands.entity(sign).with_children(|parent| {
        parent.spawn((
            Mesh3d(assets.sign_post_mesh.clone()),
            MeshMaterial3d(assets.crate_wood.clone()),
            Transform::from_xyz(0.0, 0.95, 0.0),
        ));
        parent.spawn((
            Mesh3d(assets.sign_board_mesh.clone()),
            MeshMaterial3d(assets.foliage.clone()),
            Transform::from_xyz(0.0, 1.48, 0.05),
        ));
        for y in [1.12, 1.84] {
            parent.spawn((
                Mesh3d(assets.barn_window_trim_mesh.clone()),
                MeshMaterial3d(assets.crate_trim.clone()),
                Transform::from_xyz(0.0, y, 0.14).with_scale(Vec3::new(2.2, 1.0, 1.0)),
            ));
        }
        parent.spawn((
            Mesh3d(assets.sign_icon_mesh.clone()),
            MeshMaterial3d(assets.apple_red.clone()),
            Transform::from_xyz(0.0, 1.48, 0.16).with_scale(Vec3::splat(0.58)),
        ));
        parent.spawn((
            Mesh3d(assets.leaf_mesh.clone()),
            MeshMaterial3d(assets.leaf.clone()),
            Transform::from_xyz(0.15, 1.70, 0.17)
                .with_scale(Vec3::new(0.9, 0.28, 0.62))
                .with_rotation(Quat::from_rotation_z(-0.4)),
        ));
    });
}

fn spawn_barn(
    commands: &mut Commands,
    assets: &CourseAssets,
    index: i64,
    x: f32,
    z: f32,
) {
    let barn = commands
        .spawn((
            Name::new("Orchard barn landmark"),
            Transform::from_xyz(x, 0.0, z),
            Visibility::default(),
            GameEntity,
            CourseChunk { index },
        ))
        .id();
    commands.entity(barn).with_children(|parent| {
        parent.spawn((
            Mesh3d(assets.barn_wall_mesh.clone()),
            MeshMaterial3d(assets.barn_red.clone()),
            Transform::from_xyz(0.0, 1.4, 0.0),
        ));
        parent.spawn((
            Mesh3d(assets.barn_roof_panel_mesh.clone()),
            MeshMaterial3d(assets.barn_roof.clone()),
            Transform::from_xyz(-0.62, 3.24, 0.0)
                .with_rotation(Quat::from_rotation_z(0.42)),
        ));
        parent.spawn((
            Mesh3d(assets.barn_roof_panel_mesh.clone()),
            MeshMaterial3d(assets.barn_roof.clone()),
            Transform::from_xyz(0.62, 3.24, 0.0)
                .with_rotation(Quat::from_rotation_z(-0.42)),
        ));
        parent.spawn((
            Mesh3d(assets.barn_ridge_mesh.clone()),
            MeshMaterial3d(assets.barn_roof.clone()),
            Transform::from_xyz(0.0, 3.87, 0.0),
        ));
        parent.spawn((
            Mesh3d(assets.barn_door_mesh.clone()),
            MeshMaterial3d(assets.crate_wood.clone()),
            Transform::from_xyz(0.0, 0.90, 1.66),
        ));
        for side in [-1.0, 1.0] {
            parent.spawn((
                Mesh3d(assets.fence_post_mesh.clone()),
                MeshMaterial3d(assets.windmill_cream.clone()),
                Transform::from_xyz(side * 0.66, 0.92, 1.72)
                    .with_scale(Vec3::new(0.55, 1.75, 0.55)),
            ));
            parent.spawn((
                Mesh3d(assets.barn_window_mesh.clone()),
                MeshMaterial3d(assets.barn_window_material.clone()),
                Transform::from_xyz(side * 1.42, 1.88, 1.66),
            ));
            for y in [1.59, 2.17] {
                parent.spawn((
                    Mesh3d(assets.barn_window_trim_mesh.clone()),
                    MeshMaterial3d(assets.windmill_cream.clone()),
                    Transform::from_xyz(side * 1.42, y, 1.73),
                ));
            }
        }
    });
}

fn spawn_windmill(
    commands: &mut Commands,
    assets: &CourseAssets,
    index: i64,
    x: f32,
    z: f32,
) {
    let windmill = commands
        .spawn((
            Name::new("Old orchard windmill landmark"),
            Transform::from_xyz(x, 0.0, z),
            Visibility::default(),
            GameEntity,
            CourseChunk { index },
        ))
        .id();
    commands.entity(windmill).with_children(|parent| {
        parent.spawn((
            Mesh3d(assets.windmill_tower_mesh.clone()),
            MeshMaterial3d(assets.windmill_cream.clone()),
            Transform::from_xyz(0.0, 2.1, 0.0),
        ));
        for y in [0.75, 1.75, 2.75, 3.65] {
            parent.spawn((
                Mesh3d(assets.windmill_band_mesh.clone()),
                MeshMaterial3d(assets.crate_trim.clone()),
                Transform::from_xyz(0.0, y, 0.0),
            ));
        }
        parent.spawn((
            Mesh3d(assets.windmill_cap_mesh.clone()),
            MeshMaterial3d(assets.barn_roof.clone()),
            Transform::from_xyz(0.0, 4.43, 0.0),
        ));
        parent.spawn((
            Mesh3d(assets.barn_door_mesh.clone()),
            MeshMaterial3d(assets.crate_wood.clone()),
            Transform::from_xyz(0.0, 0.62, 0.34)
                .with_scale(Vec3::new(0.50, 0.72, 0.55)),
        ));
        parent
            .spawn((
                Transform::from_xyz(0.0, 4.15, 0.24),
                Visibility::default(),
                WindmillRotor,
            ))
            .with_children(|rotor| {
                rotor.spawn((
                    Mesh3d(assets.windmill_blade_mesh.clone()),
                    MeshMaterial3d(assets.crate_wood.clone()),
                ));
                rotor.spawn((
                    Mesh3d(assets.windmill_blade_mesh.clone()),
                    MeshMaterial3d(assets.crate_wood.clone()),
                    Transform::from_rotation(Quat::from_rotation_z(
                        std::f32::consts::FRAC_PI_2,
                    )),
                ));
                rotor.spawn((
                    Mesh3d(assets.canopy_mesh.clone()),
                    MeshMaterial3d(assets.crate_trim.clone()),
                    Transform::from_xyz(0.0, 0.0, 0.16)
                        .with_scale(Vec3::splat(0.34)),
                ));
            });
    });
}

fn spawn_tree(
    commands: &mut Commands,
    assets: &CourseAssets,
    index: i64,
    x: f32,
    z: f32,
    scale: f32,
    foliage_dark: Handle<StandardMaterial>,
    foliage_bright: Handle<StandardMaterial>,
) {
    let tree = commands
        .spawn((
            Transform::from_xyz(x, 0.0, z).with_scale(Vec3::splat(scale)),
            Visibility::default(),
            GameEntity,
            CourseChunk { index },
        ))
        .id();
    commands.entity(tree).with_children(|parent| {
        parent.spawn((
            Mesh3d(assets.root_mesh.clone()),
            MeshMaterial3d(assets.bark.clone()),
            Transform::from_xyz(0.0, 0.28, 0.0)
                .with_scale(Vec3::new(1.25, 0.70, 1.20)),
        ));
        parent.spawn((
            Mesh3d(assets.trunk_mesh.clone()),
            MeshMaterial3d(assets.bark.clone()),
            Transform::from_xyz(0.0, 1.32, 0.0),
        ));
        for y in [0.62, 1.25, 1.92] {
            parent.spawn((
                Mesh3d(assets.bark_band_mesh.clone()),
                MeshMaterial3d(assets.crate_wood.clone()),
                Transform::from_xyz(0.0, y, 0.0),
            ));
        }
        for (position, rotation) in [
            (Vec3::new(-0.40, 1.92, 0.0), Quat::from_rotation_z(-0.62)),
            (Vec3::new(0.40, 2.02, 0.0), Quat::from_rotation_z(0.68)),
            (Vec3::new(0.0, 2.10, -0.36), Quat::from_rotation_x(-0.64)),
            (Vec3::new(0.0, 2.12, 0.36), Quat::from_rotation_x(0.64)),
        ] {
            parent.spawn((
                Mesh3d(assets.branch_mesh.clone()),
                MeshMaterial3d(assets.bark.clone()),
                Transform::from_translation(position).with_rotation(rotation),
            ));
        }
        for (offset, size, material) in [
            (Vec3::new(0.0, 2.70, 0.0), Vec3::splat(1.45), foliage_dark.clone()),
            (
                Vec3::new(0.82, 2.42, 0.15),
                Vec3::splat(0.88),
                foliage_bright.clone(),
            ),
            (
                Vec3::new(-0.78, 2.42, -0.10),
                Vec3::splat(0.92),
                foliage_dark.clone(),
            ),
            (
                Vec3::new(0.08, 3.48, 0.0),
                Vec3::splat(0.78),
                foliage_bright.clone(),
            ),
            (Vec3::new(0.0, 2.88, 0.72), Vec3::splat(0.62), foliage_bright.clone()),
            (Vec3::new(-0.55, 2.84, -0.68), Vec3::splat(0.56), foliage_dark.clone()),
            (Vec3::new(0.55, 3.15, -0.68), Vec3::splat(0.55), foliage_bright.clone()),
            (Vec3::new(-0.72, 3.12, 0.40), Vec3::splat(0.54), foliage_dark.clone()),
        ] {
            parent.spawn((
                Mesh3d(assets.canopy_mesh.clone()),
                MeshMaterial3d(material),
                Transform::from_translation(offset).with_scale(size),
            ));
        }
        for (position, fruit_material, scale) in [
            (Vec3::new(0.48, 2.78, 0.66), assets.apple_red.clone(), 0.15),
            (Vec3::new(-0.52, 2.55, -0.63), assets.apple_green.clone(), 0.13),
            (Vec3::new(0.04, 3.48, -0.48), assets.apple_red.clone(), 0.12),
            (Vec3::new(-0.82, 2.88, 0.48), assets.apple_green.clone(), 0.11),
            (Vec3::new(0.72, 3.17, -0.38), assets.apple_red.clone(), 0.12),
        ] {
            parent.spawn((
                Mesh3d(assets.apple_mesh.clone()),
                MeshMaterial3d(fruit_material),
                Transform::from_translation(position).with_scale(Vec3::splat(scale)),
            )).with_children(|fruit| {
                fruit.spawn((
                    Mesh3d(assets.stem_mesh.clone()),
                    MeshMaterial3d(assets.bark.clone()),
                    Transform::from_xyz(0.0, 0.92, 0.0).with_scale(Vec3::splat(0.72)),
                ));
                fruit.spawn((
                    Mesh3d(assets.leaf_mesh.clone()),
                    MeshMaterial3d(assets.leaf.clone()),
                    Transform::from_xyz(0.18, 0.92, 0.0)
                        .with_scale(Vec3::new(0.95, 0.30, 0.65)),
                ));
            });
        }
    });
}

fn spawn_bush(
    commands: &mut Commands,
    assets: &CourseAssets,
    index: i64,
    position: Vec3,
    theme: i64,
) {
    let bush = commands
        .spawn((
            Transform::from_translation(position),
            Visibility::default(),
            GameEntity,
            CourseChunk { index },
        ))
        .id();
    let (bush_dark, bush_bright) = match theme {
        1 => (assets.foliage_autumn.clone(), assets.foliage_autumn_light.clone()),
        2 => (assets.foliage_bloom.clone(), assets.foliage_light.clone()),
        _ => (assets.foliage.clone(), assets.foliage_light.clone()),
    };
    commands.entity(bush).with_children(|parent| {
        parent.spawn((
            Mesh3d(assets.bush_mesh.clone()),
            MeshMaterial3d(bush_bright.clone()),
            Transform::from_scale(Vec3::new(0.58, 0.43, 0.52)),
        ));
        parent.spawn((
            Mesh3d(assets.bush_mesh.clone()),
            MeshMaterial3d(bush_dark.clone()),
            Transform::from_xyz(0.38, 0.04, 0.12).with_scale(Vec3::splat(0.36)),
        ));
        for (side, petal) in [
            (-1.0, assets.flower_yellow.clone()),
            (1.0, if theme == 1 {
                assets.flower_white.clone()
            } else {
                assets.flower_yellow.clone()
            }),
        ] {
            let center = Vec3::new(0.20, 0.50, side * 0.34);
            parent.spawn((
                Mesh3d(assets.flower_stem_mesh.clone()),
                MeshMaterial3d(assets.leaf.clone()),
                Transform::from_xyz(center.x, 0.19, center.z),
            ));
            for petal_index in 0..5 {
                let angle = petal_index as f32 * std::f32::consts::TAU / 5.0;
                parent.spawn((
                    Mesh3d(assets.flower_petal_mesh.clone()),
                    MeshMaterial3d(petal.clone()),
                    Transform::from_xyz(
                        center.x + angle.cos() * 0.095,
                        center.y,
                        center.z + angle.sin() * 0.095,
                    )
                    .with_scale(Vec3::new(1.0, 0.58, 0.78)),
                ));
            }
            parent.spawn((
                Mesh3d(assets.flower_petal_mesh.clone()),
                MeshMaterial3d(assets.crate_trim.clone()),
                Transform::from_translation(center).with_scale(Vec3::splat(0.52)),
            ));
        }
    });
}

fn spawn_grass_tuft(
    commands: &mut Commands,
    assets: &CourseAssets,
    index: i64,
    position: Vec3,
    seed: i64,
) {
    let tuft = commands.spawn((
        Transform::from_translation(position),
        Visibility::default(),
        GameEntity,
        CourseChunk { index },
    )).id();
    commands.entity(tuft).with_children(|parent| {
        for blade in 0..4 {
            let angle = blade as f32 * 1.57 + sample(seed, blade as i64) * 0.35;
            let lean = (sample(seed, blade as i64 + 19) - 0.5) * 0.38;
            parent.spawn((
                Mesh3d(assets.grass_blade_mesh.clone()),
                MeshMaterial3d(if blade % 2 == 0 {
                    assets.foliage_light.clone()
                } else {
                    assets.leaf.clone()
                }),
                Transform::from_xyz(angle.cos() * 0.12, 0.18, angle.sin() * 0.12)
                    .with_rotation(Quat::from_rotation_z(lean)),
            ));
        }
    });
}

fn spawn_mushroom_patch(
    commands: &mut Commands,
    assets: &CourseAssets,
    index: i64,
    x: f32,
    z: f32,
) {
    let patch = commands.spawn((
        Transform::from_xyz(x, 0.0, z),
        Visibility::default(),
        GameEntity,
        CourseChunk { index },
    )).id();
    commands.entity(patch).with_children(|parent| {
        for (offset, scale) in [
            (Vec3::new(0.0, 0.12, 0.0), 0.75),
            (Vec3::new(0.28, 0.10, 0.18), 0.54),
        ] {
            parent.spawn((
                Mesh3d(assets.mushroom_stem_mesh.clone()),
                MeshMaterial3d(assets.windmill_cream.clone()),
                Transform::from_translation(offset).with_scale(Vec3::splat(scale)),
            ));
            parent.spawn((
                Mesh3d(assets.mushroom_cap_mesh.clone()),
                MeshMaterial3d(assets.mushroom_cap_material.clone()),
                Transform::from_translation(offset + Vec3::new(0.0, 0.17, 0.0))
                    .with_scale(Vec3::new(0.23, 0.12, 0.23) * scale),
            ));
            parent.spawn((
                Mesh3d(assets.flower_petal_mesh.clone()),
                MeshMaterial3d(assets.windmill_cream.clone()),
                Transform::from_translation(offset + Vec3::new(0.0, 0.25, 0.0))
                    .with_scale(Vec3::splat(0.035 * scale)),
            ));
        }
    });
}

fn spawn_piece(
    commands: &mut Commands,
    mesh: Handle<Mesh>,
    material: Handle<StandardMaterial>,
    position: Vec3,
    scale: Vec3,
    index: i64,
) {
    commands.spawn((
        Mesh3d(mesh),
        MeshMaterial3d(material),
        Transform::from_translation(position).with_scale(scale),
        GameEntity,
        CourseChunk { index },
    ));
}

fn sample(index: i64, slot: i64) -> f32 {
    let value = (index.wrapping_mul(73).wrapping_add(slot.wrapping_mul(41)))
        .rem_euclid(997);
    value as f32 / 997.0
}

pub fn detect_hazards(
    time: Res<Time>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut player_query: Query<
        (&Transform, &mut avian3d::prelude::LinearVelocity, &mut Skater),
        With<Skater>,
    >,
    hazards: Query<(Entity, &Transform), With<Hazard>>,
    mut progress: ResMut<GameProgress>,
    session: Res<CoopSession>,
    mut world_events: ResMut<PendingWorldEvents>,
    mut next_mode: ResMut<NextState<super::components::GameMode>>,
) {
    let delta = time.delta_secs().min(0.05);
    progress.invulnerable_timer = (progress.invulnerable_timer - delta).max(0.0);
    if progress.invulnerable_timer > 0.0 {
        return;
    }

    'players: for (player_transform, mut velocity, mut skater) in &mut player_query {
        skater.near_miss_cooldown = (skater.near_miss_cooldown - delta).max(0.0);
        for (entity, hazard_transform) in &hazards {
            let horizontal_gap =
                (player_transform.translation.x - hazard_transform.translation.x).abs();
            let lane_gap =
                (player_transform.translation.z - hazard_transform.translation.z).abs();
            let has_jumped_over = player_transform.translation.y > 1.90;

            if horizontal_gap < 1.65
                && horizontal_gap >= 0.92
                && lane_gap < 0.92
                && has_jumped_over
                && skater.near_miss_cooldown <= 0.0
            {
                skater.near_miss_cooldown = 1.0;
                progress.near_misses = progress.near_misses.saturating_add(1);
                progress.stunt_bonus = progress.stunt_bonus.saturating_add(175);
                progress.recalculate_score();
            }

            if horizontal_gap < 0.92 && lane_gap < 0.92 && !has_jumped_over {
                commands.entity(entity).despawn();
                commands.spawn((AudioPlayer::new(asset_server.load("audio/impact.wav")), PlaybackSettings::DESPAWN));
                if session.role == SessionRole::Host {
                    push_world_event(&mut world_events, 1, hazard_transform.translation);
                }

                if progress.shield_charges > 0 {
                    progress.shield_charges -= 1;
                    progress.powerup_bonus = progress.powerup_bonus.saturating_add(100);
                    progress.recalculate_score();
                } else {
                    progress.lives = progress.lives.saturating_sub(1);
                }

                progress.invulnerable_timer = 1.15;
                velocity.0.x = (velocity.0.x * 0.42).max(2.4);
                velocity.0.y = 3.0;

                if progress.lives == 0 {
                    progress.finish_run();
                    next_mode.set(super::components::GameMode::Results);
                }
                break 'players;
            }
        }
    }
}

pub fn animate_windmills(
    time: Res<Time>,
    mut rotors: Query<&mut Transform, With<WindmillRotor>>,
) {
    for mut transform in &mut rotors {
        transform.rotate_local_z(time.delta_secs() * 0.55);
    }
}

pub fn animate_powerups(
    time: Res<Time>,
    mut pickups: Query<(&mut Transform, &PowerUp)>,
) {
    let seconds = time.elapsed_secs();
    for (mut transform, powerup) in &mut pickups {
        transform.rotate_y(time.delta_secs() * 1.9);
        transform.translation.y = 1.55 + (seconds * 2.6).sin() * 0.12;
        let pulse = 1.0 + (seconds * 3.2).sin() * 0.06;
        transform.scale = Vec3::splat(1.25 * pulse);
        let _ = powerup.0;
    }
}

pub fn collect_powerups(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    player_query: Query<&Transform, With<Skater>>,
    pickups: Query<(Entity, &Transform, &PowerUp)>,
    mut progress: ResMut<GameProgress>,
    session: Res<CoopSession>,
    mut world_events: ResMut<PendingWorldEvents>,
 ) {
    let mut played_sound = false;
    for (entity, transform, powerup) in &pickups {
        let collected = player_query.iter().any(|player| {
            let origin = player.translation + Vec3::new(0.0, 1.2, 0.0);
            origin.distance_squared(transform.translation) <= 4.0
        });
        if !collected {
            continue;
        }

        commands.entity(entity).despawn();
        if !played_sound {
            commands.spawn((AudioPlayer::new(asset_server.load("audio/boost.wav")), PlaybackSettings::DESPAWN));
            played_sound = true;
        }
        if session.role == SessionRole::Host {
            push_world_event(&mut world_events, 2, transform.translation);
        }

        match powerup.0 {
            PowerUpKind::Shield => {
                progress.shield_charges = progress.shield_charges.saturating_add(1).min(3);
            }
            PowerUpKind::Magnet => {
                progress.magnet_timer = progress.magnet_timer.max(12.0);
            }
            PowerUpKind::Boost => {
                progress.boost_timer = progress.boost_timer.max(6.0);
            }
        }
        progress.advance_challenge(ChallengeKind::CollectPowerUps, 1);
        progress.powerup_bonus = progress.powerup_bonus.saturating_add(75);
        progress.recalculate_score();
    }
}

pub fn animate_apples(
    time: Res<Time>,
    mut apples: Query<(&mut Transform, Option<&GoldenApple>), With<Apple>>,
) {
    let seconds = time.elapsed_secs();
    for (mut transform, golden) in &mut apples {
        transform.rotate_y(time.delta_secs() * if golden.is_some() { 2.5 } else { 1.8 });
        if golden.is_some() {
            let pulse = 1.12 + (seconds * 4.0 + transform.translation.x).sin() * 0.08;
            transform.scale = Vec3::splat(pulse);
        }
    }
}

pub fn collect_apples(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    player_query: Query<&Transform, With<Skater>>,
    apple_query: Query<(Entity, &Transform, Option<&GoldenApple>), With<Apple>>,
    mut progress: ResMut<GameProgress>,
    session: Res<CoopSession>,
    mut world_events: ResMut<PendingWorldEvents>,
) {
    let mut played_sound = false;
    let pickup_range = if progress.magnet_timer > 0.0 { 4.2 } else { 1.15 };
    let pickup_range_squared = pickup_range * pickup_range;

    for (entity, apple_transform, golden) in &apple_query {
        let collected = player_query.iter().any(|player| {
            let origin = player.translation + Vec3::new(0.0, 1.25, 0.0);
            origin.distance_squared(apple_transform.translation) < pickup_range_squared
        });
        if !collected {
            continue;
        }

        commands.entity(entity).despawn();
        if !played_sound {
            let sound = if golden.is_some() { "audio/boost.wav" } else { "audio/apple.wav" };
            commands.spawn((AudioPlayer::new(asset_server.load(sound)), PlaybackSettings::DESPAWN));
            played_sound = true;
        }
        if session.role == SessionRole::Host {
            push_world_event(
                &mut world_events,
                if golden.is_some() { 3 } else { 0 },
                apple_transform.translation,
            );
        }

        progress.combo = if progress.combo_timer > 0.0 {
            progress.combo.saturating_add(1).min(10)
        } else {
            1
        };
        progress.combo_timer = 2.8;
        progress.combo_bonus = progress.combo_bonus
            .saturating_add(25_u32.saturating_mul(progress.combo as u32));

        if golden.is_some() {
            progress.apples = progress.apples.saturating_add(5);
            progress.golden_apples = progress.golden_apples.saturating_add(1);
            progress.golden_bonus = progress.golden_bonus.saturating_add(750);
            progress.advance_challenge(ChallengeKind::CollectApples, 5);
        } else {
            progress.apples = progress.apples.saturating_add(1);
            progress.advance_challenge(ChallengeKind::CollectApples, 1);
        }
        progress.recalculate_score();
    }
}
