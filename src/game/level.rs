use avian3d::prelude::{Collider, RigidBody};
use bevy::prelude::*;

use super::components::{Apple, GameEntity, GameProgress, Skater};

pub fn setup_level(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut progress: ResMut<GameProgress>,
) {
    progress.apples = 0;
    progress.total_apples = 16;

    let grass = materials.add(StandardMaterial {
        base_color: Color::srgb(0.31, 0.56, 0.25),
        perceptual_roughness: 0.98,
        ..default()
    });
    let grass_light = materials.add(Color::srgb(0.43, 0.67, 0.32));
    let road = materials.add(StandardMaterial {
        base_color: Color::srgb(0.62, 0.47, 0.29),
        perceptual_roughness: 0.96,
        ..default()
    });
    let road_edge = materials.add(Color::srgb(0.97, 0.78, 0.36));
    let wood = materials.add(StandardMaterial {
        base_color: Color::srgb(0.43, 0.25, 0.14),
        perceptual_roughness: 0.86,
        ..default()
    });
    let wood_light = materials.add(Color::srgb(0.72, 0.49, 0.25));
    let apple_red = materials.add(StandardMaterial {
        base_color: Color::srgb(0.83, 0.16, 0.10),
        perceptual_roughness: 0.34,
        ..default()
    });
    let apple_green = materials.add(Color::srgb(0.54, 0.78, 0.18));
    let leaf = materials.add(Color::srgb(0.13, 0.42, 0.16));
    let bark = materials.add(Color::srgb(0.32, 0.19, 0.12));
    let canopy = materials.add(Color::srgb(0.18, 0.46, 0.20));
    let canopy_light = materials.add(Color::srgb(0.35, 0.65, 0.26));
    let flower_yellow = materials.add(Color::srgb(0.98, 0.79, 0.25));
    let flower_white = materials.add(Color::srgb(0.98, 0.94, 0.81));

    commands.spawn((
        Name::new("Orchard ground"),
        Mesh3d(meshes.add(Cuboid::new(190.0, 0.5, 34.0))),
        MeshMaterial3d(grass.clone()),
        Transform::from_xyz(75.0, -0.25, 0.0),
        RigidBody::Static,
        Collider::cuboid(190.0, 0.5, 34.0),
        GameEntity,
    ));
    commands.spawn((
        Name::new("Golden orchard track"),
        Mesh3d(meshes.add(Cuboid::new(190.0, 0.10, 8.0))),
        MeshMaterial3d(road.clone()),
        Transform::from_xyz(75.0, 0.055, 0.0),
        GameEntity,
    ));

    // Painted lane edges and little centre dashes.
    for z in [-3.88, 3.88] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(190.0, 0.10, 0.16))),
            MeshMaterial3d(road_edge.clone()),
            Transform::from_xyz(75.0, 0.12, z),
            GameEntity,
        ));
    }
    let dash_mesh = meshes.add(Cuboid::new(2.7, 0.025, 0.11));
    let dash_material = materials.add(Color::srgb(0.97, 0.88, 0.62));
    for x in (0..27).map(|index| index as f32 * 6.6 - 7.0) {
        commands.spawn((
            Mesh3d(dash_mesh.clone()),
            MeshMaterial3d(dash_material.clone()),
            Transform::from_xyz(x, 0.12, 0.0),
            GameEntity,
        ));
    }

    // Rolling hills, placed well behind the playable road.
    let hill_mesh = meshes.add(Sphere::new(1.0).mesh().uv(20, 14));
    for (x, z, scale, material) in [
        (10.0, -18.0, Vec3::new(17.0, 5.0, 7.0), grass_light.clone()),
        (37.0, -20.0, Vec3::new(19.0, 6.0, 8.0), canopy_light.clone()),
        (66.0, -18.0, Vec3::new(21.0, 5.5, 7.0), grass_light.clone()),
        (92.0, -17.0, Vec3::new(18.0, 5.0, 7.0), canopy.clone()),
    ] {
        commands.spawn((
            Mesh3d(hill_mesh.clone()),
            MeshMaterial3d(material),
            Transform::from_xyz(x, -0.6, z).with_scale(scale),
            GameEntity,
        ));
    }

    // Orchard trees are grouped under a single entity each to keep the scene tidy.
    let trunk_mesh = meshes.add(Cylinder::new(0.23, 2.35));
    let canopy_mesh = meshes.add(Sphere::new(1.0).mesh().uv(18, 12));
    for (x, z, scale) in [
        (4.0, -9.0, 0.9),
        (16.0, 10.0, 1.0),
        (28.0, -10.0, 1.1),
        (43.0, 10.0, 1.0),
        (58.0, -10.0, 0.95),
        (73.0, 10.0, 1.15),
        (88.0, -10.0, 0.95),
        (103.0, 9.0, 1.05),
    ] {
        let tree = commands
            .spawn((
                Transform::from_xyz(x, 0.0, z).with_scale(Vec3::splat(scale)),
                Visibility::default(),
                GameEntity,
            ))
            .id();
        commands.entity(tree).with_children(|parent| {
            parent.spawn((
                Mesh3d(trunk_mesh.clone()),
                MeshMaterial3d(bark.clone()),
                Transform::from_xyz(0.0, 1.18, 0.0),
            ));
            for (offset, size, material) in [
                (Vec3::new(0.0, 2.65, 0.0), Vec3::splat(1.35), canopy.clone()),
                (Vec3::new(0.78, 2.35, 0.18), Vec3::splat(0.83), canopy_light.clone()),
                (Vec3::new(-0.72, 2.32, -0.12), Vec3::splat(0.90), canopy.clone()),
                (Vec3::new(0.03, 3.35, -0.05), Vec3::splat(0.76), canopy_light.clone()),
            ] {
                parent.spawn((
                    Mesh3d(canopy_mesh.clone()),
                    MeshMaterial3d(material),
                    Transform::from_translation(offset).with_scale(size),
                ));
            }
        });
    }

    // Picket fence sections on both sides of the route.
    for z in [-6.0, 6.0] {
        for x in (0..17).map(|index| index as f32 * 6.2 + 2.0) {
            let fence = commands
                .spawn((
                    Transform::from_xyz(x, 0.0, z),
                    Visibility::default(),
                    GameEntity,
                ))
                .id();
            commands.entity(fence).with_children(|parent| {
                for post_x in [-2.7, 2.7] {
                    parent.spawn((
                        Mesh3d(meshes.add(Cuboid::new(0.16, 0.84, 0.16))),
                        MeshMaterial3d(wood.clone()),
                        Transform::from_xyz(post_x, 0.42, 0.0),
                    ));
                    parent.spawn((
                        Mesh3d(meshes.add(Cone::new(0.13, 0.20))),
                        MeshMaterial3d(wood_light.clone()),
                        Transform::from_xyz(post_x, 0.93, 0.0),
                    ));
                }
                for y in [0.30, 0.68] {
                    parent.spawn((
                        Mesh3d(meshes.add(Cuboid::new(5.6, 0.12, 0.12))),
                        MeshMaterial3d(wood_light.clone()),
                        Transform::from_xyz(0.0, y, 0.0),
                    ));
                }
            });
        }
    }

    // Wooden crates are solid obstacles with a few bright trim boards.
    for (x, height) in [
        (23.0, 0.72),
        (37.0, 0.88),
        (53.0, 0.66),
        (69.0, 0.82),
        (84.0, 0.74),
    ] {
        let crate_entity = commands
            .spawn((
                Name::new("Orchard crate"),
                Transform::from_xyz(x, height * 0.5 + 0.12, 0.0),
                Visibility::default(),
                RigidBody::Static,
                Collider::cuboid(1.30, height, 1.55),
                GameEntity,
            ))
            .id();
        commands.entity(crate_entity).with_children(|parent| {
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.30, height, 1.55))),
                MeshMaterial3d(wood.clone()),
            ));
            for z in [-0.41, 0.41] {
                parent.spawn((
                    Mesh3d(meshes.add(Cuboid::new(1.36, 0.10, 0.12))),
                    MeshMaterial3d(wood_light.clone()),
                    Transform::from_xyz(0.0, 0.0, z),
                ));
            }
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.10, height + 0.05, 0.08))),
                MeshMaterial3d(wood_light.clone()),
                Transform::from_xyz(0.0, 0.0, 0.80),
            ));
        });
    }

    // A timber ramp gives the early section a more playful rhythm.
    commands.spawn((
        Name::new("Orchard jump ramp"),
        Mesh3d(meshes.add(Cuboid::new(5.2, 0.35, 4.5))),
        MeshMaterial3d(wood_light.clone()),
        Transform::from_xyz(11.0, 0.30, 0.0)
            .with_rotation(Quat::from_rotation_z(0.12)),
        RigidBody::Static,
        Collider::cuboid(5.2, 0.35, 4.5),
        GameEntity,
    ));

    // Shrubs and flowers add color to the near roadside without cluttering the track.
    let bush_mesh = meshes.add(Sphere::new(1.0).mesh().uv(14, 10));
    for x in (0..22).map(|index| index as f32 * 5.2 + 1.0) {
        for z in [-5.0, 5.0] {
            let bush = commands
                .spawn((
                    Transform::from_xyz(x, 0.30, z),
                    Visibility::default(),
                    GameEntity,
                ))
                .id();
            commands.entity(bush).with_children(|parent| {
                parent.spawn((
                    Mesh3d(bush_mesh.clone()),
                    MeshMaterial3d(canopy_light.clone()),
                    Transform::from_scale(Vec3::new(0.52, 0.44, 0.50)),
                ));
                parent.spawn((
                    Mesh3d(bush_mesh.clone()),
                    MeshMaterial3d(canopy.clone()),
                    Transform::from_xyz(0.34, 0.05, 0.12)
                        .with_scale(Vec3::splat(0.35)),
                ));
            });
            for (side, petal) in [
                (-1.0, flower_yellow.clone()),
                (1.0, flower_white.clone()),
            ] {
                commands.spawn((
                    Mesh3d(bush_mesh.clone()),
                    MeshMaterial3d(petal),
                    Transform::from_xyz(x + 0.20, 0.42, z + side * 0.35)
                        .with_scale(Vec3::splat(0.10)),
                    GameEntity,
                ));
            }
        }
    }

    // Apple pickups are arranged in gentle arcs over the track and obstacles.
    let apple_mesh = meshes.add(Sphere::new(0.34).mesh().uv(24, 16));
    let stem_mesh = meshes.add(Capsule3d::new(0.025, 0.13));
    let leaf_mesh = meshes.add(Sphere::new(0.12).mesh().uv(12, 8));
    let pickup_positions = [
        (5.0, 1.55),
        (8.0, 1.70),
        (15.0, 2.05),
        (18.0, 2.45),
        (27.0, 1.75),
        (31.0, 2.35),
        (34.0, 2.65),
        (44.0, 1.72),
        (48.0, 2.30),
        (57.0, 1.78),
        (61.0, 2.45),
        (65.0, 2.70),
        (75.0, 1.76),
        (79.0, 2.40),
        (90.0, 1.78),
        (95.0, 2.32),
    ];
    for (x, y) in pickup_positions {
        let apple = commands
            .spawn((
                Name::new("Apple pickup"),
                Mesh3d(apple_mesh.clone()),
                MeshMaterial3d(if x as i32 % 2 == 0 {
                    apple_red.clone()
                } else {
                    apple_green.clone()
                }),
                Transform::from_xyz(x, y, 0.0),
                Apple,
                GameEntity,
            ))
            .id();
        commands.entity(apple).with_children(|parent| {
            parent.spawn((
                Mesh3d(stem_mesh.clone()),
                MeshMaterial3d(bark.clone()),
                Transform::from_xyz(0.0, 0.36, 0.0),
            ));
            parent.spawn((
                Mesh3d(leaf_mesh.clone()),
                MeshMaterial3d(leaf.clone()),
                Transform::from_xyz(0.13, 0.37, 0.0)
                    .with_scale(Vec3::new(1.0, 0.34, 0.70))
                    .with_rotation(Quat::from_rotation_z(-0.32)),
            ));
        });
    }

    // Distant orchard clouds.
    let cloud = meshes.add(Sphere::new(1.0).mesh().uv(16, 12));
    let cloud_material = materials.add(Color::srgb(0.97, 0.97, 0.90));
    for (x, y, z, scale) in [
        (16.0, 7.4, -20.0, Vec3::new(2.6, 0.65, 0.9)),
        (48.0, 6.6, -19.0, Vec3::new(3.2, 0.75, 1.0)),
        (80.0, 7.7, -21.0, Vec3::new(2.8, 0.72, 0.95)),
    ] {
        commands.spawn((
            Mesh3d(cloud.clone()),
            MeshMaterial3d(cloud_material.clone()),
            Transform::from_xyz(x, y, z).with_scale(scale),
            GameEntity,
        ));
    }

    commands.spawn((
        DirectionalLight {
            illuminance: 12_500.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(
            EulerRot::XYZ,
            -0.82,
            -0.55,
            0.0,
        )),
        GameEntity,
    ));
}

pub fn animate_apples(time: Res<Time>, mut apples: Query<&mut Transform, With<Apple>>) {
    for mut transform in &mut apples {
        transform.rotate_y(time.delta_secs() * 1.8);
    }
}

pub fn collect_apples(
    mut commands: Commands,
    player_query: Query<&Transform, With<Skater>>,
    apple_query: Query<(Entity, &Transform), With<Apple>>,
    mut progress: ResMut<GameProgress>,
) {
    let Some(player_transform) = player_query.iter().next() else {
        return;
    };

    let pickup_origin = player_transform.translation + Vec3::new(0.0, 1.25, 0.0);
    for (entity, apple_transform) in &apple_query {
        if pickup_origin.distance_squared(apple_transform.translation) < 1.05 * 1.05 {
            commands.entity(entity).despawn();
            progress.apples += 1;
        }
    }
}
