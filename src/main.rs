mod game;

use std::{
    backtrace::Backtrace,
    fs::OpenOptions,
    io::Write,
    path::PathBuf,
};

use avian3d::prelude::PhysicsPlugins;
use bevy::{
    audio::{GlobalVolume, Volume},
    light::DirectionalLightShadowMap,
    prelude::*,
    window::{MonitorSelection, PrimaryWindow, WindowMode},
};
use game::{
    camera::{follow_camera, spawn_camera},
    components::{GameMode, GameProgress, GameSettings},
    hud::{spawn_hud, toggle_controls_overlay, update_hud},
    localization::localize_ui_text,
    level::{
        animate_apples, animate_powerups, animate_windmills, collect_apples, collect_powerups,
        detect_hazards, setup_level, stream_course,
    },
    menu::{
        animate_menu_scene, cleanup_game, cleanup_menu, cleanup_pause_overlay, pause_toggle, spawn_menu_scene,
        spawn_menu_ui, spawn_network_ui, spawn_results_ui, spawn_settings_ui, update_menu_button_styles,
        update_network_address, update_settings_labels, NetworkAddressInput,
    },
    player::{animate_granny, drive_player, spawn_player, spin_wheels},
    network::{
        apply_server_snapshots, install_network, is_authoritative, receive_remote_input,
        send_client_input, send_host_snapshot, update_session_status, CoopSession,
        ConnectionWatchdog, PendingWorldEvents, RemoteInput, SnapshotClock,
    },
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    install_panic_log();

    let session = CoopSession::from_args().map_err(|message| {
        std::io::Error::new(std::io::ErrorKind::InvalidInput, message)
    })?;

    let mut app = App::new();
    app.insert_resource(session.clone())
        .init_resource::<RemoteInput>()
        .init_resource::<PendingWorldEvents>()
        .init_resource::<SnapshotClock>()
        .init_resource::<ConnectionWatchdog>()
        .insert_resource(ClearColor(Color::srgb(0.57, 0.78, 0.91)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.88, 0.93, 0.98),
            brightness: 310.0,
            ..default()
        })
        .insert_resource(DirectionalLightShadowMap { size: 2048 })
        .init_resource::<GameProgress>()
        .init_resource::<GameSettings>()
        .init_resource::<NetworkAddressInput>()
        .init_resource::<game::components::CourseRuntime>()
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
        );

    install_network(&mut app, &session)?;

    app.init_state::<GameMode>()
        .add_plugins(PhysicsPlugins::default())
        .add_systems(OnEnter(GameMode::Menu), (spawn_menu_scene, spawn_menu_ui))
        .add_systems(OnExit(GameMode::Menu), cleanup_menu)
        .add_systems(
            OnEnter(GameMode::Settings),
            (spawn_menu_scene, spawn_settings_ui),
        )
        .add_systems(OnExit(GameMode::Settings), cleanup_menu)
        .add_systems(OnEnter(GameMode::Network), (spawn_menu_scene, spawn_network_ui))
        .add_systems(OnExit(GameMode::Network), cleanup_menu)
        .add_systems(
            OnEnter(GameMode::Playing),
            (cleanup_pause_overlay, setup_level, spawn_player, spawn_camera, spawn_hud),
        )
        .add_systems(OnExit(GameMode::Playing), (cleanup_game, cleanup_pause_overlay))
        .add_systems(OnEnter(GameMode::Restarting), queue_restart)
        .add_systems(
            OnEnter(GameMode::Results),
            (spawn_menu_scene, spawn_results_ui),
        )
        .add_systems(OnExit(GameMode::Results), cleanup_menu)
        .add_systems(Startup, load_interface_font)
        .add_systems(Update, apply_interface_font.before(localize_ui_text))
        .add_systems(Update, (apply_graphics_settings, save_game_settings, localize_ui_text))
        .add_systems(
            Update,
            (animate_menu_scene, update_menu_button_styles, update_network_address)
                .run_if(in_state(GameMode::Network)),
        )
        .add_systems(
            Update,
            receive_remote_input
                .run_if(resource_exists::<bevy_renet::RenetServer>)
                .before(drive_player),
        )
        .add_systems(
            Update,
            send_client_input.run_if(resource_exists::<bevy_renet::RenetClient>),
        )
        .add_systems(
            Update,
            apply_server_snapshots
                .run_if(resource_exists::<bevy_renet::RenetClient>)
                .before(drive_player),
        )
        .add_systems(
            Update,
            send_host_snapshot
                .run_if(resource_exists::<bevy_renet::RenetServer>)
                .after(update_hud),
        )
        .add_systems(Update, update_session_status)
        .add_systems(
            Update,
            toggle_controls_overlay.run_if(in_state(GameMode::Playing)),
        )
        .add_systems(
            Update,
            pause_toggle
                .run_if(in_state(GameMode::Playing))
                .run_if(is_authoritative),
        )
        .add_systems(
            Update,
            update_menu_button_styles
                .run_if(in_state(GameMode::Playing))
                .run_if(game_is_paused),
        )
        .add_systems(
            Update,
            (animate_menu_scene, update_menu_button_styles).run_if(in_state(GameMode::Menu)),
        )
        .add_systems(
            Update,
            (
                animate_menu_scene,
                update_menu_button_styles,
                update_settings_labels,
                return_from_settings,
            )
                .run_if(in_state(GameMode::Settings)),
        )
        .add_systems(
            Update,
            (
                animate_menu_scene,
                update_menu_button_styles,
                return_from_results,
            )
                .run_if(in_state(GameMode::Results)),
        )
        .add_systems(
            Update,
            (
                drive_player,
                spin_wheels,
                animate_granny,
                stream_course,
                animate_apples,
                animate_windmills,
                animate_powerups,
                collect_apples.run_if(is_authoritative),
                collect_powerups.run_if(is_authoritative),
                detect_hazards.run_if(is_authoritative),
                follow_camera,
                update_hud,
            )
                .chain()
                .run_if(in_state(GameMode::Playing))
                .run_if(game_is_running),
        );

    app.run();
    Ok(())
}

