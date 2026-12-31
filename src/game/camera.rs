use bevy::{core_pipeline::tonemapping::Tonemapping, prelude::*};

use super::components::{GameEntity, Skater};

pub fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Msaa::Sample4,
        Tonemapping::TonyMcMapface,
        DistanceFog {
            color: Color::srgba(0.57, 0.78, 0.91, 1.0),
            falloff: FogFalloff::Linear {
                start: 35.0,
                end: 105.0,
            },
            ..default()
        },
        Transform::from_xyz(-7.0, 5.7, 23.0)
            .looking_at(Vec3::new(3.0, 1.25, 0.0), Vec3::Y),
        GameEntity,
    ));
}

pub fn follow_camera(
    time: Res<Time>,
    player_query: Query<&Transform, With<Skater>>,
    mut camera_query: Query<&mut Transform, (With<Camera3d>, Without<Skater>)>,
) {
    let Some(player) = player_query.iter().next() else {
        return;
    };

    let target_position = Vec3::new(player.translation.x - 4.2, 5.7, 23.0);
    let focus = Vec3::new(player.translation.x + 5.5, 1.25, 0.0);
    let blend = 1.0 - (-3.8 * time.delta_secs()).exp();

    for mut camera in &mut camera_query {
        camera.translation = camera.translation.lerp(target_position, blend);
        camera.look_at(focus, Vec3::Y);
    }
}
