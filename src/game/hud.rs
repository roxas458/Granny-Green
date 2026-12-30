use bevy::prelude::*;

use super::components::{GameProgress, HudText};

pub fn spawn_hud(mut commands: Commands) {
    commands.spawn((
        Text::new("GRANNY GREEN\nApples: 0\n\nSPACE  Jump\nA / LEFT  Brake\nD / RIGHT  Speed up\nSHIFT  Boost"),
        TextFont {
            font_size: FontSize::Px(22.0),
            ..default()
        },
        TextColor(Color::srgb(0.10, 0.16, 0.11)),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(22.0),
            top: Val::Px(18.0),
            ..default()
        },
        HudText,
    ));
}

pub fn update_hud(progress: Res<GameProgress>, mut hud: Query<&mut Text, With<HudText>>) {
    if !progress.is_changed() {
        return;
    }

    for mut text in &mut hud {
        text.0 = format!(
            "GRANNY GREEN\nApples: {}\n\nSPACE  Jump\nA / LEFT  Brake\nD / RIGHT  Speed up\nSHIFT  Boost",
            progress.apples
        );
    }
}