#[derive(Resource)]
struct InterfaceFont(Handle<Font>);

fn load_interface_font(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.insert_resource(InterfaceFont(
        asset_server.load("fonts/Roboto-Cyrillic.ttf"),
    ));
}

fn apply_interface_font(
    typeface: Res<InterfaceFont>,
    mut text_fonts: Query<&mut TextFont, Added<TextFont>>,
) {
    for mut text_font in &mut text_fonts {
        text_font.font = typeface.0.clone().into();
    }
}

fn game_is_running(progress: Res<GameProgress>) -> bool {
    !progress.paused
}

fn game_is_paused(progress: Res<GameProgress>) -> bool {
    progress.paused
}

fn queue_restart(mut next_mode: ResMut<NextState<GameMode>>) {
    next_mode.set(GameMode::Playing);
}

fn return_from_settings(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut next_mode: ResMut<NextState<GameMode>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        next_mode.set(GameMode::Menu);
    }
}

fn return_from_results(
    keyboard: Res<ButtonInput<KeyCode>>,
    session: Res<CoopSession>,
    mut next_mode: ResMut<NextState<GameMode>>,
) {
    if session.role == game::network::SessionRole::Client {
        return;
    }
    if keyboard.just_pressed(KeyCode::Escape) {
        next_mode.set(GameMode::Menu);
    }
}

fn save_game_settings(settings: Res<GameSettings>) {
    if settings.is_changed() {
        settings.save();
    }
}

fn apply_graphics_settings(
    settings: Res<GameSettings>,
    mut lights: Query<&mut DirectionalLight>,
    mut cameras: Query<&mut Msaa, With<Camera3d>>,
    mut fogs: Query<&mut DistanceFog>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
    mut shadow_map: ResMut<DirectionalLightShadowMap>,
    mut global_volume: ResMut<GlobalVolume>,
) {
    for mut light in &mut lights {
        if light.shadow_maps_enabled != settings.high_quality_shadows {
            light.shadow_maps_enabled = settings.high_quality_shadows;
        }
    }

    let target_samples = if settings.anti_aliasing { Msaa::Sample4 } else { Msaa::Off };
    for mut msaa in &mut cameras {
        if *msaa != target_samples { *msaa = target_samples; }
    }

    let (fog_start, fog_end) = match settings.quality_preset {
        0 => (38.0, 108.0),
        1 => (46.0, 138.0),
        _ => (52.0, 168.0),
    };
    for mut fog in &mut fogs {
        let already_matches = matches!(
            &fog.falloff,
            FogFalloff::Linear { start, end }
                if (*start - fog_start).abs() < f32::EPSILON
                    && (*end - fog_end).abs() < f32::EPSILON
        );
        if !already_matches {
            fog.falloff = FogFalloff::Linear { start: fog_start, end: fog_end };
        }
    }

    let target_shadow_size = match settings.quality_preset {
        0 | 1 => 1024,
        _ => 2048,
    };
    if shadow_map.size != target_shadow_size { shadow_map.size = target_shadow_size; }

    let (width, height) = match settings.resolution_index {
        0 => (1280.0, 720.0),
        1 => (1600.0, 900.0),
        _ => (1920.0, 1080.0),
    };
    let target_mode = if settings.fullscreen {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    };
    for mut window in &mut windows {
        if !settings.fullscreen
            && ((window.resolution.width() - width).abs() > 1.0
                || (window.resolution.height() - height).abs() > 1.0)
        {
            window.resolution.set(width, height);
        }
        if window.mode != target_mode {
            window.mode = target_mode;
        }
    }

    let target_volume = Volume::Linear(settings.master_volume.clamp(0.0, 1.0));
    if global_volume.volume != target_volume {
        global_volume.volume = target_volume;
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
