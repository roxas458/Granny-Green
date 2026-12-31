use bevy::prelude::*;

use super::components::{ControlsHint, GameEntity, GameProgress, GameSettings, HudText};
use super::network::{CoopSession, SessionRole};

pub fn spawn_hud(mut commands: Commands, session: Res<CoopSession>) {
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
        Text::new(format!("ENDLESS ORCHARD\n{}\nDISTANCE  0 m     SCORE  0\nAPPLES  0     LIVES  3/3\nOBJECTIVE  COLLECT 10 APPLES  0/10\nPOWER-UPS  SHIELD 0   MAGNET 0s   BOOST 0s", session.status)),
        TextFont {
            font_size: FontSize::Px(16.0),
            ..default()
        },
        TextColor(Color::srgb(0.10, 0.17, 0.10)),
        Node {
            position_type: PositionType::Absolute,
            top: px(20.0),
            left: px(22.0),
            padding: UiRect::axes(px(18.0), px(13.0)),
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(14.0)),
            ..default()
        },
        BorderColor::all(Color::srgba(0.38, 0.48, 0.25, 0.25)),
        BackgroundColor(Color::srgba(0.98, 0.96, 0.84, 0.93)),
        HudText,
        GameEntity,
    ));

    commands.spawn((
        Text::new(match session.role {
            SessionRole::Solo => "SPACE  JUMP   •   A/D  BRAKE/ACCELERATE   •   SHIFT  BOOST\nW/S OR ARROWS  CHANGE LANE   •   ESC  PAUSE",
            SessionRole::Host => "P1: SPACE JUMP • W/S LANE • A/D SPEED • LSHIFT BOOST\nP2: ENTER JUMP • ↑/↓ LANE • ←/→ SPEED • RSHIFT BOOST",
            SessionRole::Client => "PLAYER 2: ENTER JUMP • ↑/↓ CHANGE LANE\n←/→ BRAKE/ACCELERATE • RIGHT SHIFT BOOST",
        }),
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
        BackgroundColor(Color::srgba(0.04, 0.12, 0.065, 0.82)),
        ControlsHint,
        GameEntity,
    ));

}

pub fn update_hud(
    progress: Res<GameProgress>,
    settings: Res<GameSettings>,
    session: Res<CoopSession>,
    mut hud: Query<&mut Text, With<HudText>>,
    mut hints: Query<&mut Node, With<ControlsHint>>,
) {
    if progress.is_changed() || session.is_changed() {
        for mut text in &mut hud {
            let objective = match progress.challenge_kind {
                super::components::ChallengeKind::CollectApples => "COLLECT APPLES",
                super::components::ChallengeKind::TravelDistance => "TRAVEL DISTANCE",
                super::components::ChallengeKind::CollectPowerUps => "FIND POWER-UPS",
            };
            let objective_status = if progress.challenge_completed {
                "COMPLETE +500".to_owned()
            } else {
                format!("{}/{}", progress.challenge_progress, progress.challenge_target)
            };
            text.0 = format!(
                "ENDLESS ORCHARD\n{}\nDISTANCE  {} m     SCORE  {}\nAPPLES  {}     LIVES  {}/3\nOBJECTIVE  {}  {}\nPOWER-UPS  SHIELD {}   MAGNET {:.0}s   BOOST {:.0}s",
                session.status,
                progress.distance as u32,
                progress.score,
                progress.apples,
                progress.lives,
                objective,
                objective_status,
                progress.shield_charges,
                progress.magnet_timer,
                progress.boost_timer,
            );
        }
    }

    let target_display = if settings.show_controls {
        Display::Flex
    } else {
        Display::None
    };
    for mut node in &mut hints {
        if node.display != target_display {
            node.display = target_display;
        }
    }
}
