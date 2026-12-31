use avian3d::prelude::{Collider, LinearVelocity, LockedAxes, RigidBody};
use bevy::prelude::*;

use super::components::{GameEntity, Skater, WheelVisual};

pub fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let player = commands
        .spawn((
            Name::new("Granny Green"),
            Skater {
                cruise_speed: 6.5,
                boost_speed: 9.2,
                brake_speed: 3.4,
                acceleration: 8.0,
                jump_impulse: 8.8,
            },
            RigidBody::Dynamic,
            Collider::capsule(0.37, 0.64),
            LockedAxes::new()
                .lock_rotation_x()
                .lock_rotation_y()
                .lock_rotation_z(),
            LinearVelocity(Vec3::new(6.5, 0.0, 0.0)),
            Transform::from_xyz(-2.0, 0.69, 0.0),
            GameEntity,
        ))
        .id();

    spawn_granny_visuals(&mut commands, player, &mut meshes, &mut materials);
}

/// Builds the original Granny Green character from reusable stylized 3D pieces.
/// The face points along +X, which is the direction of travel in the side-on course.
pub fn spawn_granny_visuals(
    commands: &mut Commands,
    parent_entity: Entity,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let skin = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.70, 0.54),
        perceptual_roughness: 0.78,
        ..default()
    });
    let coat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.19, 0.48, 0.23),
        perceptual_roughness: 0.86,
        ..default()
    });
    let coat_light = materials.add(Color::srgb(0.34, 0.67, 0.30));
    let skirt_material = materials.add(Color::srgb(0.14, 0.39, 0.19));
    let apron = materials.add(Color::srgb(0.96, 0.91, 0.75));
    let scarf = materials.add(StandardMaterial {
        base_color: Color::srgb(0.98, 0.68, 0.16),
        perceptual_roughness: 0.62,
        ..default()
    });
    let hair = materials.add(StandardMaterial {
        base_color: Color::srgb(0.91, 0.91, 0.82),
        perceptual_roughness: 0.92,
        ..default()
    });
    let hair_shadow = materials.add(Color::srgb(0.70, 0.72, 0.65));
    let glasses = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.19, 0.09),
        metallic: 0.55,
        perceptual_roughness: 0.32,
        ..default()
    });
    let eye_white = materials.add(Color::srgb(0.99, 0.97, 0.88));
    let pupil = materials.add(Color::srgb(0.075, 0.10, 0.075));
    let mouth = materials.add(Color::srgb(0.62, 0.19, 0.17));
    let boot = materials.add(StandardMaterial {
        base_color: Color::srgb(0.26, 0.15, 0.10),
        perceptual_roughness: 0.48,
        ..default()
    });
    let boot_trim = materials.add(Color::srgb(0.92, 0.72, 0.27));
    let wheel = materials.add(StandardMaterial {
        base_color: Color::srgb(0.10, 0.12, 0.12),
        metallic: 0.18,
        perceptual_roughness: 0.50,
        ..default()
    });
    let wheel_hub = materials.add(Color::srgb(0.91, 0.73, 0.30));
    let button_gold = materials.add(Color::srgb(0.98, 0.75, 0.28));

    let sphere = meshes.add(Sphere::new(1.0).mesh().uv(24, 16));
    let torso_mesh = meshes.add(Capsule3d::new(0.34, 0.48));
    let arm_mesh = meshes.add(Capsule3d::new(0.095, 0.32));
    let leg_mesh = meshes.add(Capsule3d::new(0.105, 0.34));
    let skirt_mesh = meshes.add(Cone::new(0.46, 0.54));
    let glasses_ring = meshes.add(Torus::new(0.115, 0.019));
    let necklace_mesh = meshes.add(Torus::new(0.24, 0.025));
    let wheel_mesh = meshes.add(Cylinder::new(0.115, 0.09));
    let apron_mesh = meshes.add(Cuboid::new(0.08, 0.45, 0.29));
    let pocket_mesh = meshes.add(Cuboid::new(0.09, 0.15, 0.16));
    let boot_mesh = meshes.add(Cuboid::new(0.57, 0.21, 0.34));
    let boot_sole_mesh = meshes.add(Cuboid::new(0.57, 0.06, 0.35));
    let scarf_tail_mesh = meshes.add(Cuboid::new(0.22, 0.52, 0.12));

    commands.entity(parent_entity).with_children(|container| {
        container
            .spawn((
                Transform::from_xyz(0.0, -0.69, 0.0),
                Visibility::default(),
            ))
            .with_children(|parent| {
        parent.spawn((
            Mesh3d(skirt_mesh.clone()),
            MeshMaterial3d(skirt_material.clone()),
            Transform::from_xyz(-0.04, 0.91, 0.0),
        ));
        parent.spawn((
            Mesh3d(torso_mesh.clone()),
            MeshMaterial3d(coat.clone()),
            Transform::from_xyz(-0.02, 1.29, 0.0)
                .with_scale(Vec3::new(0.92, 1.02, 0.90)),
        ));
        parent.spawn((
            Mesh3d(apron_mesh.clone()),
            MeshMaterial3d(apron.clone()),
            Transform::from_xyz(0.32, 1.20, 0.0),
        ));
        parent.spawn((
            Mesh3d(pocket_mesh.clone()),
            MeshMaterial3d(apron.clone()),
            Transform::from_xyz(0.38, 1.01, 0.0),
        ));

        for y in [1.39, 1.20, 1.02] {
            parent.spawn((
                Mesh3d(sphere.clone()),
                MeshMaterial3d(button_gold.clone()),
                Transform::from_xyz(0.335, y, -0.11).with_scale(Vec3::splat(0.045)),
            ));
        }
        parent.spawn((
            Mesh3d(necklace_mesh.clone()),
            MeshMaterial3d(button_gold.clone()),
            Transform::from_xyz(0.0, 1.62, 0.0)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        ));

        for side in [-1.0, 1.0] {
            parent.spawn((
                Mesh3d(arm_mesh.clone()),
                MeshMaterial3d(coat_light.clone()),
                Transform::from_xyz(-0.03, 1.31, side * 0.36)
                    .with_rotation(Quat::from_rotation_x(side * 0.48))
                    .with_scale(Vec3::new(1.0, 1.10, 1.0)),
            ));
            parent.spawn((
                Mesh3d(sphere.clone()),
                MeshMaterial3d(skin.clone()),
                Transform::from_xyz(0.22, 1.18, side * 0.43)
                    .with_scale(Vec3::splat(0.12)),
            ));
        }

        for side in [-1.0, 1.0] {
            parent.spawn((
                Mesh3d(leg_mesh.clone()),
                MeshMaterial3d(skin.clone()),
                Transform::from_xyz(-0.06, 0.58, side * 0.18)
                    .with_rotation(Quat::from_rotation_z(-0.06)),
            ));
            parent.spawn((
                Mesh3d(boot_mesh.clone()),
                MeshMaterial3d(boot.clone()),
                Transform::from_xyz(0.06, 0.27, side * 0.19),
            ));
            parent.spawn((
                Mesh3d(boot_sole_mesh.clone()),
                MeshMaterial3d(boot_trim.clone()),
                Transform::from_xyz(0.06, 0.38, side * 0.19),
            ));

            for x in [-0.17, 0.28] {
                parent.spawn((
                    Mesh3d(wheel_mesh.clone()),
                    MeshMaterial3d(wheel.clone()),
                    Transform::from_xyz(x, 0.105, side * 0.27)
                        .with_rotation(Quat::from_rotation_x(
                            std::f32::consts::FRAC_PI_2,
                        )),
                    WheelVisual,
                ));
                parent.spawn((
                    Mesh3d(sphere.clone()),
                    MeshMaterial3d(wheel_hub.clone()),
                    Transform::from_xyz(x, 0.105, side * 0.322)
                        .with_scale(Vec3::splat(0.043)),
                ));
            }
        }

        parent.spawn((
            Mesh3d(sphere.clone()),
            MeshMaterial3d(skin.clone()),
            Transform::from_xyz(0.03, 1.64, 0.0)
                .with_scale(Vec3::new(0.22, 0.19, 0.22)),
        ));
        parent.spawn((
            Mesh3d(sphere.clone()),
            MeshMaterial3d(skin.clone()),
            Transform::from_xyz(0.02, 1.99, 0.0)
                .with_scale(Vec3::new(0.52, 0.58, 0.48)),
        ));

        // White curls and a neat bun make a distinctive grandma silhouette.
        parent.spawn((
            Mesh3d(sphere.clone()),
            MeshMaterial3d(hair.clone()),
            Transform::from_xyz(-0.06, 2.30, 0.0)
                .with_scale(Vec3::new(0.53, 0.30, 0.52)),
        ));
        for (x, y, z, size) in [
            (-0.40, 2.17, -0.30, 0.19),
            (-0.40, 2.17, 0.30, 0.19),
            (-0.12, 2.34, -0.39, 0.16),
            (-0.12, 2.34, 0.39, 0.16),
            (0.12, 2.30, -0.24, 0.15),
            (0.12, 2.30, 0.24, 0.15),
            (-0.43, 2.43, 0.0, 0.19),
        ] {
            parent.spawn((
                Mesh3d(sphere.clone()),
                MeshMaterial3d(hair.clone()),
                Transform::from_xyz(x, y, z).with_scale(Vec3::splat(size)),
            ));
        }
        parent.spawn((
            Mesh3d(sphere.clone()),
            MeshMaterial3d(hair_shadow.clone()),
            Transform::from_xyz(-0.44, 2.35, 0.0)
                .with_scale(Vec3::new(0.21, 0.23, 0.22)),
        ));

        // Big round spectacles, expressive eyes and a tiny nose.
        for side in [-1.0, 1.0] {
            parent.spawn((
                Mesh3d(glasses_ring.clone()),
                MeshMaterial3d(glasses.clone()),
                Transform::from_xyz(0.40, 2.03, side * 0.145)
                    .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
            ));
            parent.spawn((
                Mesh3d(sphere.clone()),
                MeshMaterial3d(eye_white.clone()),
                Transform::from_xyz(0.405, 2.03, side * 0.145)
                    .with_scale(Vec3::new(0.055, 0.075, 0.075)),
            ));
            parent.spawn((
                Mesh3d(sphere.clone()),
                MeshMaterial3d(pupil.clone()),
                Transform::from_xyz(0.452, 2.025, side * 0.145)
                    .with_scale(Vec3::splat(0.037)),
            ));
            parent.spawn((
                Mesh3d(arm_mesh.clone()),
                MeshMaterial3d(hair_shadow.clone()),
                Transform::from_xyz(0.38, 2.17, side * 0.15)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            ));
        }
        parent.spawn((
            Mesh3d(sphere.clone()),
            MeshMaterial3d(skin.clone()),
            Transform::from_xyz(0.49, 1.91, 0.0)
                .with_scale(Vec3::new(0.12, 0.11, 0.11)),
        ));
        parent.spawn((
            Mesh3d(sphere.clone()),
            MeshMaterial3d(mouth.clone()),
            Transform::from_xyz(0.43, 1.77, 0.0)
                .with_scale(Vec3::new(0.035, 0.025, 0.075)),
        ));

        parent.spawn((
            Mesh3d(necklace_mesh.clone()),
            MeshMaterial3d(scarf.clone()),
            Transform::from_xyz(0.0, 1.67, 0.0)
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                .with_scale(Vec3::splat(1.04)),
        ));
        parent.spawn((
            Mesh3d(scarf_tail_mesh.clone()),
            MeshMaterial3d(scarf.clone()),
            Transform::from_xyz(-0.33, 1.42, 0.02)
                .with_rotation(Quat::from_rotation_z(-0.24)),
        ));
            });
    });
}

