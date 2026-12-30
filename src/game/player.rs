use avian3d::prelude::{Collider, LinearVelocity, LockedAxes, RigidBody};
use bevy::prelude::*;

use super::components::{Skater, WheelVisual};

pub fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let player = commands
        .spawn((
            Name::new("Granny Green"),
            Skater {
                cruise_speed: 5.5,
                boost_speed: 8.0,
                brake_speed: 3.0,
                acceleration: 7.0,
                jump_impulse: 8.0,
            },
            RigidBody::Dynamic,
            Collider::capsule(0.34, 0.55),
            LockedAxes::new()
                .lock_rotation_x()
                .lock_rotation_y()
                .lock_rotation_z(),
            LinearVelocity(Vec3::new(5.5, 0.0, 0.0)),
            Transform::from_xyz(-2.0, 0.9, 0.0),
        ))
        .id();

    let coat = materials.add(Color::srgb(0.18, 0.48, 0.22));
    let coat_light = materials.add(Color::srgb(0.32, 0.68, 0.28));
    let skin = materials.add(Color::srgb(0.96, 0.70, 0.53));
    let hair = materials.add(Color::srgb(0.91, 0.91, 0.84));
    let scarf = materials.add(Color::srgb(0.96, 0.76, 0.22));
    let shoe = materials.add(Color::srgb(0.22, 0.16, 0.13));
    let wheel = materials.add(Color::srgb(0.10, 0.11, 0.12));
    let hub = materials.add(Color::srgb(0.84, 0.83, 0.72));

    let sphere = meshes.add(Sphere::default().mesh().uv(24, 16));
    let wheel_mesh = meshes.add(Cylinder::new(0.17, 0.11));

    commands.entity(player).with_children(|parent| {
        // Green coat and scarf.
        parent.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.62, 0.76, 0.42))),
            MeshMaterial3d(coat.clone()),
            Transform::from_xyz(0.0, 0.02, 0.0),
        ));
        parent.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.48, 0.12, 0.45))),
            MeshMaterial3d(scarf.clone()),
            Transform::from_xyz(0.0, 0.35, 0.03),
        ));

        // Head, face, hair and a little bun.
        parent.spawn((
            Mesh3d(sphere.clone()),
            MeshMaterial3d(skin.clone()),
            Transform::from_xyz(0.02, 0.64, 0.02).with_scale(Vec3::splat(0.62)),
        ));
        parent.spawn((
            Mesh3d(sphere.clone()),
            MeshMaterial3d(hair.clone()),
            Transform::from_xyz(0.02, 0.84, -0.02).with_scale(Vec3::new(0.72, 0.43, 0.68)),
        ));
        parent.spawn((
            Mesh3d(sphere.clone()),
            MeshMaterial3d(hair.clone()),
            Transform::from_xyz(0.30, 0.69, 0.08).with_scale(Vec3::splat(0.25)),
        ));
        parent.spawn((
            Mesh3d(sphere.clone()),
            MeshMaterial3d(skin.clone()),
            Transform::from_xyz(0.13, 0.61, 0.30).with_scale(Vec3::splat(0.12)),
        ));

        // Sleeves.
        parent.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.22, 0.54, 0.25))),
            MeshMaterial3d(coat_light.clone()),
            Transform::from_xyz(-0.39, 0.06, 0.0)
                .with_rotation(Quat::from_rotation_z(-0.28)),
        ));
        parent.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.22, 0.54, 0.25))),
            MeshMaterial3d(coat_light.clone()),
            Transform::from_xyz(0.39, 0.06, 0.0)
                .with_rotation(Quat::from_rotation_z(0.28)),
        ));

        // Boots and two visible roller wheels.
        parent.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.62, 0.18, 0.42))),
            MeshMaterial3d(shoe.clone()),
            Transform::from_xyz(0.10, -0.48, 0.04),
        ));

        for x in [-0.19, 0.34] {
            parent.spawn((
                Mesh3d(wheel_mesh.clone()),
                MeshMaterial3d(wheel.clone()),
                Transform::from_xyz(x, -0.59, 0.22)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                WheelVisual,
            ));
            parent.spawn((
                Mesh3d(sphere.clone()),
                MeshMaterial3d(hub.clone()),
                Transform::from_xyz(x, -0.59, 0.285).with_scale(Vec3::splat(0.10)),
            ));
        }
    });
}

/// Keeps the granny moving while allowing the player to control pace and jumps.
pub fn drive_player(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut player_query: Query<(&mut Transform, &mut LinearVelocity, &Skater)>,
) {
    let delta = time.delta_secs();

    for (mut transform, mut velocity, skater) in &mut player_query {
        // A fall is not allowed to strand the first playable prototype.
        if transform.translation.y < -6.0 {
            transform.translation.y = 1.0;
            velocity.y = 0.0;
        }

        let target_speed = if keyboard.pressed(KeyCode::ShiftLeft)
            || keyboard.pressed(KeyCode::ShiftRight)
        {
            skater.boost_speed
        } else if keyboard.pressed(KeyCode::KeyA)
            || keyboard.pressed(KeyCode::ArrowLeft)
        {
            skater.brake_speed
        } else if keyboard.pressed(KeyCode::KeyD)
            || keyboard.pressed(KeyCode::ArrowRight)
        {
            skater.boost_speed
        } else {
            skater.cruise_speed
        };

        let blend = 1.0 - (-skater.acceleration * delta).exp();
        velocity.x += (target_speed - velocity.x) * blend;
        velocity.z = 0.0;

        let is_grounded = transform.translation.y <= 1.05 && velocity.y <= 0.35;
        if keyboard.just_pressed(KeyCode::Space) && is_grounded {
            velocity.y = skater.jump_impulse;
        }
    }
}

/// Spins the wheel meshes to reinforce the feeling of rolling speed.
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
        transform.rotate_local_y(-speed * time.delta_secs() * 2.8);
    }
}
