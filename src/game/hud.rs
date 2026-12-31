use bevy::prelude::*;

use super::components::{GameEntity, GameProgress, HudText};

pub fn spawn_hud(mut commands: Commands) {
    commands.spawn((Camera2d, Camera { order: 1, clear_color: ClearColorConfig::None, ..default() }, GameEntity));

    commands.spawn((
        Text::new("ORCHARD RUSH   •   LEVEL 01\nAPPLES  0 / 16"),
        TextFont {
            font_size: FontSize::Px(20.0),
            ..default()
        },
        TextColor(Color::srgb(0.10, 0.17, 0.10)),
        Node {
            position_type: PositionType::Absolute,
            top: px(20.0),
            left: px(22.0),
            padding: UiRect::axes(px(18.0), px(13.0)),
            border_radius: BorderRadius::all(px(14.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.98, 0.96, 0.84, 0.88)),
        HudText,
        GameEntity,
    ));

    commands.spawn((
        Text::new("SPACE  JUMP     A / ←  BRAKE     D / →  SPEED     SHIFT  BOOST\nESC  RETURN TO MENU"),
        TextFont {
            font_size: FontSize::Px(13.0),
            ..default()
        },
        TextColor(Color::srgb(0.98, 0.96, 0.84)),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(18.0),
            left: px(22.0),
            padding: UiRect::axes(px(14.0), px(10.0)),
            border_radius: BorderRadius::all(px(10.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.04, 0.12, 0.065, 0.76)),
        GameEntity,
    ));
}

pub fn update_hud(progress: Res<GameProgress>, mut hud: Query<&mut Text, With<HudText>>) {
    if !progress.is_changed() {
        return;
    }

    for mut text in &mut hud {
        text.0 = format!(
            "ORCHARD RUSH   •   LEVEL 01\nAPPLES  {} / {}",
            progress.apples, progress.total_apples
        );
    }
}