pub fn drive_player(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut player_query: Query<(&mut Transform, &mut LinearVelocity, &Skater)>,
) {
    let delta = time.delta_secs();

    for (mut transform, mut velocity, skater) in &mut player_query {
        if transform.translation.y < -8.0 {
            transform.translation = Vec3::new(transform.translation.x, 0.69, 0.0);
            velocity.0 = Vec3::new(skater.cruise_speed, 0.0, 0.0);
        }

        let target_speed = if keyboard.pressed(KeyCode::ShiftLeft)
            || keyboard.pressed(KeyCode::ShiftRight)
            || keyboard.pressed(KeyCode::KeyD)
            || keyboard.pressed(KeyCode::ArrowRight)
        {
            skater.boost_speed
        } else if keyboard.pressed(KeyCode::KeyA)
            || keyboard.pressed(KeyCode::ArrowLeft)
        {
            skater.brake_speed
        } else {
            skater.cruise_speed
        };

        let blend = 1.0 - (-skater.acceleration * delta).exp();
        velocity.x += (target_speed - velocity.x) * blend;
        velocity.z = 0.0;

        let grounded = transform.translation.y <= 0.77 && velocity.y <= 0.35;
        if keyboard.just_pressed(KeyCode::Space) && grounded {
            velocity.y = skater.jump_impulse;
        }
    }
}

pub fn spin_wheels(
    time: Res<Time>,
    player_query: Query<&LinearVelocity, With<Skater>>,
    mut wheel_query: Query<&mut Transform, With<WheelVisual>>,
) {
    let speed = player_query
        .iter()
        .next()
        .map_or(0.0, |velocity| velocity.x);

    for mut transform in &mut wheel_query {
        transform.rotate_local_y(-speed * time.delta_secs() * 3.4);
    }
}
