use bevy::prelude::*;

use super::components::{
    ChallengeKind, ControlsHint, GameEntity, GameProgress, GameSettings, HudText,
};
use super::localization::translate;
use super::network::{CoopSession, SessionRole};

fn objective_label(kind: ChallengeKind, russian: bool) -> &'static str {
    match (kind, russian) {
        (ChallengeKind::CollectApples, true) => "ЯБЛОКИ",
        (ChallengeKind::TravelDistance, true) => "ДИСТАНЦИЯ",
        (ChallengeKind::CollectPowerUps, true) => "УСИЛЕНИЯ",
        (ChallengeKind::CollectApples, false) => "APPLES",
        (ChallengeKind::TravelDistance, false) => "DISTANCE",
        (ChallengeKind::CollectPowerUps, false) => "POWER-UPS",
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
        if russian { "ГОТОВО +500".to_owned() } else { "DONE +500".to_owned() }
    } else {
        format!("{}/{}", progress.challenge_progress, progress.challenge_target)
    };

    if russian {
        format!(
            "САД • {status}\n{} м  |  СЧЁТ {}\nЯБЛОКИ {} • ЖИЗНИ {}/3 • КОМБО {combo}\nЗОЛОТЫЕ {} • ТРЮКИ {}\nЦЕЛЬ: {objective} {objective_status} • ЩИТ {} МАГНИТ {:.0}с РЫВОК {:.0}с",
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
            "ORCHARD • {status}\n{} m  |  SCORE {}\nAPPLES {} • LIVES {}/3 • COMBO {combo}\nGOLDEN {} • TRICKS {}\nGOAL: {objective} {objective_status} • SHIELD {} MAGNET {:.0}s BOOST {:.0}s",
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
        (SessionRole::Solo, true) =>
            "F1 — СКРЫТЬ • ПРОБЕЛ — ПРЫЖОК • SHIFT — РЫВОК\nW/S ИЛИ ↑/↓ — ПОЛОСА • A/D — СКОРОСТЬ",
        (SessionRole::Host, true) =>
            "F1 — СКРЫТЬ • P1: ПРОБЕЛ / W-S / A-D / LSHIFT\nP2: ENTER / ↑↓ / ←→ / RSHIFT",
        (SessionRole::Client, true) =>
            "F1 — СКРЫТЬ • ENTER — ПРЫЖОК • ↑/↓ — ПОЛОСА\n←/→ — СКОРОСТЬ • RSHIFT — РЫВОК",
        (SessionRole::Solo, false) =>
            "F1 HIDE • SPACE JUMP • SHIFT BOOST\nW/S OR ↑/↓ LANE • A/D SPEED",
        (SessionRole::Host, false) =>
            "F1 HIDE • P1: SPACE / W-S / A-D / LSHIFT\nP2: ENTER / ↑↓ / ←→ / RSHIFT",
        (SessionRole::Client, false) =>
            "F1 HIDE • ENTER JUMP • ↑/↓ LANE\n←/→ SPEED • RIGHT SHIFT BOOST",
    }
}

pub fn spawn_hud(
    mut commands: Commands,
    session: Res<CoopSession>,
    settings: Res<GameSettings>,
    progress: Res<GameProgress>,
) {
    commands.spawn((
        Camera2d,
        Camera { order: 1, clear_color: ClearColorConfig::None, ..default() },
        GameEntity,
    ));

    // Small status card leaves the centre and lower part of the track clear.
    commands.spawn((
        Text::new(hud_string(&progress, &settings, &session)),
        TextFont { font_size: FontSize::Px(13.0), ..default() },
        TextColor(Color::srgb(0.10, 0.17, 0.10)),
        Node {
            position_type: PositionType::Absolute,
            top: px(14.0),
            left: px(14.0),
            max_width: px(520.0),
            padding: UiRect::axes(px(12.0), px(9.0)),
            border: UiRect::all(px(1.0)),
            border_radius: BorderRadius::all(px(12.0)),
            ..default()
        },
        BorderColor::all(Color::srgba(0.38, 0.48, 0.25, 0.18)),
        BackgroundColor(Color::srgba(0.98, 0.96, 0.84, 0.84)),
        HudText,
        GameEntity,
    ));

    // Controls are hidden on first launch; F1 and Settings can show this small card.
    commands.spawn((
        Text::new(controls_hint(
            &session,
            settings.language == super::components::Language::Russian,
        )),
        TextFont { font_size: FontSize::Px(11.0), ..default() },
        TextColor(Color::srgb(0.98, 0.96, 0.84)),
        Node {
            position_type: PositionType::Absolute,
            bottom: px(14.0),
            right: px(16.0),
            max_width: px(360.0),
            padding: UiRect::axes(px(9.0), px(7.0)),
            border_radius: BorderRadius::all(px(8.0)),
            display: if settings.show_controls { Display::Flex } else { Display::None },
            ..default()
        },
        BackgroundColor(Color::srgba(0.04, 0.12, 0.065, 0.68)),
        ControlsHint,
        GameEntity,
    ));
}

pub fn toggle_controls_overlay(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut settings: ResMut<GameSettings>,
) {
    if keyboard.just_pressed(KeyCode::F1) {
        settings.show_controls = !settings.show_controls;
    }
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
