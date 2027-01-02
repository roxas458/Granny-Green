use avian3d::prelude::{Collider, LinearVelocity, LockedAxes, RigidBody};
use bevy::prelude::*;

use super::components::{
    GameEntity, GameProgress, GrannyVisualRoot, PlayerSlot, Skater, SkatingLimb, VisualOwner,
    WheelVisual,
};
use super::network::{CoopSession, RemoteInput, SessionRole};

pub fn spawn_player(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    session: Res<CoopSession>,
) {
    let slots: Vec<(u8, f32)> = match session.role {
        SessionRole::Solo => vec![(1, 0.0)],
        SessionRole::Host | SessionRole::Client => vec![(1, -1.2), (2, 1.2)],
    };
    let marker_mesh = meshes.add(Torus::new(0.56, 0.035));
    let host_marker = materials.add(StandardMaterial {
        base_color: Color::srgb(0.38, 0.82, 0.24),
        emissive: Color::srgb(0.10, 0.28, 0.035).into(),
        perceptual_roughness: 0.35,
        ..default()
    });
    let guest_marker = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.78, 0.98),
        emissive: Color::srgb(0.025, 0.20, 0.38).into(),
        perceptual_roughness: 0.30,
        ..default()
    });

    for (slot, lane) in slots {
        let player = commands
            .spawn((
                Name::new(if slot == 1 { "Granny Green — Player 1" } else { "Granny Green — Player 2" }),
                PlayerSlot(slot),
                Skater {
                    cruise_speed: 8.0,
                    boost_speed: 13.0,
                    brake_speed: 3.8,
                    acceleration: 11.0,
                    lane_speed: 5.2,
                    jump_impulse: 9.1,
                    jump_buffer: 0.0,
                    coyote_time: 0.0,
                    near_miss_cooldown: 0.0,
                },
                RigidBody::Dynamic,
                Collider::capsule(0.37, 0.64),
                LockedAxes::new()
                    .lock_rotation_x()
                    .lock_rotation_y()
                    .lock_rotation_z(),
                LinearVelocity(Vec3::new(8.0, 0.0, 0.0)),
                Transform::from_xyz(-2.0, 0.69, lane),
                GameEntity,
            ))
            .id();

        spawn_granny_visuals(&mut commands, player, &mut meshes, &mut materials);

        commands.entity(player).with_children(|parent| {
            parent.spawn((
                Mesh3d(marker_mesh.clone()),
                MeshMaterial3d(if slot == 1 {
                    host_marker.clone()
                } else {
                    guest_marker.clone()
                }),
                Transform::from_xyz(0.0, -0.61, 0.0)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            ));
        });
    }
}

