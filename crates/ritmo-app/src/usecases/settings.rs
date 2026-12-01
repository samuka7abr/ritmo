//! Configurações tipadas (`setting`) e o controle do "Dia completo".
//!
//! Chave ausente ou com valor inválido vale o padrão de `docs/dados/banco.md`.

use chrono::{NaiveDate, NaiveDateTime, NaiveTime, Timelike};
use ritmo_domain::backup::{last_backup_text, parse_last_backup};
use ritmo_domain::reminders::{DndWindow, NotificationSettings, TimedAlert, parse_hhmm};
use ritmo_domain::units::{EnergyUnit, WaterUnit, WeightUnit};

use super::reminders;
use super::today;
use crate::app::App;
use crate::error::AppResult;

const THEME: &str = "theme";
const UNIT_WATER: &str = "unit.water";
const UNIT_ENERGY: &str = "unit.energy";
const UNIT_WEIGHT: &str = "unit.weight";
const TIME_FORMAT: &str = "time.format";
const WEEK_FIRST_DAY: &str = "week.first_day";
const HOME_SCREEN: &str = "home.screen";
const NOTIFY_REMINDERS: &str = "notify.reminders";
const NOTIFY_DAILY_SUMMARY: &str = "notify.daily_summary";
const NOTIFY_DAILY_SUMMARY_ENABLED: &str = "notify.daily_summary.enabled";
const NOTIFY_STREAK_RISK: &str = "notify.streak_risk";
const NOTIFY_STREAK_RISK_ENABLED: &str = "notify.streak_risk.enabled";
const NOTIFY_DND: &str = "notify.dnd";
const NOTIFY_DND_ENABLED: &str = "notify.dnd.enabled";
const HAPTICS: &str = "feedback.haptics";
const SOUNDS: &str = "feedback.sounds";
const CONFIRM_UNCHECK: &str = "confirm.uncheck";
const DAY_COMPLETE_SHOWN_ON: &str = "ui.day_complete_shown_on";
const BACKUP_LAST_AT: &str = "backup.last_at";

/// Valores de `time.format` que a tela de Configurações grava. PROVISÓRIO: o schema só documenta
/// `24h`; o outro valor, `12h`, é a escolha da tela (banco.md, "Configurações padrão").
pub const TIME_FORMAT_24H: &str = "24h";
pub const TIME_FORMAT_12H: &str = "12h";

/// Valores de `home.screen` que a tela de Configurações grava, na ordem do seletor (as quatro
/// abas). PROVISÓRIO: o schema só documenta `dashboard` (banco.md, "Configurações padrão").
pub const HOME_SCREENS: [&str; 4] = ["dashboard", "calendar", "habits", "analytics"];

/// Aba em que o app abre (`home.screen`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HomeScreen {
    #[default]
    Dashboard,
    Calendar,
    Habits,
    Analytics,
}

impl HomeScreen {
    /// Valor gravado em `home.screen`. Desconhecido ou vazio abre o Dashboard.
    pub fn parse(s: &str) -> Self {
        match s {
            "calendar" => HomeScreen::Calendar,
            "habits" => HomeScreen::Habits,
            "analytics" => HomeScreen::Analytics,
            _ => HomeScreen::Dashboard,
        }
    }
}

impl AppSettings {
    /// A aba inicial escolhida em Configurações.
    pub fn home(&self) -> HomeScreen {
        HomeScreen::parse(&self.home_screen)
    }
}

/// `theme`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Theme {
    Light,
    Dark,
    #[default]
    System,
}

impl Theme {
    pub fn as_str(self) -> &'static str {
        match self {
            Theme::Light => "light",
            Theme::Dark => "dark",
            Theme::System => "system",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "light" => Some(Theme::Light),
            "dark" => Some(Theme::Dark),
            "system" => Some(Theme::System),
            _ => None,
        }
    }
}

/// Todas as configurações que as telas usam.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppSettings {
    pub theme: Theme,
    pub water_unit: WaterUnit,
    pub energy_unit: EnergyUnit,
    pub weight_unit: WeightUnit,
    /// `time.format`, texto cru (`24h`; o outro valor não está definido).
    pub time_format: String,
    /// `week.first_day`: 0 = domingo, 1 = segunda... 6 = sábado.
    pub week_first_day: u8,
    /// `home.screen`, texto cru (`dashboard`).
    pub home_screen: String,
    pub notifications: NotificationSettings,
    /// `feedback.haptics`: vibrar ao concluir.
    pub haptics: bool,
    /// `feedback.sounds`.
    pub sounds: bool,
    /// `confirm.uncheck`: pedir confirmação ao desmarcar.
    pub confirm_uncheck: bool,
}

