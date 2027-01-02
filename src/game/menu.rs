use bevy::{
    picking::hover::Hovered,
    prelude::*,
    ui_widgets::{observe, Activate, Button},
};

use bevy::{
    core_pipeline::tonemapping::{DebandDither, Tonemapping},
    light::CascadeShadowConfigBuilder,
};

use super::{
    components::{
        GameEntity, GameMode, GameProgress, GameSettings, MenuEntity, MenuFloat, PauseOverlay,
        SettingsOption,
        SettingsValueLabel,
    },
    network::{CoopSession, SessionRole},
    localization::{DynamicLocaleText, SessionStatusText},
    player::spawn_granny_visuals,
};

#[derive(Resource, Default)]
pub struct NetworkAddressInput(pub String, pub Vec<(String, String)>, pub usize);

#[derive(Component)]
pub(crate) struct NetworkAddressLabel;

#[derive(Component)]
pub(crate) struct NetworkAdaptersLabel;

#[derive(Component)]
pub(crate) struct MenuButton {
    primary: bool,
}

const CREAM: Color = Color::srgb(0.98, 0.94, 0.79);
const INK: Color = Color::srgb(0.055, 0.12, 0.075);
const LEAF: Color = Color::srgb(0.39, 0.75, 0.22);
const LEAF_HOVER: Color = Color::srgb(0.52, 0.88, 0.30);
const GOLD: Color = Color::srgb(0.98, 0.72, 0.22);