/// Builds Granny Green from original, reusable stylized 3D pieces.
/// The face points along +X, the direction of travel.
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
    let skin_light = materials.add(Color::srgb(1.0, 0.80, 0.66));
    let coat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.13, 0.39, 0.19),
        perceptual_roughness: 0.86,
        ..default()
    });
    let coat_light = materials.add(Color::srgb(0.33, 0.64, 0.28));
    let coat_dark = materials.add(Color::srgb(0.08, 0.25, 0.13));
    let skirt_material = materials.add(Color::srgb(0.12, 0.32, 0.16));
    let apron = materials.add(StandardMaterial {
        base_color: Color::srgb(0.96, 0.91, 0.75),
        perceptual_roughness: 0.92,
        ..default()
    });
    let scarf = materials.add(StandardMaterial {
        base_color: Color::srgb(0.98, 0.66, 0.13),
        perceptual_roughness: 0.62,
        ..default()
    });
    let hair = materials.add(StandardMaterial {
        base_color: Color::srgb(0.94, 0.94, 0.86),
        perceptual_roughness: 0.92,
        ..default()
    });
    let hair_shadow = materials.add(Color::srgb(0.69, 0.72, 0.66));
    let glasses = materials.add(StandardMaterial {
        base_color: Color::srgb(0.30, 0.17, 0.07),
        metallic: 0.55,
        perceptual_roughness: 0.28,
        ..default()
    });
    let eye_white = materials.add(Color::srgb(0.99, 0.97, 0.88));
    let pupil = materials.add(Color::srgb(0.075, 0.10, 0.075));
    let mouth = materials.add(Color::srgb(0.62, 0.19, 0.17));
    let cheek = materials.add(Color::srgb(0.94, 0.42, 0.36));
    let boot = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.13, 0.085),
        perceptual_roughness: 0.48,
        ..default()
    });
    let boot_trim = materials.add(Color::srgb(0.94, 0.72, 0.27));
    let wheel = materials.add(StandardMaterial {
        base_color: Color::srgb(0.075, 0.09, 0.095),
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
    let scarf_ring = meshes.add(Torus::new(0.24, 0.025));
    let wheel_mesh = meshes.add(Cylinder::new(0.115, 0.09));
    let apron_mesh = meshes.add(Cuboid::new(0.08, 0.45, 0.29));
    let pocket_mesh = meshes.add(Cuboid::new(0.09, 0.15, 0.16));
    let boot_mesh = meshes.add(Cuboid::new(0.57, 0.21, 0.34));
    let boot_sole_mesh = meshes.add(Cuboid::new(0.57, 0.06, 0.35));
    let scarf_tail_mesh = meshes.add(Cuboid::new(0.22, 0.52, 0.12));
    let coat_stitch_mesh = meshes.add(Cuboid::new(0.035, 0.48, 0.035));
    let glasses_bridge_mesh = meshes.add(Cuboid::new(0.06, 0.035, 0.08));
    let coat_hem_mesh = meshes.add(Cuboid::new(0.06, 0.06, 0.72));
    let apron_trim_mesh = meshes.add(Cuboid::new(0.06, 0.035, 0.32));
    let eyebrow_mesh = meshes.add(Cuboid::new(0.055, 0.035, 0.13));
    let boot_buckle_mesh = meshes.add(Cuboid::new(0.035, 0.11, 0.15));

    commands.entity(parent_entity).with_children(|container| {
        container
            .spawn((
                Transform::from_xyz(0.0, -0.69, 0.0),
                Visibility::default(),
                GrannyVisualRoot,
                VisualOwner(parent_entity),
            ))
            .with_children(|parent| {
                // Skirt, tailored coat, apron, stitching and brass buttons.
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
                        Transform::from_xyz(0.335, y, -0.11)
                            .with_scale(Vec3::splat(0.045)),
                    ));
                }
                for side in [-1.0, 1.0] {
                    parent.spawn((
                        Mesh3d(coat_stitch_mesh.clone()),
                        MeshMaterial3d(coat_light.clone()),
                        Transform::from_xyz(0.19, 1.29, side * 0.30),
                    ));
                }
                parent.spawn((
                    Mesh3d(scarf_ring.clone()),
                    MeshMaterial3d(button_gold.clone()),
                    Transform::from_xyz(0.0, 1.62, 0.0)
                        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                ));

                // Sleeves and gloves swing gently while skating.
                for side in [-1.0, 1.0] {
                    parent.spawn((
                        Mesh3d(arm_mesh.clone()),
                        MeshMaterial3d(coat_light.clone()),
                        Transform::from_xyz(-0.03, 1.31, side * 0.36)
                            .with_rotation(Quat::from_rotation_x(side * 0.48))
                            .with_scale(Vec3::new(1.0, 1.10, 1.0)),
                        SkatingLimb {
                            phase: if side < 0.0 { 0.0 } else { std::f32::consts::PI },
                            amplitude: 0.20,
                            base_rotation: Quat::from_rotation_x(side * 0.48),
                        },
                        VisualOwner(parent_entity),
                    ));
                    parent.spawn((
                        Mesh3d(sphere.clone()),
                        MeshMaterial3d(skin.clone()),
                        Transform::from_xyz(0.22, 1.18, side * 0.43)
                            .with_scale(Vec3::splat(0.12)),
                    ));
                    // Small brass earrings.
                    parent.spawn((
                        Mesh3d(sphere.clone()),
                        MeshMaterial3d(button_gold.clone()),
                        Transform::from_xyz(0.02, 1.96, side * 0.43)
                            .with_scale(Vec3::splat(0.055)),
                    ));
                }

                // Legs, polished boots and four detailed roller wheels.
                for side in [-1.0, 1.0] {
                    parent.spawn((
                        Mesh3d(leg_mesh.clone()),
                        MeshMaterial3d(skin.clone()),
                        Transform::from_xyz(-0.06, 0.58, side * 0.18)
                            .with_rotation(Quat::from_rotation_z(-0.06)),
                        SkatingLimb {
                            phase: if side < 0.0 { std::f32::consts::PI } else { 0.0 },
                            amplitude: 0.25,
                            base_rotation: Quat::from_rotation_z(-0.06),
                        },
                        VisualOwner(parent_entity),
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
                    parent.spawn((
                        Mesh3d(boot_buckle_mesh.clone()),
                        MeshMaterial3d(button_gold.clone()),
                        Transform::from_xyz(0.24, 0.29, side * 0.365),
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
                            VisualOwner(parent_entity),
                        ));
                        parent.spawn((
                            Mesh3d(sphere.clone()),
                            MeshMaterial3d(wheel_hub.clone()),
                            Transform::from_xyz(x, 0.105, side * 0.322)
                                .with_scale(Vec3::splat(0.043)),
                        ));
                    }
                }

                // Neck, head and fluffy silver hair silhouette.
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
                    (-0.31, 2.49, -0.20, 0.14),
                    (-0.31, 2.49, 0.20, 0.14),
                    (-0.52, 2.31, -0.12, 0.13),
                    (-0.52, 2.31, 0.12, 0.13),
                    (-0.22, 2.52, -0.31, 0.115),
                    (-0.22, 2.52, 0.31, 0.115),
                    (0.04, 2.48, -0.38, 0.105),
                    (0.04, 2.48, 0.38, 0.105),
                    (-0.58, 2.23, -0.22, 0.105),
                    (-0.58, 2.23, 0.22, 0.105),
                ] {
                    parent.spawn((
                        Mesh3d(sphere.clone()),
                        MeshMaterial3d(hair.clone()),
                        Transform::from_xyz(x, y, z).with_scale(Vec3::splat(size)),
                    ));
                }
                // A compact bun at the back completes the hair shape.
                parent.spawn((
                    Mesh3d(sphere.clone()),
                    MeshMaterial3d(hair_shadow.clone()),
                    Transform::from_xyz(-0.48, 2.28, 0.0)
                        .with_scale(Vec3::new(0.22, 0.23, 0.25)),
                ));
                parent.spawn((
                    Mesh3d(sphere.clone()),
                    MeshMaterial3d(hair.clone()),
                    Transform::from_xyz(-0.57, 2.35, 0.0)
                        .with_scale(Vec3::splat(0.19)),
                ));

                // Round spectacles, bridge, lively eyes, cheeks and a smiling mouth.
                for side in [-1.0, 1.0] {
                    parent.spawn((
                        Mesh3d(eyebrow_mesh.clone()),
                        MeshMaterial3d(hair_shadow.clone()),
                        Transform::from_xyz(0.425, 2.145, side * 0.145)
                            .with_rotation(Quat::from_rotation_x(side * 0.10)),
                    ));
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
                        Mesh3d(sphere.clone()),
                        MeshMaterial3d(cheek.clone()),
                        Transform::from_xyz(0.425, 1.88, side * 0.24)
                            .with_scale(Vec3::new(0.028, 0.065, 0.070)),
                    ));
                    parent.spawn((
                        Mesh3d(arm_mesh.clone()),
                        MeshMaterial3d(hair_shadow.clone()),
                        Transform::from_xyz(0.38, 2.17, side * 0.15)
                            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                    ));
                }
                parent.spawn((
                    Mesh3d(glasses_bridge_mesh.clone()),
                    MeshMaterial3d(glasses.clone()),
                    Transform::from_xyz(0.405, 2.03, 0.0),
                ));
                parent.spawn((
                    Mesh3d(sphere.clone()),
                    MeshMaterial3d(skin_light.clone()),
                    Transform::from_xyz(0.49, 1.91, 0.0)
                        .with_scale(Vec3::new(0.12, 0.11, 0.11)),
                ));
                parent.spawn((
                    Mesh3d(sphere.clone()),
                    MeshMaterial3d(mouth.clone()),
                    Transform::from_xyz(0.43, 1.77, 0.0)
                        .with_scale(Vec3::new(0.035, 0.025, 0.075)),
                ));

                // Signature golden scarf and trailing end.
                parent.spawn((
                    Mesh3d(scarf_ring.clone()),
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
                // A little coat hem and apron trim add readable silhouettes.
                parent.spawn((
                    Mesh3d(coat_hem_mesh.clone()),
                    MeshMaterial3d(coat_dark.clone()),
                    Transform::from_xyz(-0.02, 0.70, 0.0),
                ));
                parent.spawn((
                    Mesh3d(apron_trim_mesh.clone()),
                    MeshMaterial3d(button_gold.clone()),
                    Transform::from_xyz(0.37, 0.98, 0.0),
                ));
            });
    });
}