impl Default for AppSettings {
    /// Padrões da migration 0001.
    fn default() -> Self {
        AppSettings {
            theme: Theme::System,
            water_unit: WaterUnit::Ml,
            energy_unit: EnergyUnit::Kcal,
            weight_unit: WeightUnit::Kg,
            time_format: "24h".to_string(),
            week_first_day: 0,
            home_screen: "dashboard".to_string(),
            notifications: NotificationSettings::default(),
            haptics: true,
            sounds: false,
            confirm_uncheck: false,
        }
    }
}

fn read_text(app: &App, key: &str) -> AppResult<Option<String>> {
    app.store().get_setting(key)
}

fn read_bool(app: &App, key: &str, default: bool) -> AppResult<bool> {
    Ok(match read_text(app, key)?.as_deref() {
        Some("1") => true,
        Some("0") => false,
        _ => default,
    })
}

fn read_time(app: &App, key: &str, default: NaiveTime) -> AppResult<NaiveTime> {
    Ok(read_text(app, key)?
        .and_then(|value| parse_hhmm(&value))
        .unwrap_or(default))
}

fn bool_text(value: bool) -> &'static str {
    if value { "1" } else { "0" }
}

fn hhmm(time: NaiveTime) -> String {
    format!("{:02}:{:02}", time.hour(), time.minute())
}

/// Lê todas as configurações.
pub fn load_settings(app: &App) -> AppResult<AppSettings> {
    let defaults = AppSettings::default();
    let notify_defaults = defaults.notifications;

    let dnd_enabled = read_bool(app, NOTIFY_DND_ENABLED, notify_defaults.dnd.enabled)?;
    let dnd = read_text(app, NOTIFY_DND)?
        .and_then(|value| DndWindow::parse(&value, dnd_enabled))
        .unwrap_or(DndWindow {
            enabled: dnd_enabled,
            ..notify_defaults.dnd
        });

    let notifications = NotificationSettings {
        reminders_enabled: read_bool(app, NOTIFY_REMINDERS, notify_defaults.reminders_enabled)?,
        daily_summary: TimedAlert {
            enabled: read_bool(
                app,
                NOTIFY_DAILY_SUMMARY_ENABLED,
                notify_defaults.daily_summary.enabled,
            )?,
            time: read_time(
                app,
                NOTIFY_DAILY_SUMMARY,
                notify_defaults.daily_summary.time,
            )?,
        },
        streak_risk: TimedAlert {
            enabled: read_bool(
                app,
                NOTIFY_STREAK_RISK_ENABLED,
                notify_defaults.streak_risk.enabled,
            )?,
            time: read_time(app, NOTIFY_STREAK_RISK, notify_defaults.streak_risk.time)?,
        },
        dnd,
    };

    Ok(AppSettings {
        theme: read_text(app, THEME)?
            .and_then(|v| Theme::parse(&v))
            .unwrap_or(defaults.theme),
        water_unit: read_text(app, UNIT_WATER)?
            .and_then(|v| WaterUnit::parse(&v))
            .unwrap_or(defaults.water_unit),
        energy_unit: read_text(app, UNIT_ENERGY)?
            .and_then(|v| EnergyUnit::parse(&v))
            .unwrap_or(defaults.energy_unit),
        weight_unit: read_text(app, UNIT_WEIGHT)?
            .and_then(|v| WeightUnit::parse(&v))
            .unwrap_or(defaults.weight_unit),
        time_format: read_text(app, TIME_FORMAT)?.unwrap_or(defaults.time_format),
        week_first_day: read_text(app, WEEK_FIRST_DAY)?
            .and_then(|v| v.parse::<u8>().ok())
            .filter(|day| *day <= 6)
            .unwrap_or(defaults.week_first_day),
        home_screen: read_text(app, HOME_SCREEN)?.unwrap_or(defaults.home_screen),
        notifications,
        haptics: read_bool(app, HAPTICS, defaults.haptics)?,
        sounds: read_bool(app, SOUNDS, defaults.sounds)?,
        confirm_uncheck: read_bool(app, CONFIRM_UNCHECK, defaults.confirm_uncheck)?,
    })
}

