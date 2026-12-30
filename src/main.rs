mod game;

use avian3d::prelude::PhysicsPlugins;
use bevy::prelude::*;
use game::{
    camera::{follow_camera, spawn_camera},
    components::GameProgress,
    hud::{spawn_hud, update_hud},
    level::{animate_apples, collect_apples, setup_level},
    player::{drive_player, spawn_player, spin_wheels},
};

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.68, 0.84, 0.96)))
        .init_resource::<GameProgress>()
        .add_plugins(
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Granny Green — First Playable".to_owned(),
                    resolution: (1280, 720).into(),
                    resizable: true,
                    ..default()
                }),
                ..default()
            }),
        )
        .add_plugins(PhysicsPlugins::default())
        .add_systems(
            Startup,
            (setup_level, spawn_player, spawn_camera, spawn_hud),
        )
        .add_systems(
            Update,
            (
                drive_player,
                spin_wheels,
                animate_apples,
                collect_apples,
                follow_camera,
                update_hud,
            )
                .chain(),
        )
        .run();
}