pub fn drive_player(
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut progress: ResMut<GameProgress>,
    session: Res<CoopSession>,
    remote_input: Res<RemoteInput>,
    mut player_query: Query<(&PlayerSlot, &mut Transform, &mut LinearVelocity, &mut Skater)>,
) {
    let delta = time.delta_secs().min(0.05);

    // The host owns shared timers and run progression. Clients receive them in snapshots.
    if session.role != SessionRole::Client {
        progress.magnet_timer = (progress.magnet_timer - delta).max(0.0);
        progress.boost_timer = (progress.boost_timer - delta).max(0.0);
        progress.combo_timer = (progress.combo_timer - delta).max(0.0);
        if progress.combo_timer <= 0.0 {
            progress.combo = 0;
        }
    }

    for (slot, mut transform, mut velocity, mut skater) in &mut player_query {
        // Player 1 is remote on a joining client. Its transform comes from the host.
        if session.role == SessionRole::Client && slot.0 == 1 {
            continue;
        }

        let (lane_up, lane_down, accelerating, braking, boosting, jump_pressed) =
            match session.role {
                SessionRole::Solo => (
                    keyboard.pressed(KeyCode::KeyW) || keyboard.pressed(KeyCode::ArrowUp),
                    keyboard.pressed(KeyCode::KeyS) || keyboard.pressed(KeyCode::ArrowDown),
                    keyboard.pressed(KeyCode::KeyD) || keyboard.pressed(KeyCode::ArrowRight),
                    keyboard.pressed(KeyCode::KeyA) || keyboard.pressed(KeyCode::ArrowLeft),
                    keyboard.pressed(KeyCode::ShiftLeft) || keyboard.pressed(KeyCode::ShiftRight),
                    keyboard.just_pressed(KeyCode::Space),
                ),
                SessionRole::Host if slot.0 == 1 => (
                    keyboard.pressed(KeyCode::KeyW),
                    keyboard.pressed(KeyCode::KeyS),
                    keyboard.pressed(KeyCode::KeyD),
                    keyboard.pressed(KeyCode::KeyA),
                    keyboard.pressed(KeyCode::ShiftLeft),
                    keyboard.just_pressed(KeyCode::Space),
                ),
                SessionRole::Host => (
                    remote_input.lane_up,
                    remote_input.lane_down,
                    remote_input.accelerate,
                    remote_input.brake,
                    remote_input.boost,
                    remote_input.jump,
                ),
                SessionRole::Client => (
                    keyboard.pressed(KeyCode::ArrowUp),
                    keyboard.pressed(KeyCode::ArrowDown),
                    keyboard.pressed(KeyCode::ArrowRight),
                    keyboard.pressed(KeyCode::ArrowLeft),
                    keyboard.pressed(KeyCode::ShiftRight),
                    keyboard.just_pressed(KeyCode::Enter),
                ),
            };

        if transform.translation.y < -8.0 {
            transform.translation.y = 0.69;
            transform.translation.z = if session.role == SessionRole::Solo {
                0.0
            } else if slot.0 == 1 {
                -1.2
            } else {
                1.2
            };
            velocity.0 = Vec3::new(skater.cruise_speed, 0.0, 0.0);
            skater.coyote_time = 0.0;
            skater.jump_buffer = 0.0;
        }

        let boosting = boosting || progress.boost_timer > 0.0;
        let difficulty_speed = (progress.distance / 250.0).floor().min(8.0) * 0.20;
        let target_speed = if braking {
            skater.brake_speed
        } else if boosting {
            skater.boost_speed + difficulty_speed
        } else if accelerating {
            skater.cruise_speed + 1.8 + difficulty_speed
        } else {
            skater.cruise_speed + difficulty_speed
        };

        let blend = 1.0 - (-skater.acceleration * delta).exp();
        velocity.x += (target_speed - velocity.x) * blend;

        let lane_axis = lane_down as i8 as f32 - lane_up as i8 as f32;
        let target_lateral_speed = lane_axis * skater.lane_speed;
        velocity.z += (target_lateral_speed - velocity.z) * (1.0 - (-12.0 * delta).exp());

        if transform.translation.z < -3.0 {
            transform.translation.z = -3.0;
            if velocity.z < 0.0 {
                velocity.z = 0.0;
            }
        } else if transform.translation.z > 3.0 {
            transform.translation.z = 3.0;
            if velocity.z > 0.0 {
                velocity.z = 0.0;
            }
        }

        let grounded = transform.translation.y <= 0.77 && velocity.y <= 0.35;
        if grounded {
            skater.coyote_time = 0.13;
        } else {
            skater.coyote_time = (skater.coyote_time - delta).max(0.0);
        }

        if jump_pressed {
            skater.jump_buffer = 0.16;
        } else {
            skater.jump_buffer = (skater.jump_buffer - delta).max(0.0);
        }

        if skater.jump_buffer > 0.0 && skater.coyote_time > 0.0 {
            velocity.y = skater.jump_impulse;
            skater.jump_buffer = 0.0;
            skater.coyote_time = 0.0;
        }
    }
}

