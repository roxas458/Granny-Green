mod game;

use std::{
    backtrace::Backtrace,
    fs::OpenOptions,
    io::Write,
    path::PathBuf,
};

use avian3d::prelude::PhysicsPlugins;
use bevy::prelude::*;
use game::{
    camera::{follow_camera, spawn_camera},
    components::{GameMode, GameProgress},
    hud::{spawn_hud, update_hud},
    level::{animate_apples, collect_apples, setup_level},
    menu::{
        animate_menu_scene, cleanup_game, cleanup_menu, spawn_menu_scene, spawn_menu_ui,
        update_menu_button_styles,
    },
    player::{drive_player, spawn_player, spin_wheels},
};

fn main() {
    install_panic_log();

    App::new()
        .insert_resource(ClearColor(Color::srgb(0.57, 0.78, 0.91)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.88, 0.93, 0.98),
            brightness: 310.0,
            ..default()
        })
        .init_resource::<GameProgress>()
        .init_state::<GameMode>()
        .add_plugins(
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: "Granny Green".to_owned(),
                    resolution: (1280, 720).into(),
                    resizable: true,
                    ..default()
                }),
                ..default()
            }),
        )
        .add_plugins(PhysicsPlugins::default())
        .add_systems(OnEnter(GameMode::Menu), (spawn_menu_scene, spawn_menu_ui))
        .add_systems(OnExit(GameMode::Menu), cleanup_menu)
        .add_systems(OnEnter(GameMode::Playing), (setup_level, spawn_player, spawn_camera, spawn_hud))
        .add_systems(OnExit(GameMode::Playing), cleanup_game)
        .add_systems(
            Update,
            (animate_menu_scene, update_menu_button_styles).run_if(in_state(GameMode::Menu)),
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
                return_to_menu,
            )
                .chain()
                .run_if(in_state(GameMode::Playing)),
        )
        .run();
}

fn return_to_menu(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_mode: ResMut<NextState<GameMode>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        next_mode.set(GameMode::Menu);
    }
}

fn install_panic_log() {
    let log_path = std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|directory| directory.join("granny-green-crash.log")))
        .unwrap_or_else(|| PathBuf::from("granny-green-crash.log"));

    std::panic::set_hook(Box::new(move |panic_info| {
        let report = format!(
            "=== Granny Green panic ===\n{panic_info}\n\nBacktrace:\n{}",
            Backtrace::force_capture()
        );
        eprintln!("{report}");

        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&log_path) {
            let _ = writeln!(file, "{report}");
        }
    }));
}
