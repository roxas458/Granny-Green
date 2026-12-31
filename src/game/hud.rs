use bevy::prelude::*;

use super::components::{ControlsHint, GameEntity, GameProgress, GameSettings, HudText};

pub fn spawn_hud(mut commands: Commands) {
    commands.spawn((
        Camera2d,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        GameEntity,
    ));

    commands.spawn((
        Text::new("ENDLESS ORCHARD\nDISTANCE  0 m     APPLES  0"),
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
        BackgroundColor(Color::srgba(0.98, 0.96, 0.84, 0.90)),
        HudText,
        GameEntity,
    ));

    commands.spawn((
        Text::new("SPACE  JUMP   •   A  BRAKE   •   D  ACCELERATE   •   SHIFT  BOOST\nW / S or ↑ / ↓  CHANGE LANE   •   ESC  MENU"),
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
        BackgroundColor(Color::srgba(0.04, 0.12, 0.065, 0.80)),
        ControlsHint,
        GameEntity,
    ));
}

pub fn update_hud(
    progress: Res<GameProgress>,
    settings: Res<GameSettings>,
    mut hud: Query<&mut Text, With<HudText>>,
    mut hints: Query<&mut Node, With<ControlsHint>>,
) {
    if progress.is_changed() {
        for mut text in &mut hud {
            text.0 = format!(
                "ENDLESS ORCHARD\nDISTANCE  {} m     APPLES  {}",
                progress.distance as u32,
                progress.apples
            );
        }
    }

    if settings.is_changed() {
        for mut node in &mut hints {
            node.display = if settings.show_controls {
                Display::Flex
            } else {
                Display::None
            };
        }
    }
}