/// Grava todas as configurações numa transação e reagenda os alarmes (os
/// avisos e o não perturbe mudam o que deve ficar agendado).
pub fn save_settings(app: &App, settings: &AppSettings) -> AppResult<()> {
    let notify = &settings.notifications;
    let week_first_day = settings.week_first_day.min(6).to_string();
    let dnd = format!("{}-{}", hhmm(notify.dnd.start), hhmm(notify.dnd.end));
    let daily_summary = hhmm(notify.daily_summary.time);
    let streak_risk = hhmm(notify.streak_risk.time);

    let entries: [(&str, &str); 17] = [
        (THEME, settings.theme.as_str()),
        (UNIT_WATER, settings.water_unit.as_str()),
        (UNIT_ENERGY, settings.energy_unit.as_str()),
        (UNIT_WEIGHT, settings.weight_unit.as_str()),
        (TIME_FORMAT, &settings.time_format),
        (WEEK_FIRST_DAY, &week_first_day),
        (HOME_SCREEN, &settings.home_screen),
        (NOTIFY_REMINDERS, bool_text(notify.reminders_enabled)),
        (NOTIFY_DAILY_SUMMARY, &daily_summary),
        (
            NOTIFY_DAILY_SUMMARY_ENABLED,
            bool_text(notify.daily_summary.enabled),
        ),
        (NOTIFY_STREAK_RISK, &streak_risk),
        (
            NOTIFY_STREAK_RISK_ENABLED,
            bool_text(notify.streak_risk.enabled),
        ),
        (NOTIFY_DND, &dnd),
        (NOTIFY_DND_ENABLED, bool_text(notify.dnd.enabled)),
        (HAPTICS, bool_text(settings.haptics)),
        (SOUNDS, bool_text(settings.sounds)),
        (CONFIRM_UNCHECK, bool_text(settings.confirm_uncheck)),
    ];
    app.store().set_settings(&entries)?;
    reminders::refresh(app);
    Ok(())
}

/// Lê, aplica a edição e grava. Devolve as configurações novas.
pub fn update_settings(app: &App, edit: impl FnOnce(&mut AppSettings)) -> AppResult<AppSettings> {
    let mut settings = load_settings(app)?;
    edit(&mut settings);
    save_settings(app, &settings)?;
    Ok(settings)
}

/// `Theme.dark`: tema escolhido, ou o do sistema quando `system`.
pub fn dark_mode(app: &App) -> AppResult<bool> {
    Ok(match load_settings(app)?.theme {
        Theme::Dark => true,
        Theme::Light => false,
        Theme::System => app.platform().system_theme_is_dark(),
    })
}

/// "Vibração ao concluir" ligada?
pub fn haptics_enabled(app: &App) -> AppResult<bool> {
    read_bool(app, HAPTICS, AppSettings::default().haptics)
}

/// Dia em que a tela "Dia completo" foi exibida por último. `None` = nunca.
pub fn day_complete_shown_on(app: &App) -> AppResult<Option<NaiveDate>> {
    Ok(read_text(app, DAY_COMPLETE_SHOWN_ON)?.and_then(|value| value.parse::<NaiveDate>().ok()))
}

/// A tela "Dia completo" deve abrir agora? Sim quando todos os hábitos
/// programados de hoje (sem os pulados) estão concluídos e ela ainda não foi
/// exibida hoje. Só vale para hoje. Quem exibe chama `mark_day_complete_shown`.
pub fn day_complete_should_show(app: &App) -> AppResult<bool> {
    let today = app.today();
    if day_complete_shown_on(app)? == Some(today) {
        return Ok(false);
    }
    Ok(today::day_summary(app, today)?.is_perfect())
}

/// Grava hoje em `ui.day_complete_shown_on`: não reaparece no mesmo dia, mesmo
/// que o usuário desmarque um hábito e conclua de novo.
pub fn mark_day_complete_shown(app: &App) -> AppResult<()> {
    app.store()
        .set_setting(DAY_COMPLETE_SHOWN_ON, &app.today().to_string())
}

/// Data e hora da última exportação com sucesso (`backup.last_at`). `None` = nunca (sem linha ou
/// texto inválido).
pub fn last_backup_at(app: &App) -> AppResult<Option<NaiveDateTime>> {
    Ok(read_text(app, BACKUP_LAST_AT)?.and_then(|value| parse_last_backup(&value)))
}

/// Grava `backup.last_at`. Só o caso de uso de exportar chama, depois do sucesso.
pub(crate) fn record_last_backup(app: &App, at: NaiveDateTime) -> AppResult<()> {
    app.store()
        .set_setting(BACKUP_LAST_AT, &last_backup_text(at))
}