pub fn spin_wheels(
    time: Res<Time>,
    player_query: Query<&LinearVelocity, With<Skater>>,
    mut wheel_query: Query<(&VisualOwner, &mut Transform), With<WheelVisual>>,
) {
    for (owner, mut transform) in &mut wheel_query {
        let speed = player_query.get(owner.0).map_or(0.0, |velocity| velocity.x);
        transform.rotate_local_z(-speed * time.delta_secs() * 3.4);
    }
}

pub fn animate_granny(
    time: Res<Time>,
    player_query: Query<(&Transform, &LinearVelocity), With<Skater>>,
    progress: Res<GameProgress>,
    mut visual_roots: Query<
        (&VisualOwner, &mut Transform, &mut Visibility),
        (With<GrannyVisualRoot>, Without<Skater>),
    >,
    mut limbs: Query<
        (&VisualOwner, &mut Transform, &SkatingLimb),
        (Without<GrannyVisualRoot>, Without<Skater>),
    >,
) {
    let seconds = time.elapsed_secs();

    for (owner, mut root, mut visibility) in &mut visual_roots {
        let Ok((player_transform, velocity)) = player_query.get(owner.0) else {
            continue;
        };

        let moving = (velocity.x.abs() / 9.0).clamp(0.0, 1.0);
        let airborne = player_transform.translation.y > 0.86;
        root.translation.y = -0.69
            + if airborne {
                -0.035
            } else {
                (seconds * 13.0).sin() * 0.025 * moving
            };
        root.rotation = Quat::from_rotation_z(
            if airborne { -0.10 } else { -0.025 * moving },
        );

        *visibility = if progress.invulnerable_timer > 0.0
            && (seconds * 17.0).sin() > 0.0
        {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }

    for (owner, mut transform, limb) in &mut limbs {
        let Ok((_, velocity)) = player_query.get(owner.0) else {
            continue;
        };
        let moving = (velocity.x.abs() / 9.0).clamp(0.0, 1.0);
        let swing = (seconds * 10.5 + limb.phase).sin() * limb.amplitude * moving;
        transform.rotation = limb.base_rotation * Quat::from_rotation_z(swing);
    }
}
