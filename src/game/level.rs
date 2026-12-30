use avian3d::prelude::{Collider, RigidBody};
use bevy::prelude::*;

use super::components::{Apple, GameProgress, Skater};

pub fn setup_level(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let grass = materials.add(Color::srgb(0.32, 0.59, 0.25));
    let road = materials.add(Color::srgb(0.62, 0.48, 0.31));
    let road_edge = materials.add(Color::srgb(0.94, 0.78, 0.34));
    let crate_material = materials.add(Color::srgb(0.48, 0.29, 0.15));
    let crate_trim = materials.add(Color::srgb(0.72, 0.52, 0.28));
    let apple_material = materials.add(Color::srgb(0.48, 0.78, 0.18));
    let leaf_material = materials.add(Color::srgb(0.12, 0.42, 0.16));
    let trunk_material = materials.add(Color::srgb(0.36, 0.22, 0.12));
    let canopy_material = materials.add(Color::srgb(0.20, 0.51, 0.22));

    // Broad grassy base with a long dirt-colored skating route on top.
    commands.spawn((
        Name::new("Course ground"),
        Mesh3d(meshes.add(Cuboid::new(190.0, 1.0, 28.0))),
        MeshMaterial3d(grass),
        Transform::from_xyz(75.0, -0.5, 0.0),
        RigidBody::Static,
        Collider::cuboid(190.0, 1.0, 28.0),
    ));

    commands.spawn((
        Name::new("Skating route"),
        Mesh3d(meshes.add(Cuboid::new(190.0, 0.08, 9.0))),
        MeshMaterial3d(road),
        Transform::from_xyz(75.0, 0.025, 0.0),
    ));

    for z in [-4.25, 4.25] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(190.0, 0.10, 0.18))),
            MeshMaterial3d(road_edge.clone()),
            Transform::from_xyz(75.0, 0.08, z),
        ));
    }

    // Dashed centre markings.
    let dash_mesh = meshes.add(Cuboid::new(3.2, 0.025, 0.10));
    let dash_material = materials.add(Color::srgb(0.97, 0.88, 0.60));
    for x in (0..24).map(|index| index as f32 * 7.0 - 8.0) {
        commands.spawn((
            Mesh3d(dash_mesh.clone()),
            MeshMaterial3d(dash_material.clone()),
            Transform::from_xyz(x, 0.082, 0.0),
        ));
    }

    // A ramp and a few low obstacles give the first course a jump rhythm.
    commands.spawn((
        Name::new("Warm-up ramp"),
        Mesh3d(meshes.add(Cuboid::new(5.0, 0.30, 5.0))),
        MeshMaterial3d(crate_trim.clone()),
        Transform::from_xyz(12.0, 0.34, 0.0)
            .with_rotation(Quat::from_rotation_z(0.12)),
        RigidBody::Static,
        Collider::cuboid(5.0, 0.30, 5.0),
    ));

    for (x, height) in [(24.0, 0.55), (38.0, 0.72), (53.0, 0.48), (68.0, 0.78)] {
        commands.spawn((
            Name::new("Jump crate"),
            Mesh3d(meshes.add(Cuboid::new(1.25, height, 1.6))),
            MeshMaterial3d(crate_material.clone()),
            Transform::from_xyz(x, height * 0.5 + 0.05, 0.0),
            RigidBody::Static,
            Collider::cuboid(1.25, height, 1.6),
        ));
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(1.32, 0.10, 1.68))),
            MeshMaterial3d(crate_trim.clone()),
            Transform::from_xyz(x, height + 0.10, 0.0),
        ));
    }

    // Collectibles are intentionally placed in simple lines and over obstacles.
    let apple_mesh = meshes.add(Sphere::default().mesh().uv(20, 14));
    let leaf_mesh = meshes.add(Cuboid::new(0.12, 0.05, 0.06));
    let pickup_positions = [
        (5.0, 1.45),
        (8.0, 1.55),
        (16.0, 2.15),
        (20.0, 2.35),
        (29.0, 1.65),
        (34.0, 1.75),
        (43.0, 2.15),
        (49.0, 1.55),
        (59.0, 2.20),
        (64.0, 2.35),
        (75.0, 1.65),
        (80.0, 1.85),
    ];

    for (x, y) in pickup_positions {
        let apple = commands
            .spawn((
                Name::new("Apple pickup"),
                Mesh3d(apple_mesh.clone()),
                MeshMaterial3d(apple_material.clone()),
                Transform::from_xyz(x, y, 0.0).with_scale(Vec3::splat(0.40)),
                Apple,
            ))
            .id();

        commands.entity(apple).with_children(|parent| {
            parent.spawn((
                Mesh3d(leaf_mesh.clone()),
                MeshMaterial3d(leaf_material.clone()),
                Transform::from_xyz(0.08, 0.43, 0.0)
                    .with_rotation(Quat::from_rotation_z(-0.35)),
            ));
        });
    }

    // Simple low-poly trees provide a countryside silhouette without external assets.
    let trunk_mesh = meshes.add(Cylinder::new(0.24, 2.0));
    let canopy_mesh = meshes.add(Sphere::default().mesh().uv(16, 12));
    for x in [7.0, 19.0, 32.0, 46.0, 61.0, 78.0, 93.0, 109.0] {
        for z in [-8.5, 8.5] {
            commands.spawn((
                Mesh3d(trunk_mesh.clone()),
                MeshMaterial3d(trunk_material.clone()),
                Transform::from_xyz(x, 1.0, z),
            ));
            commands.spawn((
                Mesh3d(canopy_mesh.clone()),
                MeshMaterial3d(canopy_material.clone()),
                Transform::from_xyz(x, 2.35, z)
                    .with_scale(Vec3::new(1.8, 1.5, 1.6)),
            ));
        }
    }

    commands.spawn((
        DirectionalLight {
            illuminance: 12_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(
            EulerRot::XYZ,
            -0.85,
            -0.55,
            0.0,
        )),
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

    let pickup_radius_squared = 1.25 * 1.25;
    for (entity, apple_transform) in &apple_query {
        if player_transform
            .translation
            .distance_squared(apple_transform.translation)
            < pickup_radius_squared
        {
            commands.entity(entity).despawn();
            progress.apples += 1;
        }
    }
}