/// Os quatro toggles de "Notificações locais".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationToggle {
    Reminders,
    DailySummary,
    StreakRisk,
    DoNotDisturb,
}

impl NotificationToggle {
    /// Este aviso gera notificação, e portanto precisa da permissão do Android? O não perturbe
    /// só suprime, então ligá-lo não pede permissão (PROVISÓRIO).
    pub fn needs_permission(self) -> bool {
        !matches!(self, NotificationToggle::DoNotDisturb)
    }
}

/// Resultado de ligar ou desligar um aviso.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotificationChange {
    /// As configurações depois da mudança.
    pub settings: AppSettings,
    /// Ligou um aviso e o Android não permite notificações: a tela mostra o aviso curto.
    pub permission_blocked: bool,
}

/// Liga ou desliga um aviso e grava na hora. Ao ligar um aviso que gera notificação, pede a
/// permissão ao Android (assíncrono no Android 13+; PROVISÓRIO: o aviso de bloqueio mostra o
/// estado do momento e some quando a tela é aberta de novo com a permissão dada).
pub fn set_notification(
    app: &App,
    which: NotificationToggle,
    enabled: bool,
) -> AppResult<NotificationChange> {
    let settings = update_settings(app, |settings| {
        let notify = &mut settings.notifications;
        match which {
            NotificationToggle::Reminders => notify.reminders_enabled = enabled,
            NotificationToggle::DailySummary => notify.daily_summary.enabled = enabled,
            NotificationToggle::StreakRisk => notify.streak_risk.enabled = enabled,
            NotificationToggle::DoNotDisturb => notify.dnd.enabled = enabled,
        }
    })?;
    let mut permission_blocked = false;
    if enabled && which.needs_permission() {
        app.platform().request_notification_permission();
        permission_blocked = !app.platform().notifications_allowed();
    }
    Ok(NotificationChange {
        settings,
        permission_blocked,
    })
}

