use bevy::prelude::*;

use super::components::{GameSettings, Language, SettingsValueLabel};

pub fn translate(language: Language, source: &str) -> String {
    if language == Language::English {
        return match source {
            "НЕМНОГО ХАОСА В САДУ" => "A LITTLE ORCHARD CHAOS".to_owned(),
            "ВПЕРЁД, НАВСТРЕЧУ ХАОСУ!" => "ROLL INTO TROUBLE.".to_owned(),
            "Быстрая поездка по саду с испытаниями,\nусилениями и множеством неожиданностей." => "A speedy orchard run with rotating challenges,\npower-ups and plenty of ways to get into trouble.".to_owned(),
            "ОДИНОЧНАЯ ИГРА • ДРУГА МОЖНО ПРИГЛАСИТЬ В СЕТЕВОМ РЕЖИМЕ" => "SOLO MODE • USE PLAY WITH A FRIEND FOR CO-OP".to_owned(),
            "СОЗДАТЕЛЬ КОМНАТЫ • СООБЩИТЕ ДРУГУ СВОЙ IP" => "HOST SESSION • SHARE YOUR VPN OR LAN IP".to_owned(),
            "ИГРОК 2 • ОЖИДАНИЕ ЗАПУСКА ОТ ХОСТА" => "PLAYER 2 • WAIT FOR THE HOST TO START THE RUN".to_owned(),
            "ЛИЧНЫЙ РЕКОРД" => "PERSONAL BEST".to_owned(),
            "ПРОБЕЛ — ПРЫЖОК   W/S — ПОЛОСА\nA — ТОРМОЗ   D — УСКОРЕНИЕ   SHIFT — РЫВОК" => "SPACE  JUMP     W / S  CHANGE LANE\nA  BRAKE     D  ACCELERATE     SHIFT  BOOST".to_owned(),
            "БЕСКОНЕЧНЫЙ САД • ВЕРСИЯ 0.7.0" => "ENDLESS ORCHARD  •  VERSION 0.7.0 ORCHARD REWORK".to_owned(),
            "ОРИГИНАЛЬНОЕ ПРИКЛЮЧЕНИЕ В ЯБЛОНЕВОМ САДУ" => "AN ORIGINAL ORCHARD ADVENTURE".to_owned(),
            "НАСТРОЙКИ ИГРЫ" => "GAME SETTINGS".to_owned(),
            "Настройте графику, управление, язык и окно игры." => "Tune graphics, controls, language and the game window.".to_owned(),
            "УПРАВЛЕНИЕ" => "CONTROLS".to_owned(),
            "ПРОБЕЛ — прыжок     A / ← — тормоз\nD / → — ускорение     SHIFT — рывок\nW / S или ↑ / ↓ — смена полосы" => "SPACE  Jump     A / LEFT  Brake\nD / RIGHT  Accelerate     SHIFT  Boost\nW / S or UP / DOWN  Change lane".to_owned(),
            "Изменения применяются сразу. ESC возвращает в меню." => "Changes apply immediately. ESC also returns to the menu.".to_owned(),
            "ВОЗВРАТ В МЕНЮ" => "BACK TO MENU".to_owned(),
            "ГРАФИКА" => "GRAPHICS".to_owned(),
            "ТЕНИ" => "SHADOWS".to_owned(),
            "КАМЕРА" => "CAMERA".to_owned(),
            "ПОДСКАЗКИ УПРАВЛЕНИЯ" => "CONTROL HINTS".to_owned(),
            "СГЛАЖИВАНИЕ" => "ANTI-ALIASING".to_owned(),
            "ЯЗЫК" => "LANGUAGE".to_owned(),
            "ПОЛНЫЙ ЭКРАН" => "FULLSCREEN".to_owned(),
            "РАЗРЕШЕНИЕ" => "RESOLUTION".to_owned(),
            "ГРОМКОСТЬ" => "MASTER VOLUME".to_owned(),
            "ВЫСОКОЕ" => "HIGH".to_owned(),
            "СРЕДНЕЕ" => "MEDIUM".to_owned(),
            "НИЗКОЕ" => "LOW".to_owned(),
            "ПЛАВНАЯ" => "SMOOTH".to_owned(),
            "ПРЯМАЯ" => "DIRECT".to_owned(),
            "ВКЛ" => "ON".to_owned(),
            "ВЫКЛ" => "OFF".to_owned(),
            "РУССКИЙ" => "RUSSIAN".to_owned(),
            "АНГЛИЙСКИЙ" => "ENGLISH".to_owned(),
            "ДА" => "ON".to_owned(),
            "НЕТ" => "OFF".to_owned(),
            "ОКНО" => "WINDOWED".to_owned(),
            "БЕЗ РАМОК" => "BORDERLESS".to_owned(),
            "НОВЫЙ ЛИЧНЫЙ РЕКОРД!" => "NEW PERSONAL BEST!".to_owned(),
            "ЗАЕЗД ЗАВЕРШЁН" => "RUN COMPLETE".to_owned(),
            "Бабушке нужен отдых. Сад никуда не денется." => "Granny needs a little rest. The orchard will still be here.".to_owned(),
            "ВАШ РЕЗУЛЬТАТ" => "YOUR SCORE".to_owned(),
            "ДИСТАНЦИЯ" => "DISTANCE".to_owned(),
            "ЯБЛОКИ" => "APPLES".to_owned(),
            "ИСПЫТАНИЕ" => "CHALLENGE".to_owned(),
            "РЕКОРД" => "BEST SCORE".to_owned(),
            "ПРОЙДЕНО +500" => "COMPLETE +500".to_owned(),
            "НЕ ПРОЙДЕНО" => "INCOMPLETE".to_owned(),
            "ИГРАТЬ СНОВА" => "PLAY AGAIN".to_owned(),
            "ГЛАВНОЕ МЕНЮ" => "MAIN MENU".to_owned(),
            "ПЕРЕДЫШКА" => "TAKE A BREATHER".to_owned(),
            "Сад подождёт. Заезд поставлен на паузу." => "The orchard can wait. Your run is paused.".to_owned(),
            "ПРОДОЛЖИТЬ" => "RESUME".to_owned(),
            "ПЕРЕЗАПУСТИТЬ ЗАЕЗД" => "RESTART RUN".to_owned(),
            "Нажмите ESC, чтобы продолжить" => "Press ESC to resume".to_owned(),
            "ИГРА ПО СЕТИ" => "PLAY TOGETHER".to_owned(),
            "Введите IPv4-адрес клавишами с цифрами и точкой." => "Enter an IPv4 address using number keys and the period key.".to_owned(),
            "Введите IPv4-адрес клавишами или выберите сетевой адаптер автоматически." => "Enter an IPv4 address using number keys, or auto-detect a local adapter.".to_owned(),
            "ПРОБЕЛ — прыжок • A / ← — тормоз • D / → — ускорение\nW / S или ↑ / ↓ — смена полосы • SHIFT — рывок • ESC — пауза" => "SPACE  Jump • A / LEFT  Brake • D / RIGHT  Accelerate\nW / S or UP / DOWN  Change lane • SHIFT  Boost • ESC  Pause".to_owned(),
            "АДРЕС ХОСТА / ДРУГА: введите IP" => "HOST / FRIEND IPv4: type numbers and dots".to_owned(),
            "Для хоста выберите свой LAN или Radmin IP. Для подключения введите адрес хоста." => "HOST: use your LAN address for a local friend or Radmin VPN for a remote friend. JOIN: enter the host address.".to_owned(),
            "ОПРЕДЕЛИТЬ МОЙ IP" => "AUTO-DETECT MY IP".to_owned(),
            "СЛЕДУЮЩИЙ АДАПТЕР" => "NEXT ADAPTER".to_owned(),
            "СОЗДАТЬ КОМНАТУ" => "HOST CO-OP SESSION".to_owned(),
            "ПОДКЛЮЧИТЬСЯ" => "JOIN CO-OP SESSION".to_owned(),
            "ОЧИСТИТЬ АДРЕС" => "CLEAR ADDRESS".to_owned(),
            "НАЗАД" => "BACK".to_owned(),
            "Введите корректный IP-адрес." => "Enter a valid IPv4 address.".to_owned(),
            "IP не найден — проверьте VPN или сеть." => "No address found. Check your VPN or network.".to_owned(),
            "ОДИНОЧНЫЙ ЗАЕЗД" => "SOLO RUN".to_owned(),
            "ХОСТ • ОЖИДАНИЕ ИГРОКА 2" => "HOST • WAITING FOR PLAYER 2".to_owned(),
            "ХОСТ • ИГРОК 2 ПОДКЛЮЧЁН" => "HOST • PLAYER 2 CONNECTED".to_owned(),
            "ПОДКЛЮЧЕНИЕ…" => "CONNECTING…".to_owned(),
            "ПОДКЛЮЧЕНО • ИГРОК 2" => "CONNECTED • PLAYER 2".to_owned(),
            "ТАЙМ-АУТ • ПРОВЕРЬТЕ IP И БРАНДМАУЭР" => "CONNECTION TIMEOUT • CHECK IP / FIREWALL".to_owned(),
            "НАСТРОЙКИ" => "SETTINGS".to_owned(),
            "НАЧАТЬ ЗАЕЗД" => "START ROLLING".to_owned(),
            "ИГРАТЬ С ДРУГОМ" => "PLAY WITH A FRIEND".to_owned(),
            "ВЫЙТИ ИЗ ИГРЫ" => "QUIT TO DESKTOP".to_owned(),
            "Настройте графику, язык, экран и звук." => "Tune graphics, language, display and sound.".to_owned(),
            "Введите IPv4-адрес клавишами или выберите сетевой адаптер автоматически." => "Enter an IPv4 address using number keys, or auto-detect a local adapter.".to_owned(),
            "Хост: выберите Radmin VPN для удалённого друга или LAN для домашней сети. Подключение: введите IP хоста." => "Host: choose your Radmin VPN IP for a remote friend or LAN IP for the same router. Join: enter the host's address.".to_owned(),
            "ДОСТУПНЫЕ IPv4-АДАПТЕРЫ" => "AVAILABLE IPv4 ADAPTERS".to_owned(),
            "Адаптеры не найдены. Нажмите автоопределение или введите IP вручную." => "No adapters detected yet. Use AUTO-DETECT or enter an address manually.".to_owned(),
            "Настройки сохраняются автоматически. Полноэкранный режим работает без рамок." => "Settings are saved automatically. Fullscreen uses borderless mode.".to_owned(),
            "ОДИНОЧНЫЙ ЗАЕЗД" => "SOLO RUN".to_owned(),
            "ХОСТ • ОЖИДАНИЕ ИГРОКА 2" => "HOST • WAITING ON UDP 47821".to_owned(),
            "ХОСТ • ИГРОК 2 ПОДКЛЮЧЁН" => "HOST • PLAYER 2 CONNECTED".to_owned(),
            "ПОДКЛЮЧЕНИЕ…" => "CONNECTING TO HOST…".to_owned(),
            "ПОДКЛЮЧЕНО • ИГРОК 2" => "CONNECTED • PLAYER 2".to_owned(),
            "ТАЙМ-АУТ • ПРОВЕРЬТЕ IP И БРАНДМАУЭР" => "CONNECTION TIMEOUT • CHECK IP / FIREWALL".to_owned(),
            _ => {
                if let Some(value) = source.strip_prefix("ЛИЧНЫЙ РЕКОРД  ") {
                    return format!("PERSONAL BEST  {value}");
                }
                if let Some(value) = source.strip_prefix("ДИСТАНЦИЯ     ") {
                    return format!("DISTANCE     {value}");
                }
                if let Some(value) = source.strip_prefix("ЯБЛОКИ        ") {
                    return format!("APPLES       {value}");
                }
                if let Some(value) = source.strip_prefix("РЕКОРД        ") {
                    return format!("BEST SCORE   {value}");
                }
                source.to_owned()
            },
        };
    }

    match source {
        "A LITTLE ORCHARD CHAOS" => "НЕМНОГО ХАОСА В САДУ".to_owned(),
        "ROLL INTO TROUBLE." => "ВПЕРЁД, НАВСТРЕЧУ ХАОСУ!".to_owned(),
        "A speedy orchard run with rotating challenges,\npower-ups and plenty of ways to get into trouble." => "Быстрая поездка по саду с испытаниями,\nусилениями и множеством неожиданностей.".to_owned(),
        "SOLO MODE • USE HOST / JOIN SESSION SCRIPTS FOR CO-OP" | "SOLO MODE • USE PLAY WITH A FRIEND FOR CO-OP" => "ОДИНОЧНАЯ ИГРА • ДРУГА МОЖНО ПРИГЛАСИТЬ В СЕТЕВОМ РЕЖИМЕ".to_owned(),
        "HOST SESSION • SHARE YOUR RADMIN VPN IP • UDP 47821" | "HOST SESSION • SHARE YOUR VPN OR LAN IP" => "СОЗДАТЕЛЬ КОМНАТЫ • СООБЩИТЕ ДРУГУ СВОЙ IP".to_owned(),
        "PLAYER 2 • WAIT FOR THE HOST TO START THE RUN" => "ИГРОК 2 • ОЖИДАНИЕ ЗАПУСКА ОТ ХОСТА".to_owned(),
        "PERSONAL BEST" => "ЛИЧНЫЙ РЕКОРД".to_owned(),
        "SPACE  JUMP     W / S  CHANGE LANE\nA  BRAKE     D  ACCELERATE     SHIFT  BOOST" => "ПРОБЕЛ — ПРЫЖОК   W/S — ПОЛОСА\nA — ТОРМОЗ   D — УСКОРЕНИЕ   SHIFT — РЫВОК".to_owned(),
        "ENDLESS ORCHARD  •  VERSION 0.7.0 ORCHARD REWORK" => "БЕСКОНЕЧНЫЙ САД • ВЕРСИЯ 0.7.0".to_owned(),
        "AN ORIGINAL ORCHARD ADVENTURE" => "ОРИГИНАЛЬНОЕ ПРИКЛЮЧЕНИЕ В ЯБЛОНЕВОМ САДУ".to_owned(),
        "GAME SETTINGS" => "НАСТРОЙКИ ИГРЫ".to_owned(),
        "Tune the visuals and the way the camera follows Granny." => "Настройте графику, управление, язык и окно игры.".to_owned(),
        "CONTROLS" => "УПРАВЛЕНИЕ".to_owned(),
        "SPACE  Jump     A / LEFT  Brake\nD / RIGHT  Accelerate     SHIFT  Boost\nW / S or UP / DOWN  Change lane" => "ПРОБЕЛ — прыжок     A / ← — тормоз\nD / → — ускорение     SHIFT — рывок\nW / S или ↑ / ↓ — смена полосы".to_owned(),
        "Changes apply immediately. ESC also returns to the menu." => "Изменения применяются сразу. ESC возвращает в меню.".to_owned(),
        "BACK TO MENU" => "ВОЗВРАТ В МЕНЮ".to_owned(),
        "SETTINGS" => "НАСТРОЙКИ".to_owned(),
        "START ROLLING" => "НАЧАТЬ ЗАЕЗД".to_owned(),
        "PLAY WITH A FRIEND" => "ИГРАТЬ С ДРУГОМ".to_owned(),
        "QUIT TO DESKTOP" => "ВЫЙТИ ИЗ ИГРЫ".to_owned(),
        "Tune graphics, language, display and sound." => "Настройте графику, язык, экран и звук.".to_owned(),
        "Enter an IPv4 address using number keys, or auto-detect a local adapter." => "Введите IPv4-адрес клавишами или выберите сетевой адаптер автоматически.".to_owned(),
        "SPACE  Jump • A / LEFT  Brake • D / RIGHT  Accelerate\nW / S or UP / DOWN  Change lane • SHIFT  Boost • ESC  Pause" => "ПРОБЕЛ — прыжок • A / ← — тормоз • D / → — ускорение\nW / S или ↑ / ↓ — смена полосы • SHIFT — рывок • ESC — пауза".to_owned(),
        "Host: choose your Radmin VPN IP for a remote friend or LAN IP for the same router. Join: enter the host's address." => "Хост: выберите Radmin VPN для удалённого друга или LAN для домашней сети. Подключение: введите IP хоста.".to_owned(),
        "AVAILABLE IPv4 ADAPTERS" => "ДОСТУПНЫЕ IPv4-АДАПТЕРЫ".to_owned(),
        "No adapters detected yet. Use AUTO-DETECT or enter an address manually." => "Адаптеры не найдены. Нажмите автоопределение или введите IP вручную.".to_owned(),
        "Settings are saved automatically. Fullscreen uses borderless mode." => "Настройки сохраняются автоматически. Полноэкранный режим работает без рамок.".to_owned(),
        "NEW PERSONAL BEST!" => "НОВЫЙ ЛИЧНЫЙ РЕКОРД!".to_owned(),
        "RUN COMPLETE" => "ЗАЕЗД ЗАВЕРШЁН".to_owned(),
        "Granny needs a little rest. The orchard will still be here." => "Бабушке нужен отдых. Сад никуда не денется.".to_owned(),
        "YOUR SCORE" => "ВАШ РЕЗУЛЬТАТ".to_owned(),
        "CHALLENGE    COMPLETE  +500" => "ИСПЫТАНИЕ    ПРОЙДЕНО  +500".to_owned(),
        "CHALLENGE    INCOMPLETE" => "ИСПЫТАНИЕ    НЕ ПРОЙДЕНО".to_owned(),
        "PLAY AGAIN" => "ИГРАТЬ СНОВА".to_owned(),
        "MAIN MENU" => "ГЛАВНОЕ МЕНЮ".to_owned(),
        "TAKE A BREATHER" => "ПЕРЕДЫШКА".to_owned(),
        "The orchard can wait. Your run is paused." => "Сад подождёт. Заезд поставлен на паузу.".to_owned(),
        "RESUME" => "ПРОДОЛЖИТЬ".to_owned(),
        "RESTART RUN" => "ПЕРЕЗАПУСТИТЬ ЗАЕЗД".to_owned(),
        "Press ESC to resume" => "Нажмите ESC, чтобы продолжить".to_owned(),
        "PLAY TOGETHER" => "ИГРА ПО СЕТИ".to_owned(),
        "Enter an IPv4 address. The game will reopen directly in the selected network mode." => "Введите IPv4-адрес клавишами с цифрами и точкой.".to_owned(),
        "HOST / FRIEND IPv4: type numbers and dots" => "АДРЕС ХОСТА / ДРУГА: введите IP".to_owned(),
        "HOST: enter your LAN address for a local friend, or your Radmin VPN address for a remote friend. JOIN: enter the host address." => "Для хоста выберите свой LAN или Radmin IP. Для подключения введите адрес хоста.".to_owned(),
        "AUTO-DETECT MY IP" => "ОПРЕДЕЛИТЬ МОЙ IP".to_owned(),
        "NEXT ADAPTER" => "СЛЕДУЮЩИЙ АДАПТЕР".to_owned(),
        "HOST CO-OP SESSION" => "СОЗДАТЬ КОМНАТУ".to_owned(),
        "JOIN CO-OP SESSION" => "ПОДКЛЮЧИТЬСЯ".to_owned(),
        "CLEAR ADDRESS" => "ОЧИСТИТЬ АДРЕС".to_owned(),
        "BACK" => "НАЗАД".to_owned(),
        "SOLO RUN" => "ОДИНОЧНЫЙ ЗАЕЗД".to_owned(),
        "HOST • WAITING ON UDP 47821" => "ХОСТ • ОЖИДАНИЕ ИГРОКА 2".to_owned(),
        "HOST • PLAYER 2 CONNECTED" => "ХОСТ • ИГРОК 2 ПОДКЛЮЧЁН".to_owned(),
        "CONNECTING TO HOST…" => "ПОДКЛЮЧЕНИЕ…".to_owned(),
        "CONNECTED • PLAYER 2" => "ПОДКЛЮЧЕНО • ИГРОК 2".to_owned(),
        "CONNECTION TIMEOUT • CHECK IP / FIREWALL" => "ТАЙМ-АУТ • ПРОВЕРЬТЕ IP И БРАНДМАУЭР".to_owned(),
        _ => {
            if let Some(value) = source.strip_prefix("PERSONAL BEST  ") {
                return format!("ЛИЧНЫЙ РЕКОРД  {value}");
            }
            if let Some(value) = source.strip_prefix("DISTANCE     ") {
                return format!("ДИСТАНЦИЯ     {value}");
            }
            if let Some(value) = source.strip_prefix("APPLES       ") {
                return format!("ЯБЛОКИ        {value}");
            }
            if let Some(value) = source.strip_prefix("BEST SCORE   ") {
                return format!("РЕКОРД        {value}");
            }
            source.to_owned()
        }
    }
}

#[derive(Component)]
pub struct SessionStatusText;

#[derive(Component)]
pub struct DynamicLocaleText;

pub fn localize_ui_text(
    settings: Res<GameSettings>,
    mut texts: Query<&mut Text, (Without<SettingsValueLabel>, Without<SessionStatusText>, Without<DynamicLocaleText>)>,
) {
    for mut text in &mut texts {
        let translated = translate(settings.language, &text.0);
        if translated != text.0 {
            text.0 = translated;
        }
    }
}
