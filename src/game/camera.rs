use bevy::{
    camera::ScalingMode,
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    prelude::*,
};

use super::components::{GameEntity, GameSettings, Skater};

pub fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical { viewport_height: 13.0 },
            ..OrthographicProjection::default_3d()
        }),
        Msaa::Sample4,
        DebandDither::Enabled,
        Tonemapping::TonyMcMapface,
        DistanceFog {
            color: Color::srgba(0.57, 0.78, 0.91, 1.0),
            falloff: FogFalloff::Linear {
                start: 42.0,
                end: 125.0,
            },
            ..default()
        },
        Transform::from_xyz(-7.0, 6.0, 24.0)
            .looking_at(Vec3::new(3.0, 1.25, 0.0), Vec3::Y),
        GameEntity,
    ));
}

pub fn follow_camera(
    time: Res<Time>,
    settings: Res<GameSettings>,
    player_query: Query<&Transform, With<Skater>>,
    mut camera_query: Query<&mut Transform, (With<Camera3d>, Without<Skater>)>,
) {
    let mut center = Vec3::ZERO;
    let mut player_count = 0.0_f32;
    for player in &player_query {
        center += player.translation;
        player_count += 1.0;
    }
    if player_count == 0.0 {
        return;
    }
    center /= player_count;

    let target_position = Vec3::new(center.x - 4.8, 6.0, 24.0 + center.z);
    let focus = Vec3::new(center.x + 5.2, 1.15, center.z);
    let blend = if settings.smooth_camera {
        1.0 - (-4.2 * time.delta_secs()).exp()
    } else {
        1.0
    };

    for mut camera in &mut camera_query {
        camera.translation = camera.translation.lerp(target_position, blend);
        camera.look_at(focus, Vec3::Y);
    }
}