pub fn spawn_menu_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let grass = materials.add(StandardMaterial {
        base_color: Color::srgb(0.31, 0.56, 0.25),
        perceptual_roughness: 0.96,
        ..default()
    });
    let hill_green = materials.add(Color::srgb(0.43, 0.67, 0.34));
    let hill_light = materials.add(Color::srgb(0.58, 0.76, 0.42));
    let wood = materials.add(StandardMaterial {
        base_color: Color::srgb(0.43, 0.25, 0.14),
        perceptual_roughness: 0.88,
        ..default()
    });
    let bark = materials.add(Color::srgb(0.32, 0.19, 0.12));
    let foliage = materials.add(Color::srgb(0.18, 0.47, 0.20));
    let foliage_light = materials.add(Color::srgb(0.34, 0.66, 0.25));
    let apple_red = materials.add(StandardMaterial {
        base_color: Color::srgb(0.88, 0.18, 0.12),
        perceptual_roughness: 0.32,
        ..default()
    });
    let apple_green = materials.add(Color::srgb(0.57, 0.80, 0.19));
    let cream = materials.add(Color::srgb(0.96, 0.88, 0.65));
    let sky_white = materials.add(Color::srgb(0.98, 0.97, 0.88));

    commands.spawn((
        Camera3d::default(),
        Msaa::Sample4,
        DebandDither::Enabled,
        Tonemapping::TonyMcMapface,
        DistanceFog {
            color: Color::srgba(0.57, 0.78, 0.91, 1.0),
            falloff: FogFalloff::Linear {
                start: 28.0,
                end: 78.0,
            },
            ..default()
        },
        Transform::from_xyz(6.6, 4.7, 14.8)
            .looking_at(Vec3::new(3.1, 1.65, 0.0), Vec3::Y),
        MenuEntity,
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 13_500.0,
            shadow_maps_enabled: true,
            shadow_depth_bias: 0.025,
            shadow_normal_bias: 1.65,
            ..default()
        },
        CascadeShadowConfigBuilder {
            first_cascade_far_bound: 12.0,
            maximum_distance: 68.0,
            ..default()
        }
        .build(),
        Transform::from_rotation(Quat::from_euler(
            EulerRot::XYZ,
            -0.95,
            -0.62,
            0.0,
        )),
        MenuEntity,
    ));

    commands.spawn((
        PointLight {
            intensity: 1_800_000.0,
            range: 26.0,
            color: Color::srgb(1.0, 0.83, 0.55),
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(3.2, 6.0, 3.0),
        MenuEntity,
    ));

    // A soft rolling orchard landscape fills the whole menu background.
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(110.0, 75.0))),
        MeshMaterial3d(grass.clone()),
        Transform::from_xyz(0.0, -0.16, 0.0),
        MenuEntity,
    ));

    let hill_mesh = meshes.add(Sphere::new(1.0).mesh().uv(24, 16));
    for (x, z, scale, material) in [
        (-12.0, -12.0, Vec3::new(15.0, 5.0, 7.0), hill_green.clone()),
        (3.0, -15.0, Vec3::new(17.0, 6.0, 8.0), hill_light.clone()),
        (17.0, -10.0, Vec3::new(14.0, 5.0, 8.0), hill_green.clone()),
        (-7.0, 12.0, Vec3::new(16.0, 4.0, 7.0), hill_light.clone()),
    ] {
        commands.spawn((
            Mesh3d(hill_mesh.clone()),
            MeshMaterial3d(material),
            Transform::from_xyz(x, 0.1, z).with_scale(scale),
            MenuEntity,
        ));
    }

    // Round presentation platform, with a warm stone top and a green trim ring.
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(3.15, 0.42))),
        MeshMaterial3d(wood.clone()),
        Transform::from_xyz(3.0, 0.20, 0.15),
        MenuEntity,
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(2.98, 0.10))),
        MeshMaterial3d(cream.clone()),
        Transform::from_xyz(3.0, 0.46, 0.15),
        MenuEntity,
    ));
    commands.spawn((
        Mesh3d(meshes.add(Torus::new(2.92, 0.045))),
        MeshMaterial3d(apple_green.clone()),
        Transform::from_xyz(3.0, 0.53, 0.15)
            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
        MenuEntity,
    ));

    // Granny Green is the hero of the title screen.
    let granny = commands
        .spawn((
            Name::new("Granny Green — Menu Character"),
            Transform::from_xyz(2.45, 1.20, 0.28)
                .with_rotation(Quat::from_rotation_y(-0.12)),
            Visibility::default(),
            MenuEntity,
        ))
        .id();
    spawn_granny_visuals(&mut commands, granny, &mut meshes, &mut materials);

    // Oversized apple mascot prop.
    let apple_stem = meshes.add(Capsule3d::new(0.055, 0.28));
    let apple_leaf = meshes.add(Sphere::new(0.18).mesh().uv(16, 12));
    let large_apple = commands
        .spawn((
            Name::new("Floating orchard apple"),
            Mesh3d(meshes.add(Sphere::new(0.88).mesh().uv(32, 20))),
            MeshMaterial3d(apple_red),
            Transform::from_xyz(6.0, 1.55, 0.1)
                .with_scale(Vec3::new(1.0, 1.12, 0.90)),
            MenuFloat {
                base_height: 1.55,
                phase: 0.5,
                speed: 1.3,
            },
            MenuEntity,
        ))
        .id();
    commands.entity(large_apple).with_children(|parent| {
        parent.spawn((
            Mesh3d(apple_stem.clone()),
            MeshMaterial3d(wood.clone()),
            Transform::from_xyz(0.0, 0.94, 0.0)
                .with_rotation(Quat::from_rotation_z(-0.34)),
        ));
        parent.spawn((
            Mesh3d(apple_leaf.clone()),
            MeshMaterial3d(apple_green.clone()),
            Transform::from_xyz(0.18, 1.00, 0.0)
                .with_scale(Vec3::new(1.0, 0.38, 0.70))
                .with_rotation(Quat::from_rotation_z(-0.35)),
        ));
    });

    // Fruit trees with layered canopies create an orchard silhouette.
    let trunk_mesh = meshes.add(Cylinder::new(0.28, 2.7));
    let canopy_mesh = meshes.add(Sphere::new(1.0).mesh().uv(20, 14));
    for (x, z, size) in [
        (-2.0, -3.5, 1.0),
        (8.4, -4.8, 1.25),
        (11.4, 3.0, 0.85),
        (-4.2, 4.4, 0.82),
    ] {
        let tree = commands
            .spawn((
                Transform::from_xyz(x, 0.0, z).with_scale(Vec3::splat(size)),
                Visibility::default(),
                MenuEntity,
            ))
            .id();
        commands.entity(tree).with_children(|parent| {
            parent.spawn((
                Mesh3d(trunk_mesh.clone()),
                MeshMaterial3d(bark.clone()),
                Transform::from_xyz(0.0, 1.35, 0.0),
            ));
            for (offset, material, scale) in [
                (Vec3::new(0.0, 2.85, 0.0), foliage.clone(), Vec3::splat(1.55)),
                (Vec3::new(0.88, 2.58, 0.20), foliage_light.clone(), Vec3::splat(0.95)),
                (Vec3::new(-0.82, 2.62, -0.12), foliage.clone(), Vec3::splat(0.98)),
                (Vec3::new(0.10, 3.62, 0.0), foliage_light.clone(), Vec3::splat(0.86)),
            ] {
                parent.spawn((
                    Mesh3d(canopy_mesh.clone()),
                    MeshMaterial3d(material),
                    Transform::from_translation(offset).with_scale(scale),
                ));
            }
        });
    }

    // Floating green apples add motion to the otherwise calm menu scene.
    for (position, phase, size) in [
        (Vec3::new(0.1, 3.2, 1.7), 0.0, 0.28),
        (Vec3::new(7.6, 3.4, -1.0), 1.7, 0.22),
        (Vec3::new(9.0, 1.9, 2.6), 2.4, 0.17),
    ] {
        commands.spawn((
            Mesh3d(meshes.add(Sphere::new(1.0).mesh().uv(20, 14))),
            MeshMaterial3d(apple_green.clone()),
            Transform::from_translation(position).with_scale(Vec3::splat(size)),
            MenuFloat {
                base_height: position.y,
                phase,
                speed: 1.5,
            },
            MenuEntity,
        ));
    }

    // Soft cloud clusters far behind the trees.
    let cloud_mesh = meshes.add(Sphere::new(1.0).mesh().uv(16, 12));
    for (x, y, z, scale) in [
        (-8.0, 6.4, -13.0, Vec3::new(2.2, 0.62, 0.8)),
        (3.0, 7.4, -18.0, Vec3::new(2.9, 0.72, 0.95)),
        (13.0, 6.3, -15.0, Vec3::new(2.3, 0.66, 0.85)),
    ] {
        commands.spawn((
            Mesh3d(cloud_mesh.clone()),
            MeshMaterial3d(sky_white.clone()),
            Transform::from_xyz(x, y, z).with_scale(scale),
            MenuEntity,
        ));
    }

    // A tiny line of fence posts grounds the scene in a countryside setting.
    for x in [-0.5, 1.0, 7.8, 9.3] {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(0.16, 0.92, 0.16))),
            MeshMaterial3d(wood.clone()),
            Transform::from_xyz(x, 0.50, -3.2),
            MenuEntity,
        ));
    }
}

