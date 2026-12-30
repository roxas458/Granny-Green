use bevy::prelude::*;

use super::components::Skater;

pub fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-7.0, 5.2, 22.0)
            .looking_at(Vec3::new(3.0, 1.0, 0.0), Vec3::Y),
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

    let target_position = Vec3::new(player.translation.x - 1.5, 5.2, 22.0);
    let focus = Vec3::new(player.translation.x + 4.0, 1.0, 0.0);
    let blend = 1.0 - (-4.5 * time.delta_secs()).exp();

    for mut camera in &mut camera_query {
        camera.translation = camera.translation.lerp(target_position, blend);
        camera.look_at(focus, Vec3::Y);
    }
}