/// Há aviso que gera notificação ligado, mas o Android não permite notificações? A tela mostra
/// o aviso curto ao abrir.
pub fn notifications_blocked(app: &App) -> AppResult<bool> {
    let notify = load_settings(app)?.notifications;
    let any_on =
        notify.reminders_enabled || notify.daily_summary.enabled || notify.streak_risk.enabled;
    Ok(any_on && !app.platform().notifications_allowed())
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;

    use super::*;
    use crate::testing::{TestEnv, checkbox, date, test_env, time};
    use crate::usecases::checkin::toggle_checkbox;
    use crate::usecases::habits::create_habit;

    fn setup_with_one_habit() -> (TestEnv, ritmo_domain::ids::HabitId) {
        let env = test_env();
        let id = create_habit(&env.app, checkbox("Ler")).expect("cria o hábito");
        (env, id)
    }

    #[test]
    fn defaults_apply_when_no_setting_exists() {
        let env = test_env();
        let settings = load_settings(&env.app).expect("lê");
        assert_eq!(settings, AppSettings::default());
        assert_eq!(settings.theme, Theme::System);
        assert!(settings.haptics);
        assert!(!settings.sounds);
        assert!(settings.notifications.dnd.enabled);
    }

    #[test]
    fn saved_settings_round_trip() {
        let env = test_env();
        let saved = update_settings(&env.app, |s| {
            s.theme = Theme::Dark;
            s.water_unit = WaterUnit::Oz;
            s.energy_unit = EnergyUnit::Kj;
            s.weight_unit = WeightUnit::Lb;
            s.week_first_day = 1;
            s.haptics = false;
            s.sounds = true;
            s.confirm_uncheck = true;
            s.notifications.reminders_enabled = false;
            s.notifications.daily_summary.time = time(20, 30);
            s.notifications.streak_risk.enabled = false;
            s.notifications.dnd.start = time(23, 0);
            s.notifications.dnd.end = time(6, 30);
            s.notifications.dnd.enabled = false;
        })
        .expect("atualiza");
        let loaded = load_settings(&env.app).expect("lê");
        assert_eq!(loaded, saved);
        assert_eq!(loaded.theme, Theme::Dark);
        assert_eq!(loaded.notifications.daily_summary.time, time(20, 30));
        assert_eq!(loaded.notifications.dnd.start, time(23, 0));
        assert!(!loaded.notifications.dnd.enabled);
    }

    #[test]
    fn invalid_values_fall_back_to_defaults() {
        let env = test_env();
        let store = env.app.store();
        store.set_setting(THEME, "roxo").expect("grava");
        store.set_setting(WEEK_FIRST_DAY, "9").expect("grava");
        store.set_setting(NOTIFY_DND, "lixo").expect("grava");
        store.set_setting(HAPTICS, "talvez").expect("grava");
        let settings = load_settings(&env.app).expect("lê");
        let defaults = AppSettings::default();
        assert_eq!(settings.theme, defaults.theme);
        assert_eq!(settings.week_first_day, 0);
        assert_eq!(settings.notifications.dnd, defaults.notifications.dnd);
        assert!(settings.haptics);
    }

    #[test]
    fn dark_mode_follows_the_theme_and_the_system() {
        let env = test_env();
        env.platform.set_system_dark(true);
        assert!(dark_mode(&env.app).expect("lê"), "system escuro");
        update_settings(&env.app, |s| s.theme = Theme::Light).expect("grava");
        assert!(!dark_mode(&env.app).expect("lê"), "claro vence o sistema");
        update_settings(&env.app, |s| s.theme = Theme::Dark).expect("grava");
        env.platform.set_system_dark(false);
        assert!(dark_mode(&env.app).expect("lê"), "escuro vence o sistema");
    }

    #[test]
    fn day_complete_shows_only_when_every_habit_is_done() {
        let (env, id) = setup_with_one_habit();
        assert!(!day_complete_should_show(&env.app).expect("lê"), "pendente");
        toggle_checkbox(&env.app, id, env.app.today()).expect("marca");
        assert!(day_complete_should_show(&env.app).expect("lê"), "concluído");
    }

    #[test]
    fn day_complete_does_not_show_on_a_day_without_habits() {
        let env = test_env();
        assert!(!day_complete_should_show(&env.app).expect("lê"));
    }

    #[test]
    fn day_complete_shows_once_per_day() {
        let (env, id) = setup_with_one_habit();
        let today = env.app.today();
        toggle_checkbox(&env.app, id, today).expect("marca");
        assert!(day_complete_should_show(&env.app).expect("lê"));
        mark_day_complete_shown(&env.app).expect("grava");
        assert_eq!(day_complete_shown_on(&env.app).expect("lê"), Some(today));
        assert!(
            !day_complete_should_show(&env.app).expect("lê"),
            "já exibida"
        );

        // Desmarcar e concluir de novo no mesmo dia não reabre a tela.
        toggle_checkbox(&env.app, id, today).expect("desmarca");
        toggle_checkbox(&env.app, id, today).expect("marca");
        assert!(!day_complete_should_show(&env.app).expect("lê"));
    }

    #[test]
    fn day_complete_is_available_again_the_next_day() {
        let (env, id) = setup_with_one_habit();
        let today = env.app.today();
        toggle_checkbox(&env.app, id, today).expect("marca");
        mark_day_complete_shown(&env.app).expect("grava");

        env.clock.advance(TimeDelta::days(1));
        let tomorrow = env.app.today();
        assert_eq!(tomorrow, date(2026, 12, 1));
        assert!(
            !day_complete_should_show(&env.app).expect("lê"),
            "amanhã pendente"
        );
        toggle_checkbox(&env.app, id, tomorrow).expect("marca");
        assert!(day_complete_should_show(&env.app).expect("lê"));
    }

    #[test]
    fn skipped_habits_do_not_block_day_complete() {
        let (env, id) = setup_with_one_habit();
        let other = create_habit(&env.app, checkbox("Meditar")).expect("cria");
        let today = env.app.today();
        toggle_checkbox(&env.app, id, today).expect("marca");
        assert!(
            !day_complete_should_show(&env.app).expect("lê"),
            "falta Meditar"
        );
        crate::usecases::checkin::skip_habit(&env.app, other, today).expect("pula");
        assert!(day_complete_should_show(&env.app).expect("lê"));
    }

    // Configurações: unidades, formato de hora e tela inicial gravados pela tela.

    #[test]
    fn time_format_and_home_screen_round_trip() {
        let env = test_env();
        let saved = update_settings(&env.app, |s| {
            s.time_format = TIME_FORMAT_12H.to_string();
            s.home_screen = HOME_SCREENS[2].to_string();
            s.week_first_day = 1;
        })
        .expect("grava");
        let loaded = load_settings(&env.app).expect("lê");
        assert_eq!(loaded, saved);
        assert_eq!(loaded.time_format, "12h");
        assert_eq!(loaded.home_screen, "habits");
        assert_eq!(loaded.home(), HomeScreen::Habits);
        assert_eq!(loaded.week_first_day, 1);
    }

    #[test]
    fn every_home_screen_option_maps_to_its_tab_and_unknown_opens_the_dashboard() {
        let tabs: Vec<HomeScreen> = HOME_SCREENS.iter().map(|s| HomeScreen::parse(s)).collect();
        assert_eq!(
            tabs,
            vec![
                HomeScreen::Dashboard,
                HomeScreen::Calendar,
                HomeScreen::Habits,
                HomeScreen::Analytics
            ]
        );
        assert_eq!(HomeScreen::parse(""), HomeScreen::Dashboard);
        assert_eq!(HomeScreen::parse("settings"), HomeScreen::Dashboard);
        assert_eq!(AppSettings::default().home(), HomeScreen::Dashboard);
    }

    // Último backup.

    #[test]
    fn last_backup_is_never_until_a_backup_is_recorded() {
        let env = test_env();
        assert_eq!(last_backup_at(&env.app).expect("lê"), None);
        let moment = crate::testing::at(date(2026, 11, 21), 9, 30);
        record_last_backup(&env.app, moment).expect("grava");
        assert_eq!(last_backup_at(&env.app).expect("lê"), Some(moment));
        assert_eq!(
            env.app.store().get_setting(BACKUP_LAST_AT).expect("lê"),
            Some("2026-11-21T09:30:00".to_string())
        );
    }

    #[test]
    fn invalid_last_backup_text_means_never() {
        let env = test_env();
        env.app
            .store()
            .set_setting(BACKUP_LAST_AT, "ontem")
            .expect("grava");
        assert_eq!(last_backup_at(&env.app).expect("lê"), None);
    }

    // Notificações e permissão.

    #[test]
    fn turning_on_a_notification_requests_the_permission() {
        let env = test_env();
        for which in [
            NotificationToggle::Reminders,
            NotificationToggle::DailySummary,
            NotificationToggle::StreakRisk,
        ] {
            let change = set_notification(&env.app, which, true).expect("liga");
            assert!(!change.permission_blocked, "permitido");
        }
        assert_eq!(env.platform.permission_requests(), 3);
    }

    #[test]
    fn turning_off_a_notification_does_not_request_the_permission() {
        let env = test_env();
        set_notification(&env.app, NotificationToggle::Reminders, false).expect("desliga");
        assert_eq!(env.platform.permission_requests(), 0);
        assert!(
            !load_settings(&env.app)
                .expect("lê")
                .notifications
                .reminders_enabled
        );
    }

    #[test]
    fn do_not_disturb_never_requests_the_permission() {
        let env = test_env();
        env.platform.set_notifications_blocked(true);
        let change =
            set_notification(&env.app, NotificationToggle::DoNotDisturb, true).expect("liga");
        assert_eq!(env.platform.permission_requests(), 0);
        assert!(!change.permission_blocked, "não gera notificação");
    }

    #[test]
    fn blocked_notifications_are_reported_after_the_toggle_is_saved() {
        let env = test_env();
        env.platform.set_notifications_blocked(true);
        let change =
            set_notification(&env.app, NotificationToggle::DailySummary, true).expect("liga");
        assert!(change.permission_blocked);
        assert!(
            change.settings.notifications.daily_summary.enabled,
            "gravou mesmo assim"
        );
        assert!(notifications_blocked(&env.app).expect("lê"));

        env.platform.set_notifications_blocked(false);
        assert!(!notifications_blocked(&env.app).expect("lê"));
    }

    #[test]
    fn nothing_is_blocked_when_every_notification_is_off() {
        let env = test_env();
        env.platform.set_notifications_blocked(true);
        update_settings(&env.app, |s| {
            s.notifications.reminders_enabled = false;
            s.notifications.daily_summary.enabled = false;
            s.notifications.streak_risk.enabled = false;
        })
        .expect("desliga");
        assert!(!notifications_blocked(&env.app).expect("lê"));
    }

    #[test]
    fn a_notification_toggle_rebuilds_the_alarms() {
        let env = test_env();
        create_habit(&env.app, checkbox("Ler")).expect("cria");
        let before = env.platform.schedule_calls();
        set_notification(&env.app, NotificationToggle::DailySummary, false).expect("desliga");
        assert!(env.platform.schedule_calls() > before);
    }
}