pub fn spawn_menu_ui(mut commands: Commands, progress: Res<GameProgress>, session: Res<CoopSession>) {
    commands.spawn((Camera2d, Camera { order: 1, clear_color: ClearColorConfig::None, ..default() }, MenuEntity));

    commands.spawn((
        Node {
            width: percent(100),
            height: percent(100),
            padding: UiRect {
                left: px(54.0),
                right: px(36.0),
                top: px(30.0),
                bottom: px(30.0),
            },
            align_items: AlignItems::Center,
            justify_content: JustifyContent::FlexStart,
            ..default()
        },
        BackgroundColor(Color::srgba(0.025, 0.07, 0.045, 0.16)),
        MenuEntity,
        children![
            (
                Node {
                    width: px(450.0),
                    max_height: percent(96),
                    padding: UiRect::all(px(22.0)),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(8.0),
                    overflow: Overflow::clip_y(),
                    border: UiRect::all(px(1.0)),
                    border_radius: BorderRadius::all(px(26.0)),
                    ..default()
                },
                BorderColor::all(Color::srgba(0.88, 0.93, 0.73, 0.24)),
                BackgroundColor(Color::srgba(0.025, 0.085, 0.052, 0.92)),
                children![
                    (
                        Node {
                            width: px(206.0),
                            padding: UiRect::axes(px(13.0), px(7.0)),
                            justify_content: JustifyContent::Center,
                            align_items: AlignItems::Center,
                            border_radius: BorderRadius::all(px(20.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.98, 0.72, 0.22, 0.16)),
                        children![(
                            Text::new("A LITTLE ORCHARD CHAOS"),
                            TextFont {
                                font_size: FontSize::Px(12.0),
                                ..default()
                            },
                            TextColor(GOLD),
                        )],
                    ),
                    (
                        Text::new("GRANNY"),
                        TextFont {
                            font_size: FontSize::Px(46.0),
                            ..default()
                        },
                        TextColor(CREAM),
                        TextShadow::default(),
                    ),
                    (
                        Text::new("GREEN"),
                        TextFont {
                            font_size: FontSize::Px(64.0),
                            ..default()
                        },
                        TextColor(LEAF),
                        TextShadow::default(),
                    ),
                    (
                        Text::new("ROLL INTO TROUBLE."),
                        TextFont {
                            font_size: FontSize::Px(16.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.98, 0.76, 0.31)),
                    ),
                    (
                        Text::new("A speedy orchard run with rotating challenges,\npower-ups and plenty of ways to get into trouble."),
                        TextFont {
                            font_size: FontSize::Px(13.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.80, 0.86, 0.76)),
                    ),
                    (
                        Text::new(match session.role {
                            SessionRole::Solo => "SOLO RUN",
                            SessionRole::Host => "HOST • WAITING ON UDP 47821",
                            SessionRole::Client => "PLAYER 2 • WAIT FOR THE HOST TO START THE RUN",
                        }),
                        TextFont {
                            font_size: FontSize::Px(11.0),
                            ..default()
                        },
                        TextColor(GOLD),
                        SessionStatusText,
                    ),
                    (
                        Node {
                            padding: UiRect::all(px(10.0)),
                            flex_direction: FlexDirection::Column,
                            row_gap: px(4.0),
                            border_radius: BorderRadius::all(px(15.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.88, 0.94, 0.77, 0.07)),
                        children![
                            (
                                Text::new(format!("PERSONAL BEST  {}", progress.best_score)),
                                TextFont { font_size: FontSize::Px(12.0), ..default() },
                                TextColor(GOLD),
                            ),
                            (
                                Text::new("SPACE  JUMP     W / S  CHANGE LANE\nA  BRAKE     D  ACCELERATE     SHIFT  BOOST"),
                                TextFont { font_size: FontSize::Px(11.0), ..default() },
                                TextColor(Color::srgb(0.86, 0.90, 0.80)),
                            ),
                        ],
                    ),
                    (
                        Node {
                            width: percent(100),
                            height: px(1.0),
                            margin: UiRect::vertical(px(5.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.86, 0.91, 0.72, 0.23)),
                    ),
                    (menu_button("START ROLLING", true), observe(start_game)),
                    (menu_button("PLAY WITH A FRIEND", false), observe(open_network)),
                    (menu_button("SETTINGS", false), observe(open_settings)),
                    (menu_button("QUIT TO DESKTOP", false), observe(quit_game)),
                    (
                        Text::new("ENDLESS ORCHARD  •  VERSION 0.7.0 ORCHARD REWORK"),
                        TextFont {
                            font_size: FontSize::Px(10.0),
                            ..default()
                        },
                        TextColor(Color::srgba(0.80, 0.88, 0.76, 0.72)),
                    ),
                ],
            ),
            (
                Node {
                    position_type: PositionType::Absolute,
                    right: px(28.0),
                    bottom: px(15.0),
                    ..default()
                },
                children![(
                    Text::new("AN ORIGINAL ORCHARD ADVENTURE"),
                    TextFont {
                        font_size: FontSize::Px(11.0),
                        ..default()
                    },
                    TextColor(Color::srgba(0.06, 0.14, 0.08, 0.76)),
                )],
            ),
        ],
    ));
}

pub fn spawn_settings_ui(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Camera { order: 1, clear_color: ClearColorConfig::None, ..default() },
        MenuEntity,
    ));
    commands.spawn((
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::all(px(18.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.015, 0.055, 0.035, 0.35)),
        MenuEntity,
        children![(
            Node {
                width: px(720.0),
                max_height: percent(96),
                padding: UiRect::all(px(18.0)),
                flex_direction: FlexDirection::Column,
                row_gap: px(5.0),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(22.0)),
                overflow: Overflow::clip_y(),
                ..default()
            },
            BorderColor::all(Color::srgba(0.88, 0.93, 0.73, 0.24)),
            BackgroundColor(Color::srgba(0.025, 0.085, 0.052, 0.97)),
            children![
                (Text::new("GAME SETTINGS"), TextFont { font_size: FontSize::Px(32.0), ..default() }, TextColor(CREAM)),
                (Text::new("Tune graphics, language, display and sound."), TextFont { font_size: FontSize::Px(13.0), ..default() }, TextColor(Color::srgb(0.80, 0.86, 0.76))),
                (settings_option_button("QUALITY: MEDIUM", SettingsOption::Quality), observe(toggle_quality)),
                (settings_option_button("SHADOWS: ON", SettingsOption::Shadows), observe(toggle_shadows)),
                (settings_option_button("CAMERA: SMOOTH", SettingsOption::Camera), observe(toggle_camera)),
                (settings_option_button("CONTROL HINTS: ON", SettingsOption::Controls), observe(toggle_controls)),
                (settings_option_button("ANTI-ALIASING: 4X", SettingsOption::AntiAliasing), observe(toggle_anti_aliasing)),
                (settings_option_button("LANGUAGE: RUSSIAN", SettingsOption::Language), observe(toggle_language)),
                (settings_option_button("DISPLAY: WINDOWED", SettingsOption::Fullscreen), observe(toggle_fullscreen)),
                (settings_option_button("RESOLUTION: 1280 × 720", SettingsOption::Resolution), observe(cycle_resolution)),
                (settings_option_button("MASTER VOLUME: 75%", SettingsOption::Volume), observe(cycle_volume)),
                (
                    Node { padding: UiRect::all(px(10.0)), flex_direction: FlexDirection::Column, row_gap: px(4.0), border_radius: BorderRadius::all(px(12.0)), ..default() },
                    BackgroundColor(Color::srgba(0.88, 0.94, 0.77, 0.07)),
                    children![
                        (Text::new("CONTROLS"), TextFont { font_size: FontSize::Px(12.0), ..default() }, TextColor(GOLD)),
                        (Text::new("SPACE  Jump • A / LEFT  Brake • D / RIGHT  Accelerate\nW / S or UP / DOWN  Change lane • SHIFT  Boost • ESC  Pause"), TextFont { font_size: FontSize::Px(12.0), ..default() }, TextColor(Color::srgb(0.86, 0.90, 0.80))),
                    ],
                ),
                (menu_button("BACK TO MENU", true), observe(back_to_menu)),
                (Text::new("Settings are saved automatically. Fullscreen uses borderless mode."), TextFont { font_size: FontSize::Px(10.0), ..default() }, TextColor(Color::srgba(0.80, 0.88, 0.76, 0.72))),
            ],
        )],
    ));
}

