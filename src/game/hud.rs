use bevy::prelude::*;

use super::components::{ChallengeKind, ControlsHint, GameEntity, GameProgress, GameSettings, HudText};
use super::localization::translate;
use super::network::{CoopSession, SessionRole};

fn objective_label(kind: ChallengeKind, russian: bool) -> &'static str {
    match (kind, russian) {
        (ChallengeKind::CollectApples, true) => "СОБЕРИТЕ ЯБЛОКИ",
        (ChallengeKind::TravelDistance, true) => "ПРОЕДЬТЕ ДИСТАНЦИЮ",
        (ChallengeKind::CollectPowerUps, true) => "НАЙДИТЕ УСИЛЕНИЯ",
        (ChallengeKind::CollectApples, false) => "COLLECT APPLES",
        (ChallengeKind::TravelDistance, false) => "TRAVEL DISTANCE",
        (ChallengeKind::CollectPowerUps, false) => "FIND POWER-UPS",
    }
}

fn hud_string(progress: &GameProgress, settings: &GameSettings, session: &CoopSession) -> String {
    let russian = settings.language == super::components::Language::Russian;
    let status = translate(settings.language, &session.status);
    let objective = objective_label(progress.challenge_kind, russian);
    let combo = if progress.combo >= 2 {
        format!("x{}", progress.combo)
    } else {
        "—".to_owned()
    };
    let objective_status = if progress.challenge_completed {
        if russian { "ВЫПОЛНЕНО +500".to_owned() } else { "COMPLETE +500".to_owned() }
    } else {
        format!("{}/{}", progress.challenge_progress, progress.challenge_target)
    };

    if russian {
        format!(
            "БЕСКОНЕЧНЫЙ САД\n{status}\nДИСТАНЦИЯ  {} м    СЧЁТ  {}\nЯБЛОКИ  {}    ЖИЗНИ  {}/3\nКОМБО {combo}   ЗОЛОТЫЕ ЯБЛОКИ {}   ТРЮКИ {}\nЦЕЛЬ  {objective}  {objective_status}\nУСИЛЕНИЯ  ЩИТ {}   МАГНИТ {:.0}с   РЫВОК {:.0}с",
            progress.distance as u32,
            progress.score,
            progress.apples,
            progress.lives,
            progress.golden_apples,
            progress.near_misses,
            progress.shield_charges,
            progress.magnet_timer,
            progress.boost_timer,
        )
    } else {
        format!(
            "ENDLESS ORCHARD\n{status}\nDISTANCE  {} m     SCORE  {}\nAPPLES  {}     LIVES  {}/3\nCOMBO {combo}   GOLDEN APPLES {}   NEAR-MISSES {}\nOBJECTIVE  {objective}  {objective_status}\nPOWER-UPS  SHIELD {}   MAGNET {:.0}s   BOOST {:.0}s",
            progress.distance as u32,
            progress.score,
            progress.apples,
            progress.lives,
            progress.golden_apples,
            progress.near_misses,
            progress.shield_charges,
            progress.magnet_timer,
            progress.boost_timer,
        )
    }
}

fn controls_hint(session: &CoopSession, russian: bool) -> &'static str {
    match (session.role, russian) {
        (SessionRole::Solo, true) => "ПРОБЕЛ — ПРЫЖОК • A/← — ТОРМОЗ • D/→ — УСКОРЕНИЕ • SHIFT — РЫВОК\nW/S ИЛИ ↑/↓ — СМЕНА ПОЛОСЫ • ESC — ПАУЗА",
        (SessionRole::Host, true) => "P1: ПРОБЕЛ — ПРЫЖОК • W/S — ПОЛОСА • A/D — СКОРОСТЬ • LSHIFT — РЫВОК\nP2: ENTER — ПРЫЖОК • ↑/↓ — ПОЛОСА • ←/→ — СКОРОСТЬ • RSHIFT — РЫВОК",
        (SessionRole::Client, true) => "ИГРОК 2: ENTER — ПРЫЖОК • ↑/↓ — СМЕНА ПОЛОСЫ\n←/→ — ТОРМОЗ/УСКОРЕНИЕ • RSHIFT — РЫВОК",
        (SessionRole::Solo, false) => "SPACE  JUMP   •   A/D  BRAKE/ACCELERATE   •   SHIFT  BOOST\nW/S OR ARROWS  CHANGE LANE   •   ESC  PAUSE",
        (SessionRole::Host, false) => "P1: SPACE JUMP • W/S LANE • A/D SPEED • LSHIFT BOOST\nP2: ENTER JUMP • ↑/↓ LANE • ←/→ SPEED • RSHIFT BOOST",
        (SessionRole::Client, false) => "PLAYER 2: ENTER JUMP • ↑/↓ CHANGE LANE\n←/→ BRAKE/ACCELERATE • RIGHT SHIFT BOOST",
    }
}

pub fn spawn_hud(mut commands: Commands, session: Res<CoopSession>, settings: Res<GameSettings>, progress: Res<GameProgress>) {
    commands.spawn((
        Camera2d,
        Camera { order: 1, clear_color: ClearColorConfig::None, ..default() },
        GameEntity,
    ));

    commands.spawn((
        Text::new(hud_string(&progress, &settings, &session)),
        TextFont { font_size: FontSize::Px(16.0), ..default() },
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
        Text::new(controls_hint(&session, settings.language == super::components::Language::Russian)),
        TextFont { font_size: FontSize::Px(13.0), ..default() },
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
    mut hud: Query<&mut Text, (With<HudText>, Without<ControlsHint>)>,
    mut hints: Query<(&mut Text, &mut Node), (With<ControlsHint>, Without<HudText>)>,
) {
    if progress.is_changed() || session.is_changed() || settings.is_changed() {
        for mut text in &mut hud {
            text.0 = hud_string(&progress, &settings, &session);
        }
        let hint = controls_hint(&session, settings.language == super::components::Language::Russian);
        for (mut text, _) in &mut hints {
            if text.0 != hint { text.0 = hint.to_owned(); }
        }
    }

    let target_display = if settings.show_controls { Display::Flex } else { Display::None };
    for (_, mut node) in &mut hints {
        if node.display != target_display { node.display = target_display; }
    }
}