pub fn spawn_results_ui(mut commands: Commands, progress: Res<GameProgress>) {
    commands.spawn((
        Camera2d,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        MenuEntity,
    ));

    commands.spawn((
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::all(px(28.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.015, 0.055, 0.035, 0.34)),
        MenuEntity,
        children![(
            Node {
                width: px(560.0),
                padding: UiRect::all(px(34.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(15.0),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(26.0)),
                ..default()
            },
            BorderColor::all(Color::srgba(0.88, 0.93, 0.73, 0.24)),
            BackgroundColor(Color::srgba(0.025, 0.085, 0.052, 0.96)),
            children![
                (
                    Text::new(if progress.new_record {
                        "NEW PERSONAL BEST!"
                    } else {
                        "RUN COMPLETE"
                    }),
                    TextFont { font_size: FontSize::Px(36.0), ..default() },
                    TextColor(if progress.new_record { GOLD } else { CREAM }),
                ),
                (
                    Text::new("Granny needs a little rest. The orchard will still be here."),
                    TextFont { font_size: FontSize::Px(14.0), ..default() },
                    TextColor(Color::srgb(0.80, 0.86, 0.76)),
                ),
                (
                    Text::new(format!("{}", progress.score)),
                    TextFont { font_size: FontSize::Px(66.0), ..default() },
                    TextColor(LEAF),
                    TextShadow::default(),
                ),
                (
                    Text::new("YOUR SCORE"),
                    TextFont { font_size: FontSize::Px(12.0), ..default() },
                    TextColor(GOLD),
                ),
                (
                    Node {
                        width: percent(100),
                        padding: UiRect::all(px(15.0)),
                        flex_direction: FlexDirection::Column,
                        row_gap: px(8.0),
                        border_radius: BorderRadius::all(px(15.0)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.88, 0.94, 0.77, 0.07)),
                    children![
                        (
                            Text::new(format!("DISTANCE     {} m", progress.distance as u32)),
                            TextFont { font_size: FontSize::Px(17.0), ..default() },
                            TextColor(CREAM),
                        ),
                        (
                            Text::new(format!("APPLES       {}", progress.apples)),
                            TextFont { font_size: FontSize::Px(17.0), ..default() },
                            TextColor(CREAM),
                        ),
                        (
                            Text::new(if progress.challenge_completed {
                                "CHALLENGE    COMPLETE  +500"
                            } else {
                                "CHALLENGE    INCOMPLETE"
                            }),
                            TextFont { font_size: FontSize::Px(15.0), ..default() },
                            TextColor(if progress.challenge_completed { LEAF } else { CREAM }),
                        ),
                        (
                            Text::new(format!("BEST SCORE   {}", progress.best_score)),
                            TextFont { font_size: FontSize::Px(17.0), ..default() },
                            TextColor(GOLD),
                        ),
                    ],
                ),
                (menu_button("PLAY AGAIN", true), observe(start_game)),
                (menu_button("MAIN MENU", false), observe(back_to_menu)),
            ],
        )],
    ));
}

pub fn pause_toggle(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut progress: ResMut<GameProgress>,
    mut virtual_time: ResMut<Time<Virtual>>,
    mut commands: Commands,
    overlays: Query<Entity, With<PauseOverlay>>,
) {
    if !keyboard.just_pressed(KeyCode::Escape) {
        return;
    }

    if progress.paused {
        progress.paused = false;
        virtual_time.unpause();
        for entity in &overlays {
            commands.entity(entity).despawn();
        }
    } else {
        progress.paused = true;
        virtual_time.pause();
        spawn_pause_overlay(&mut commands);
    }
}

fn spawn_pause_overlay(commands: &mut Commands) {
    commands.spawn((
        Camera2d,
        Camera {
            order: 5,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        PauseOverlay,
    ));

    commands.spawn((
        Node {
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            padding: UiRect::all(px(24.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.01, 0.035, 0.025, 0.72)),
        PauseOverlay,
        children![(
            Node {
                width: px(480.0),
                padding: UiRect::all(px(32.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Stretch,
                row_gap: px(14.0),
                border: UiRect::all(px(1.0)),
                border_radius: BorderRadius::all(px(24.0)),
                ..default()
            },
            BorderColor::all(Color::srgba(0.88, 0.93, 0.73, 0.28)),
            BackgroundColor(Color::srgba(0.025, 0.085, 0.052, 0.98)),
            children![
                (
                    Text::new("TAKE A BREATHER"),
                    TextFont { font_size: FontSize::Px(34.0), ..default() },
                    TextColor(CREAM),
                ),
                (
                    Text::new("The orchard can wait. Your run is paused."),
                    TextFont { font_size: FontSize::Px(14.0), ..default() },
                    TextColor(Color::srgb(0.80, 0.86, 0.76)),
                ),
                (menu_button("RESUME", true), observe(resume_paused)),
                (menu_button("RESTART RUN", false), observe(restart_paused)),
                (menu_button("MAIN MENU", false), observe(menu_from_pause)),
                (
                    Text::new("Press ESC to resume"),
                    TextFont { font_size: FontSize::Px(11.0), ..default() },
                    TextColor(Color::srgba(0.80, 0.88, 0.76, 0.72)),
                ),
            ],
        )],
    ));
}

fn resume_paused(
    _: On<Activate>,
    mut progress: ResMut<GameProgress>,
    mut virtual_time: ResMut<Time<Virtual>>,
    mut commands: Commands,
    overlays: Query<Entity, With<PauseOverlay>>,
) {
    progress.paused = false;
    virtual_time.unpause();
    for entity in &overlays {
        commands.entity(entity).despawn();
    }
}

fn restart_paused(
    _: On<Activate>,
    mut progress: ResMut<GameProgress>,
    mut virtual_time: ResMut<Time<Virtual>>,
    mut next_mode: ResMut<NextState<GameMode>>,
    mut commands: Commands,
    overlays: Query<Entity, With<PauseOverlay>>,
) {
    progress.paused = false;
    virtual_time.unpause();
    for entity in &overlays {
        commands.entity(entity).despawn();
    }
    next_mode.set(GameMode::Restarting);
}

fn menu_from_pause(
    _: On<Activate>,
    mut progress: ResMut<GameProgress>,
    mut virtual_time: ResMut<Time<Virtual>>,
    mut next_mode: ResMut<NextState<GameMode>>,
    mut commands: Commands,
    overlays: Query<Entity, With<PauseOverlay>>,
) {
    progress.paused = false;
    progress.finish_run();
    virtual_time.unpause();
    for entity in &overlays {
        commands.entity(entity).despawn();
    }
    next_mode.set(GameMode::Menu);
}

fn settings_option_button(label: &'static str, option: SettingsOption) -> impl Bundle {
    (
        Button,
        Hovered::default(),
        MenuButton { primary: false },
        Node {
            width: percent(100),
            height: px(38.0),
            padding: UiRect::horizontal(px(18.0)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(15.0)),
            ..default()
        },
        BorderColor::all(Color::srgba(0.92, 0.96, 0.83, 0.22)),
        BackgroundColor(Color::srgba(0.88, 0.94, 0.77, 0.08)),
        children![(
            Text::new(label),
            TextFont { font_size: FontSize::Px(15.0), ..default() },
            TextColor(CREAM),
            SettingsValueLabel(option),
        )],
    )
}

fn open_settings(
    _: On<Activate>,
    session: Res<CoopSession>,
    mut next_mode: ResMut<NextState<GameMode>>,
) {
    if session.role == SessionRole::Client {
        return;
    }
    next_mode.set(GameMode::Settings);
}

fn back_to_menu(
    _: On<Activate>,
    session: Res<CoopSession>,
    mut next_mode: ResMut<NextState<GameMode>>,
) {
    if session.role == SessionRole::Client {
        return;
    }
    next_mode.set(GameMode::Menu);
}

fn toggle_quality(_: On<Activate>, mut settings: ResMut<GameSettings>) {
    settings.quality_preset = (settings.quality_preset + 1) % 3;
    settings.high_quality_shadows = settings.quality_preset >= 1;
    settings.anti_aliasing = settings.quality_preset >= 2;
}

fn toggle_shadows(_: On<Activate>, mut settings: ResMut<GameSettings>) {
    settings.high_quality_shadows = !settings.high_quality_shadows;
}

fn toggle_camera(_: On<Activate>, mut settings: ResMut<GameSettings>) {
    settings.smooth_camera = !settings.smooth_camera;
}

fn toggle_controls(_: On<Activate>, mut settings: ResMut<GameSettings>) {
    settings.show_controls = !settings.show_controls;
}

fn toggle_anti_aliasing(_: On<Activate>, mut settings: ResMut<GameSettings>) {
    settings.anti_aliasing = !settings.anti_aliasing;
}

fn toggle_language(_: On<Activate>, mut settings: ResMut<GameSettings>) {
    settings.language = match settings.language {
        super::components::Language::English => super::components::Language::Russian,
        super::components::Language::Russian => super::components::Language::English,
    };
}

fn toggle_fullscreen(_: On<Activate>, mut settings: ResMut<GameSettings>) {
    settings.fullscreen = !settings.fullscreen;
}

fn cycle_resolution(_: On<Activate>, mut settings: ResMut<GameSettings>) {
    settings.resolution_index = (settings.resolution_index + 1) % 3;
}

fn cycle_volume(_: On<Activate>, mut settings: ResMut<GameSettings>) {
    settings.master_volume = match settings.master_volume {
        value if value > 0.90 => 0.75,
        value if value > 0.60 => 0.50,
        value if value > 0.35 => 0.25,
        value if value > 0.10 => 0.0,
        _ => 1.0,
    };
}

pub fn update_settings_labels(
    settings: Res<GameSettings>,
    mut labels: Query<(&mut Text, &SettingsValueLabel)>,
) {
    use super::components::Language;
    let russian = settings.language == Language::Russian;
    let quality = match (settings.quality_preset, russian) {
        (0, true) => "НИЗКОЕ", (1, true) => "СРЕДНЕЕ", (_, true) => "ВЫСОКОЕ",
        (0, false) => "LOW", (1, false) => "MEDIUM", (_, false) => "HIGH",
    };
    let resolution = match settings.resolution_index {
        0 => "1280 × 720",
        1 => "1600 × 900",
        _ => "1920 × 1080",
    };
    for (mut text, label) in &mut labels {
        let value = match label.0 {
            SettingsOption::Quality => format!("{}: {quality}", if russian { "КАЧЕСТВО ГРАФИКИ" } else { "QUALITY" }),
            SettingsOption::Shadows => format!("{}: {}", if russian { "ТЕНИ" } else { "SHADOWS" }, if settings.high_quality_shadows { if russian { "ВКЛ" } else { "ON" } } else { if russian { "ВЫКЛ" } else { "OFF" } }),
            SettingsOption::Camera => format!("{}: {}", if russian { "КАМЕРА" } else { "CAMERA" }, if settings.smooth_camera { if russian { "ПЛАВНАЯ" } else { "SMOOTH" } } else { if russian { "ПРЯМАЯ" } else { "DIRECT" } }),
            SettingsOption::Controls => format!("{}: {}", if russian { "ПОДСКАЗКИ" } else { "CONTROL HINTS" }, if settings.show_controls { if russian { "ВКЛ" } else { "ON" } } else { if russian { "ВЫКЛ" } else { "OFF" } }),
            SettingsOption::AntiAliasing => format!("{}: {}", if russian { "СГЛАЖИВАНИЕ" } else { "ANTI-ALIASING" }, if settings.anti_aliasing { "4X MSAA" } else { if russian { "ВЫКЛ" } else { "OFF" } }),
            SettingsOption::Language => format!("{}: {}", if russian { "ЯЗЫК" } else { "LANGUAGE" }, if russian { "РУССКИЙ" } else { "ENGLISH" }),
            SettingsOption::Fullscreen => format!("{}: {}", if russian { "РЕЖИМ ЭКРАНА" } else { "DISPLAY" }, if settings.fullscreen { if russian { "БЕЗ РАМОК" } else { "BORDERLESS" } } else { if russian { "ОКНО" } else { "WINDOWED" } }),
            SettingsOption::Resolution => format!("{}: {resolution}", if russian { "РАЗРЕШЕНИЕ" } else { "RESOLUTION" }),
            SettingsOption::Volume => format!("{}: {}%", if russian { "ГРОМКОСТЬ" } else { "MASTER VOLUME" }, (settings.master_volume * 100.0).round() as u32),
        };
        if text.0 != value { text.0 = value; }
    }
}

fn menu_button(label: &'static str, primary: bool) -> impl Bundle {
    let background = if primary {
        LEAF
    } else {
        Color::srgba(0.88, 0.94, 0.77, 0.08)
    };
    let foreground = if primary { INK } else { CREAM };

    (
        Button,
        Hovered::default(),
        MenuButton { primary },
        Node {
            width: percent(100),
            height: px(44.0),
            padding: UiRect::horizontal(px(18.0)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(15.0)),
            ..default()
        },
        BorderColor::all(Color::srgba(0.92, 0.96, 0.83, 0.22)),
        BackgroundColor(background),
        children![(
            Text::new(label),
            TextFont {
                font_size: FontSize::Px(16.0),
                ..default()
            },
            TextColor(foreground),
        )],
    )
}

fn start_game(
    _: On<Activate>,
    session: Res<CoopSession>,
    server: Option<Res<bevy_renet::RenetServer>>,
    mut next_mode: ResMut<NextState<GameMode>>,
) {
    if session.role == SessionRole::Client {
        return;
    }
    if session.role == SessionRole::Host
        && server.as_ref().is_none_or(|server| server.clients_id().is_empty())
    {
        warn!("Waiting for Player 2 before starting the co-op run.");
        return;
    }
    next_mode.set(GameMode::Playing);
}

fn quit_game(_: On<Activate>, mut exit: MessageWriter<AppExit>) {
    exit.write(AppExit::Success);
}

pub fn update_menu_button_styles(
    mut buttons: Query<(&Hovered, &MenuButton, &mut BackgroundColor), Changed<Hovered>>,
) {
    for (hovered, button, mut background) in &mut buttons {
        background.0 = if button.primary {
            if hovered.get() { LEAF_HOVER } else { LEAF }
        } else if hovered.get() {
            Color::srgba(0.88, 0.94, 0.77, 0.17)
        } else {
            Color::srgba(0.88, 0.94, 0.77, 0.08)
        };
    }
}

pub fn animate_menu_scene(
    time: Res<Time>,
    mut floating: Query<(&mut Transform, &MenuFloat)>,
) {
    let seconds = time.elapsed_secs();
    for (mut transform, float) in &mut floating {
        transform.translation.y =
            float.base_height + (seconds * float.speed + float.phase).sin() * 0.12;
        transform.rotate_y(time.delta_secs() * 0.28);
    }
}

pub fn cleanup_menu(mut commands: Commands, entities: Query<Entity, With<MenuEntity>>) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}

pub fn cleanup_game(mut commands: Commands, entities: Query<Entity, With<GameEntity>>) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}

pub fn cleanup_pause_overlay(
    mut commands: Commands,
    overlays: Query<Entity, With<PauseOverlay>>,
) {
    for entity in &overlays {
        commands.entity(entity).despawn();
    }
}

pub fn spawn_network_ui(mut commands: Commands, address: Res<NetworkAddressInput>, settings: Res<GameSettings>) {
    commands.spawn((Camera2d, Camera { order: 1, clear_color: ClearColorConfig::None, ..default() }, MenuEntity));
    commands.spawn((
        Node { width: percent(100), height: percent(100), align_items: AlignItems::Center, justify_content: JustifyContent::Center, padding: UiRect::all(px(24.0)), ..default() },
        BackgroundColor(Color::srgba(0.015, 0.055, 0.035, 0.45)), MenuEntity,
        children![(
            Node { width: px(560.0), padding: UiRect::all(px(32.0)), flex_direction: FlexDirection::Column, row_gap: px(8.0), border: UiRect::all(px(1.0)), border_radius: BorderRadius::all(px(24.0)), ..default() },
            BorderColor::all(Color::srgba(0.88, 0.93, 0.73, 0.24)),
            BackgroundColor(Color::srgba(0.025, 0.085, 0.052, 0.97)),
            children![
                (Text::new("PLAY TOGETHER"), TextFont { font_size: FontSize::Px(34.0), ..default() }, TextColor(CREAM)),
                (Text::new("Enter an IPv4 address using number keys, or auto-detect a local adapter."), TextFont { font_size: FontSize::Px(14.0), ..default() }, TextColor(Color::srgb(0.80, 0.86, 0.76))),
                (Text::new(if address.0.is_empty() { if settings.language == super::components::Language::Russian { "АДРЕС ХОСТА / ДРУГА: введите IP".to_owned() } else { "HOST / FRIEND IPv4: type numbers and dots".to_owned() } } else { address.0.clone() }), TextFont { font_size: FontSize::Px(21.0), ..default() }, TextColor(GOLD), NetworkAddressLabel, DynamicLocaleText),
                (Text::new(adapter_summary(&address, settings.language)), TextFont { font_size: FontSize::Px(11.0), ..default() }, TextColor(Color::srgb(0.76, 0.83, 0.72)), NetworkAdaptersLabel, DynamicLocaleText),
                (Text::new("Host: choose your Radmin VPN IP for a remote friend or LAN IP for the same router. Join: enter the host's address."), TextFont { font_size: FontSize::Px(12.0), ..default() }, TextColor(Color::srgb(0.76, 0.83, 0.72))),
                (menu_button("AUTO-DETECT MY IP", false), observe(auto_detect_address)),
                (menu_button("NEXT ADAPTER", false), observe(next_network_adapter)),
                (menu_button("HOST CO-OP SESSION", true), observe(host_from_lobby)),
                (menu_button("JOIN CO-OP SESSION", false), observe(join_from_lobby)),
                (menu_button("CLEAR ADDRESS", false), observe(clear_network_address)),
                (menu_button("BACK", false), observe(back_from_network)),
            ],
        )],
    ));
}

pub fn update_network_address(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut address: ResMut<NetworkAddressInput>,
    mut labels: Query<&mut Text, (With<NetworkAddressLabel>, Without<NetworkAdaptersLabel>)>,
    mut adapters: Query<&mut Text, (With<NetworkAdaptersLabel>, Without<NetworkAddressLabel>)>,
    settings: Res<GameSettings>,
) {
    if keyboard.just_pressed(KeyCode::Backspace) {
        address.0.pop();
    }
    let digits = [
        (KeyCode::Digit0, '0'), (KeyCode::Digit1, '1'), (KeyCode::Digit2, '2'),
        (KeyCode::Digit3, '3'), (KeyCode::Digit4, '4'), (KeyCode::Digit5, '5'),
        (KeyCode::Digit6, '6'), (KeyCode::Digit7, '7'), (KeyCode::Digit8, '8'),
        (KeyCode::Digit9, '9'), (KeyCode::Numpad0, '0'), (KeyCode::Numpad1, '1'),
        (KeyCode::Numpad2, '2'), (KeyCode::Numpad3, '3'), (KeyCode::Numpad4, '4'),
        (KeyCode::Numpad5, '5'), (KeyCode::Numpad6, '6'), (KeyCode::Numpad7, '7'),
        (KeyCode::Numpad8, '8'), (KeyCode::Numpad9, '9'),
    ];
    for (key, character) in digits {
        if keyboard.just_pressed(key) && address.0.len() < 21 {
            address.0.push(character);
        }
    }
    if keyboard.just_pressed(KeyCode::Period) && address.0.len() < 21 {
        address.0.push('.');
    }
    let display = if address.0.is_empty() {
        if settings.language == super::components::Language::Russian { "АДРЕС ХОСТА / ДРУГА: введите IP".to_owned() } else { "HOST / FRIEND IPv4: type numbers and dots".to_owned() }
    } else {
        address.0.clone()
    };
    for mut text in &mut labels {
        if text.0 != display { text.0 = display.clone(); }
    }
    let adapter_text = adapter_summary(&address, settings.language);
    for mut text in &mut adapters {
        if text.0 != adapter_text { text.0 = adapter_text.clone(); }
    }
}

fn adapter_summary(address: &NetworkAddressInput, language: super::components::Language) -> String {
    let russian = language == super::components::Language::Russian;
    if address.1.is_empty() {
        return if russian { "Адаптеры не найдены. Нажмите автоопределение или введите IP вручную.".to_owned() } else { "No adapters detected yet. Use AUTO-DETECT or enter an address manually.".to_owned() };
    }
    let mut lines = vec![if russian { "ДОСТУПНЫЕ IPv4-АДАПТЕРЫ".to_owned() } else { "AVAILABLE IPv4 ADAPTERS".to_owned()}];
    for (index, (name, ip)) in address.1.iter().enumerate() {
        let marker = if index == address.2 { ">" } else { " " };
        lines.push(format!("{marker} {name}: {ip}"));
    }
    lines.join("\n")
}

fn detect_local_ipv4_addresses() -> Vec<(String, String)> {
    let mut found = Vec::new();

    #[cfg(target_os = "windows")]
    {
        let script = "Get-NetIPAddress -AddressFamily IPv4 -ErrorAction SilentlyContinue | Where-Object { $_.IPAddress -notlike '127.*' -and $_.IPAddress -notlike '169.254.*' } | ForEach-Object { \"$($_.IPAddress)|$($_.InterfaceAlias)\" }";
        if let Ok(output) = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .output()
        {
            if output.status.success() {
                let text = String::from_utf8_lossy(&output.stdout);
                for line in text.lines() {
                    let Some((ip, name)) = line.trim().split_once('|') else { continue; };
                    if ip.parse::<std::net::Ipv4Addr>().is_ok()
                        && !ip.starts_with("127.")
                        && !ip.starts_with("169.254.")
                        && !found.iter().any(|(_, existing)| existing == ip)
                    {
                        found.push((name.trim().to_owned(), ip.to_owned()));
                    }
                }
            }
        }
    }

    #[cfg(not(target_os = "windows"))]
    {
        if let Ok(socket) = std::net::UdpSocket::bind("0.0.0.0:0") {
            if socket.connect("1.1.1.1:80").is_ok() {
                if let Ok(local) = socket.local_addr() {
                    if let std::net::IpAddr::V4(ip) = local.ip() {
                        found.push(("Default network route".to_owned(), ip.to_string()));
                    }
                }
            }
        }
    }

    found.sort_by_key(|(name, ip)| {
        let lower = name.to_ascii_lowercase();
        if lower.contains("radmin") || ip.starts_with("26.") { 0 }
        else if ip.starts_with("192.168.") || ip.starts_with("10.") || ip.starts_with("172.") { 1 }
        else { 2 }
    });
    found
}

fn auto_detect_address(
    _: On<Activate>,
    mut address: ResMut<NetworkAddressInput>,
) {
    address.1 = detect_local_ipv4_addresses();
    address.2 = 0;
    address.0 = address.1.first().map_or_else(String::new, |(_, ip)| ip.clone());
    if address.0.is_empty() {
        warn!("No usable IPv4 address was detected. Check the network adapter or enter the host address manually.");
    } else {
        info!("Selected local adapter address {}. Check the adapter list before sharing it.", address.0);
    }
}

fn next_network_adapter(
    _: On<Activate>,
    mut address: ResMut<NetworkAddressInput>,
) {
    if address.1.is_empty() {
        address.1 = detect_local_ipv4_addresses();
    }
    if address.1.is_empty() { return; }
    address.2 = (address.2 + 1) % address.1.len();
    address.0 = address.1[address.2].1.clone();
}

fn open_network(_: On<Activate>, mut address: ResMut<NetworkAddressInput>, mut next: ResMut<NextState<GameMode>>) { address.0.clear(); next.set(GameMode::Network); }
fn clear_network_address(_: On<Activate>, mut address: ResMut<NetworkAddressInput>) { address.0.clear(); }
fn back_from_network(_: On<Activate>, mut next: ResMut<NextState<GameMode>>) { next.set(GameMode::Menu); }

fn host_from_lobby(_: On<Activate>, address: Res<NetworkAddressInput>, mut exit: MessageWriter<AppExit>) {
    let value = address.0.trim();
    if value.parse::<std::net::Ipv4Addr>().is_err() { warn!("Enter a valid local or Radmin VPN IPv4 address before hosting."); return; }
    let Ok(executable) = std::env::current_exe() else { return; };
    match std::process::Command::new(executable).arg("--host").arg(value).spawn() { Ok(_) => { exit.write(AppExit::Success); }, Err(error) => { warn!("Could not start the host session: {error}"); } }
}

fn join_from_lobby(_: On<Activate>, address: Res<NetworkAddressInput>, mut exit: MessageWriter<AppExit>) {
    let value = address.0.trim();
    let socket = if value.contains(':') { value.to_owned() } else { format!("{value}:47821") };
    if socket.parse::<std::net::SocketAddr>().is_err() { warn!("Enter a valid host IPv4 address, optionally followed by :47821."); return; }
    let Ok(executable) = std::env::current_exe() else { return; };
    match std::process::Command::new(executable).arg("--join").arg(socket).spawn() { Ok(_) => { exit.write(AppExit::Success); }, Err(error) => { warn!("Could not start the client session: {error}"); } }
}
