//! Configurações. Spec: docs/telas/configuracoes.md.
//!
//! Lê e grava `setting` pelos casos de uso de `ritmo-app` (`usecases::settings`), faz o backup
//! (`usecases::backup`) e guarda aqui só o que é da tela: as máquinas de confirmação de importar
//! e de apagar tudo (domínio: `ritmo_domain::backup`) e qual seletor está aberto.
//!
//! Cada toque grava na hora (não há botão Salvar) e relê tudo do banco (`fill`): o que a tela
//! mostra é sempre o que está gravado.

use std::cell::RefCell;
use std::path::Path;

use chrono::{NaiveDateTime, NaiveTime};
use ritmo_app::ports::BackupPicker;
use ritmo_app::usecases::backup::{self, ExportResult, ImportResult, StorageInfo};
use ritmo_app::usecases::settings::{
    self, AppSettings, HOME_SCREENS, NotificationToggle, TIME_FORMAT_12H, TIME_FORMAT_24H,
    Theme as ThemeSetting,
};
use ritmo_app::{AppError, AppResult, Platform, ValidationError};
use ritmo_domain::backup::{BackupFileProblem, ImportFlow, WipeFlow};
use ritmo_domain::units::{EnergyUnit, WaterUnit, WeightUnit};
use slint::ComponentHandle;

use crate::ctx::UiCtx;
use crate::format;
use crate::theme::{self, ThemePreference};
use crate::{
    ConfiguracoesDialog, ConfiguracoesNoticeKind, ConfiguracoesPicker, ConfiguracoesState,
};

// ---------------------------------------------------------------- confirmações

/// As confirmações em andamento. Vivem na thread da UI (o Slint é de uma thread só).
#[derive(Debug, Clone, Copy, Default)]
struct Flows {
    import: ImportFlow,
    wipe: WipeFlow,
}

thread_local! {
    static FLOWS: RefCell<Flows> = const {
        RefCell::new(Flows {
            import: ImportFlow::Idle,
            wipe: WipeFlow::Idle,
        })
    };
}

fn with_flows<R>(f: impl FnOnce(&mut Flows) -> R) -> R {
    FLOWS.with(|flows| f(&mut flows.borrow_mut()))
}

/// Qual diálogo as confirmações pedem.
fn dialog_of(flows: &Flows) -> ConfiguracoesDialog {
    if flows.import.is_asking() {
        ConfiguracoesDialog::ImportBackup
    } else {
        match flows.wipe {
            WipeFlow::FirstConfirm => ConfiguracoesDialog::WipeFirst,
            WipeFlow::SecondConfirm => ConfiguracoesDialog::WipeSecond,
            WipeFlow::Idle | WipeFlow::Confirmed => ConfiguracoesDialog::None,
        }
    }
}

// ---------------------------------------------------------------- o que a tela mostra

/// Tudo que `ConfiguracoesState` recebe do banco, em Rust puro (testável sem janela).
#[derive(Debug, Clone, PartialEq, Eq)]
struct ConfigView {
    theme_index: i32,
    notify_reminders: bool,
    notify_summary: bool,
    notify_streak_risk: bool,
    notify_dnd: bool,
    summary_subtitle: String,
    streak_risk_subtitle: String,
    dnd_subtitle: String,
    permission_notice: String,
    water_unit: i32,
    energy_unit: i32,
    weight_unit: i32,
    time_format: i32,
    week_first_day: i32,
    home_screen: i32,
    haptics: bool,
    sounds: bool,
    confirm_uncheck: bool,
    storage_title: String,
    storage_subtitle: String,
}

/// PROVISÓRIO: aviso curto quando o Android bloqueia as notificações (não desenhado).
const PERMISSION_NOTICE: &str = "Notificações bloqueadas nas configurações do Android";

fn hhmm(time: NaiveTime) -> String {
    time.format("%H:%M").to_string()
}

fn index_of<T: PartialEq>(all: &[T], value: T) -> i32 {
    all.iter()
        .position(|item| *item == value)
        .and_then(|index| i32::try_from(index).ok())
        .unwrap_or(0)
}

/// `4,2 MB`. PROVISÓRIO: MB decimal (1.000.000 bytes), uma casa; abaixo de 0,1 MB mostra
/// `< 0,1`, porque um banco quase vazio não deve parecer "0,0 MB".
fn megabytes(bytes: u64) -> String {
    const MB: f64 = 1_000_000.0;
    if bytes < 100_000 {
        return "< 0,1".to_string();
    }
    format::decimal(bytes as f64 / MB, 1)
}

/// `1.284 registros`, `1 registro`, `0 registros`.
fn records_text(count: u64) -> String {
    let count = i64::try_from(count).unwrap_or(i64::MAX);
    if count == 1 {
        "1 registro".to_string()
    } else {
        format!("{} registros", format::thousands(count))
    }
}

/// `último backup em 21 nov`; PROVISÓRIO: `nenhum backup ainda` quando nunca houve.
fn last_backup_text(last: Option<NaiveDateTime>) -> String {
    match last {
        Some(at) => format!("último backup em {}", format::short_date(at.date())),
        None => "nenhum backup ainda".to_string(),
    }
}

impl ConfigView {
    fn new(
        settings: &AppSettings,
        info: Option<&StorageInfo>,
        notifications_blocked: bool,
    ) -> Self {
        let notify = &settings.notifications;
        let (size_bytes, record_count, last_backup) = info.map_or((0, 0, None), |i| {
            (i.size_bytes, i.record_count, i.last_backup)
        });
        ConfigView {
            theme_index: ThemePreference::parse(settings.theme.as_str())
                .unwrap_or_default()
                .index(),
            notify_reminders: notify.reminders_enabled,
            notify_summary: notify.daily_summary.enabled,
            notify_streak_risk: notify.streak_risk.enabled,
            notify_dnd: notify.dnd.enabled,
            summary_subtitle: format!("Todos os dias às {}", hhmm(notify.daily_summary.time)),
            streak_risk_subtitle: format!(
                "Avisa às {} se houver pendências",
                hhmm(notify.streak_risk.time)
            ),
            dnd_subtitle: format!("{} – {}", hhmm(notify.dnd.start), hhmm(notify.dnd.end)),
            permission_notice: if notifications_blocked {
                PERMISSION_NOTICE.to_string()
            } else {
                String::new()
            },
            water_unit: index_of(&WaterUnit::ALL, settings.water_unit),
            energy_unit: index_of(&EnergyUnit::ALL, settings.energy_unit),
            weight_unit: index_of(&WeightUnit::ALL, settings.weight_unit),
            time_format: i32::from(settings.time_format == TIME_FORMAT_12H),
            // PROVISÓRIO: só Domingo (0) e Segunda (1); outro valor cai em Domingo.
            week_first_day: i32::from(settings.week_first_day == 1),
            home_screen: index_of(&HOME_SCREENS, settings.home_screen.as_str()),
            haptics: settings.haptics,
            sounds: settings.sounds,
            confirm_uncheck: settings.confirm_uncheck,
            storage_title: format!("{} MB neste dispositivo", megabytes(size_bytes)),
            storage_subtitle: format!(
                "{} · {}",
                records_text(record_count),
                last_backup_text(last_backup)
            ),
        }
    }

    fn apply(&self, state: &ConfiguracoesState<'_>) {
        state.set_theme_index(self.theme_index);
        state.set_notify_reminders(self.notify_reminders);
        state.set_notify_summary(self.notify_summary);
        state.set_notify_streak_risk(self.notify_streak_risk);
        state.set_notify_dnd(self.notify_dnd);
        state.set_summary_subtitle(self.summary_subtitle.as_str().into());
        state.set_streak_risk_subtitle(self.streak_risk_subtitle.as_str().into());
        state.set_dnd_subtitle(self.dnd_subtitle.as_str().into());
        state.set_permission_notice(self.permission_notice.as_str().into());
        state.set_water_unit(self.water_unit);
        state.set_energy_unit(self.energy_unit);
        state.set_weight_unit(self.weight_unit);
        state.set_time_format(self.time_format);
        state.set_week_first_day(self.week_first_day);
        state.set_home_screen(self.home_screen);
        state.set_haptics(self.haptics);
        state.set_sounds(self.sounds);
        state.set_confirm_uncheck(self.confirm_uncheck);
        state.set_storage_title(self.storage_title.as_str().into());
        state.set_storage_subtitle(self.storage_subtitle.as_str().into());
    }
}

/// Relê as configurações e os dados locais e preenche a tela. Falha de leitura mostra os
/// padrões (a tela não tem estado de erro: são dados locais).
fn fill(ctx: &UiCtx) {
    let settings = settings::load_settings(&ctx.app).unwrap_or_default();
    let info = backup::storage_info(&ctx.app).ok();
    let blocked = settings::notifications_blocked(&ctx.app).unwrap_or(false);
    let view = ConfigView::new(&settings, info.as_ref(), blocked);
    ctx.with_ui(|ui| view.apply(&ui.global::<ConfiguracoesState>()));
    sync_dialog(ctx);
}

fn sync_dialog(ctx: &UiCtx) {
    let dialog = with_flows(|flows| dialog_of(flows));
    ctx.with_ui(|ui| ui.global::<ConfiguracoesState>().set_dialog(dialog));
}

fn show(ctx: &UiCtx, kind: ConfiguracoesNoticeKind, text: &str) {
    ctx.with_ui(|ui| {
        let state = ui.global::<ConfiguracoesState>();
        state.set_result_text(text.into());
        state.set_result_kind(kind);
    });
}

fn clear_message(ctx: &UiCtx) {
    show(ctx, ConfiguracoesNoticeKind::None, "");
}

// ---------------------------------------------------------------- textos de resultado

// PROVISÓRIO: os textos de sucesso, erro e cancelado não estão desenhados nem escritos nos docs.
const EXPORT_SAVED: &str = "Backup exportado.";
const EXPORT_CANCELLED: &str = "Exportação cancelada.";
const EXPORT_FAILED: &str = "Não foi possível exportar o backup.";
const IMPORT_DONE: &str = "Backup importado.";
const IMPORT_CANCELLED: &str = "Importação cancelada.";
const IMPORT_FAILED: &str = "Não foi possível importar o backup. Seus dados não foram alterados.";
const WIPE_DONE: &str = "Todos os dados foram apagados.";
const WIPE_FAILED: &str = "Não foi possível apagar os dados.";
const SAVE_FAILED: &str = "Não foi possível salvar a configuração.";

/// Por que a importação foi recusada, em linguagem de tela. O banco atual nunca é alterado.
fn import_error_text(error: &AppError) -> String {
    match error {
        AppError::Validation(ValidationError::Backup(problem)) => match problem {
            BackupFileProblem::NotADatabase => {
                "O arquivo escolhido não é um banco de dados. Seus dados não foram alterados."
            }
            BackupFileProblem::Corrupt => {
                "O arquivo de backup está corrompido. Seus dados não foram alterados."
            }
            BackupFileProblem::NotRitmo => {
                "O arquivo escolhido não é um backup do Ritmo. Seus dados não foram alterados."
            }
            BackupFileProblem::NewerVersion { .. } => {
                "Este backup é de uma versão mais nova do Ritmo. Seus dados não foram alterados."
            }
        }
        .to_string(),
        _ => IMPORT_FAILED.to_string(),
    }
}

// ---------------------------------------------------------------- tema

/// Aplica no `Theme.dark` da janela o tema salvo (`setting.theme`). `System` segue o do sistema.
/// Chamado ao abrir o app e depois de importar um backup.
pub fn apply_saved_theme(ctx: &UiCtx) {
    let preference = settings::load_settings(&ctx.app)
        .ok()
        .and_then(|loaded| ThemePreference::parse(loaded.theme.as_str()))
        .unwrap_or_default();
    ctx.with_ui(|ui| theme::apply(ui, preference, ctx.system_theme_is_dark()));
}

// ---------------------------------------------------------------- ações

/// Lê, edita, grava e relê a tela. Falha ao gravar mostra uma mensagem e a tela volta ao que
/// está gravado.
fn mutate(ctx: &UiCtx, edit: impl FnOnce(&mut AppSettings)) {
    if settings::update_settings(&ctx.app, edit).is_err() {
        show(ctx, ConfiguracoesNoticeKind::Error, SAVE_FAILED);
    }
    fill(ctx);
}

fn select_theme(ctx: &UiCtx, index: i32) {
    let preference = ThemePreference::from_index(index);
    let theme_setting = ThemeSetting::parse(preference.as_str()).unwrap_or_default();
    mutate(ctx, |s| s.theme = theme_setting);
    apply_saved_theme(ctx);
}

fn set_flag(ctx: &UiCtx, key: &str, on: bool) {
    let notification = match key {
        "reminders" => Some(NotificationToggle::Reminders),
        "summary" => Some(NotificationToggle::DailySummary),
        "streak-risk" => Some(NotificationToggle::StreakRisk),
        "dnd" => Some(NotificationToggle::DoNotDisturb),
        _ => None,
    };
    if let Some(toggle) = notification {
        // Ligar um aviso pede a permissão ao Android; o aviso de bloqueio sai de `fill`.
        if settings::set_notification(&ctx.app, toggle, on).is_err() {
            show(ctx, ConfiguracoesNoticeKind::Error, SAVE_FAILED);
        }
        fill(ctx);
        return;
    }
    match key {
        "haptics" => mutate(ctx, |s| s.haptics = on),
        "sounds" => mutate(ctx, |s| s.sounds = on),
        "confirm-uncheck" => mutate(ctx, |s| s.confirm_uncheck = on),
        _ => {}
    }
}

fn select_unit(ctx: &UiCtx, key: &str, index: i32) {
    let index = usize::try_from(index).unwrap_or(0);
    match key {
        "water" => {
            if let Some(unit) = WaterUnit::ALL.get(index).copied() {
                mutate(ctx, |s| s.water_unit = unit);
            }
        }
        "energy" => {
            if let Some(unit) = EnergyUnit::ALL.get(index).copied() {
                mutate(ctx, |s| s.energy_unit = unit);
            }
        }
        "weight" => {
            if let Some(unit) = WeightUnit::ALL.get(index).copied() {
                mutate(ctx, |s| s.weight_unit = unit);
            }
        }
        "time" => {
            let format = if index == 1 {
                TIME_FORMAT_12H
            } else {
                TIME_FORMAT_24H
            };
            mutate(ctx, |s| s.time_format = format.to_string());
        }
        _ => {}
    }
}

fn set_picker(ctx: &UiCtx, picker: ConfiguracoesPicker) {
    ctx.with_ui(|ui| ui.global::<ConfiguracoesState>().set_picker(picker));
}

fn select_week_first_day(ctx: &UiCtx, index: i32) {
    set_picker(ctx, ConfiguracoesPicker::None);
    // PROVISÓRIO: só Domingo (0) e Segunda (1).
    let day = u8::from(index == 1);
    mutate(ctx, |s| s.week_first_day = day);
}

fn select_home_screen(ctx: &UiCtx, index: i32) {
    set_picker(ctx, ConfiguracoesPicker::None);
    let Some(screen) = usize::try_from(index)
        .ok()
        .and_then(|index| HOME_SCREENS.get(index))
    else {
        return;
    };
    mutate(ctx, |s| s.home_screen = (*screen).to_string());
}

// ---------------------------------------------------------------- seletor de arquivos

/// O que fazer com a resposta do seletor de arquivos, e o contexto da tela para isso. Fica na
/// thread da UI: nem o `UiCtx` nem os casos de uso são `Send`.
type PickerDone = Box<dyn FnOnce(&UiCtx, AppResult<bool>)>;

thread_local! {
    /// Seletor aberto em outra thread, esperando a resposta. Enquanto houver um, outro toque em
    /// Exportar ou Importar é ignorado.
    static PICKER_PENDING: RefCell<Option<(UiCtx, PickerDone)>> = const { RefCell::new(None) };
}

/// Roda `pick` com o seletor de arquivos e entrega a resposta a `done`, na thread da UI.
///
/// No Android o seletor bloqueia quem o chama até o usuário escolher, e na thread da UI isso
/// trava o app (docs/arquitetura/android.md): `pick` roda numa thread própria e `done` volta pela
/// fila de eventos do Slint. Sem `background_picker` (desktop, testes), roda tudo aqui mesmo.
fn with_picker(
    ctx: &UiCtx,
    pick: impl FnOnce(&dyn BackupPicker) -> AppResult<bool> + Send + 'static,
    done: impl FnOnce(&UiCtx, AppResult<bool>) + 'static,
) {
    let Some(picker) = ctx.app.platform().background_picker() else {
        done(ctx, pick(&PlatformPicker(ctx.app.platform())));
        return;
    };
    let busy = PICKER_PENDING.with_borrow_mut(|slot| {
        if slot.is_some() {
            return true;
        }
        *slot = Some((ctx.clone(), Box::new(done)));
        false
    });
    if busy {
        return;
    }
    let spawned = std::thread::Builder::new()
        .name("ritmo-seletor".to_string())
        .spawn(move || {
            let answer = run_picker(move || pick(picker.as_ref()));
            let delivered = slint::invoke_from_event_loop(move || deliver(answer));
            if let Err(error) = delivered {
                eprintln!("ritmo: seletor de arquivos: a resposta não voltou à UI: {error}");
            }
        });
    if let Err(error) = spawned {
        deliver(Err(AppError::Platform(format!(
            "não abriu o seletor de arquivos: {error}"
        ))));
    }
}

/// Já há um seletor aberto em outra thread? Exportar e Importar voltam antes de preparar o
/// temporário, senão ele ficaria órfão no cache.
fn picker_busy() -> bool {
    PICKER_PENDING.with_borrow(Option::is_some)
}

/// Roda o seletor; pânico vira erro, para a resposta sempre voltar à UI e `PICKER_PENDING` nunca
/// ficar preso.
fn run_picker(pick: impl FnOnce() -> AppResult<bool>) -> AppResult<bool> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(pick)).unwrap_or_else(|_| {
        Err(AppError::Platform(
            "o seletor de arquivos falhou".to_string(),
        ))
    })
}

/// A resposta do seletor, já na thread da UI.
fn deliver(answer: AppResult<bool>) {
    if let Some((ctx, done)) = PICKER_PENDING.with_borrow_mut(Option::take) {
        done(&ctx, answer);
    }
}

/// A própria plataforma como seletor, para rodar na thread atual.
struct PlatformPicker<'a>(&'a dyn Platform);

impl BackupPicker for PlatformPicker<'_> {
    fn save_backup_file(&self, temp: &Path, suggested_name: &str) -> AppResult<bool> {
        self.0.save_backup_file(temp, suggested_name)
    }

    fn open_backup_file(&self, dest: &Path) -> AppResult<bool> {
        self.0.open_backup_file(dest)
    }
}

fn export_backup(ctx: &UiCtx) {
    if picker_busy() {
        return;
    }
    clear_message(ctx);
    let pending = match backup::start_export(&ctx.app) {
        Ok(pending) => pending,
        Err(_) => {
            show(ctx, ConfiguracoesNoticeKind::Error, EXPORT_FAILED);
            fill(ctx);
            return;
        }
    };
    let temp = pending.temp().to_path_buf();
    let name = pending.suggested_name().to_string();
    with_picker(
        ctx,
        move |picker| picker.save_backup_file(&temp, &name),
        move |ctx, delivered| {
            match backup::finish_export(&ctx.app, pending, delivered) {
                Ok(ExportResult::Saved) => {
                    show(ctx, ConfiguracoesNoticeKind::Success, EXPORT_SAVED);
                }
                Ok(ExportResult::Cancelled) => {
                    show(ctx, ConfiguracoesNoticeKind::Info, EXPORT_CANCELLED);
                }
                Err(_) => show(ctx, ConfiguracoesNoticeKind::Error, EXPORT_FAILED),
            }
            fill(ctx);
        },
    );
}

fn ask_import(ctx: &UiCtx) {
    clear_message(ctx);
    with_flows(|flows| {
        flows.wipe = flows.wipe.reset();
        flows.import = flows.import.start();
    });
    sync_dialog(ctx);
}

fn cancel_import(ctx: &UiCtx) {
    with_flows(|flows| flows.import = flows.import.cancel());
    sync_dialog(ctx);
}

fn confirm_import(ctx: &UiCtx) {
    if picker_busy() {
        with_flows(|flows| flows.import = flows.import.reset());
        sync_dialog(ctx);
        return;
    }
    let confirmed = with_flows(|flows| {
        flows.import = flows.import.confirm();
        flows.import.is_confirmed()
    });
    sync_dialog(ctx);
    if !confirmed {
        return;
    }
    let pending = backup::start_import(&ctx.app);
    let dest = pending.temp().to_path_buf();
    with_picker(
        ctx,
        move |picker| picker.open_backup_file(&dest),
        move |ctx, picked| {
            let result = backup::finish_import(&ctx.app, pending, picked);
            import_finished(ctx, result);
        },
    );
}

fn import_finished(ctx: &UiCtx, result: AppResult<ImportResult>) {
    with_flows(|flows| flows.import = flows.import.reset());
    match result {
        Ok(ImportResult::Imported) => {
            // O backup pode ter outro tema.
            apply_saved_theme(ctx);
            fill(ctx);
            show(ctx, ConfiguracoesNoticeKind::Success, IMPORT_DONE);
        }
        Ok(ImportResult::Cancelled) => {
            fill(ctx);
            show(ctx, ConfiguracoesNoticeKind::Info, IMPORT_CANCELLED);
        }
        Err(error) => {
            fill(ctx);
            show(
                ctx,
                ConfiguracoesNoticeKind::Error,
                &import_error_text(&error),
            );
        }
    }
}

fn ask_wipe(ctx: &UiCtx) {
    clear_message(ctx);
    with_flows(|flows| {
        flows.import = flows.import.reset();
        flows.wipe = flows.wipe.start();
    });
    sync_dialog(ctx);
}

fn cancel_wipe(ctx: &UiCtx) {
    with_flows(|flows| flows.wipe = flows.wipe.cancel());
    sync_dialog(ctx);
}

fn confirm_wipe(ctx: &UiCtx) {
    let confirmed = with_flows(|flows| {
        flows.wipe = flows.wipe.confirm();
        flows.wipe.is_confirmed()
    });
    sync_dialog(ctx);
    if !confirmed {
        return;
    }
    let result = backup::wipe_all_data(&ctx.app);
    with_flows(|flows| flows.wipe = flows.wipe.reset());
    fill(ctx);
    match result {
        Ok(()) => show(ctx, ConfiguracoesNoticeKind::Success, WIPE_DONE),
        Err(_) => show(ctx, ConfiguracoesNoticeKind::Error, WIPE_FAILED),
    }
}

// ---------------------------------------------------------------- ligação

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<ConfiguracoesState>();

    let c = ctx.clone();
    state.on_select_theme(move |index| select_theme(&c, index));
    let c = ctx.clone();
    state.on_set_flag(move |key, on| set_flag(&c, &key, on));
    let c = ctx.clone();
    state.on_select_unit(move |key, index| select_unit(&c, &key, index));
    let c = ctx.clone();
    state.on_open_picker(move |picker| {
        clear_message(&c);
        set_picker(&c, picker);
    });
    let c = ctx.clone();
    state.on_close_picker(move || set_picker(&c, ConfiguracoesPicker::None));
    let c = ctx.clone();
    state.on_select_week_first_day(move |index| select_week_first_day(&c, index));
    let c = ctx.clone();
    state.on_select_home_screen(move |index| select_home_screen(&c, index));
    let c = ctx.clone();
    state.on_export_backup(move || export_backup(&c));
    let c = ctx.clone();
    state.on_ask_import(move || ask_import(&c));
    let c = ctx.clone();
    state.on_confirm_import(move || confirm_import(&c));
    let c = ctx.clone();
    state.on_cancel_import(move || cancel_import(&c));
    let c = ctx.clone();
    state.on_ask_wipe(move || ask_wipe(&c));
    let c = ctx.clone();
    state.on_confirm_wipe(move || confirm_wipe(&c));
    let c = ctx.clone();
    state.on_cancel_wipe(move || cancel_wipe(&c));
}

/// A tela ficou visível: zera confirmações, seletor e mensagem e relê tudo do banco.
pub fn refresh(ctx: &UiCtx) {
    with_flows(|flows| *flows = Flows::default());
    set_picker(ctx, ConfiguracoesPicker::None);
    clear_message(ctx);
    fill(ctx);
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;
    use ritmo_domain::reminders::NotificationSettings;

    use super::*;

    #[test]
    fn a_panicking_picker_becomes_an_error() {
        assert_eq!(run_picker(|| Ok(true)), Ok(true));
        assert_eq!(
            run_picker(|| panic!("seletor de teste quebrou")),
            Err(AppError::Platform(
                "o seletor de arquivos falhou".to_string()
            ))
        );
        assert!(!picker_busy(), "sem seletor aberto nesta thread");
    }

    fn defaults() -> ConfigView {
        ConfigView::new(&AppSettings::default(), None, false)
    }

    fn nov(day: u32, hour: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(2026, 11, day)
            .and_then(|date| date.and_hms_opt(hour, 0, 0))
            .expect("data válida")
    }

    // O que cada controle mostra com os padrões do banco.

    #[test]
    fn defaults_match_the_design_texts() {
        let view = defaults();
        assert_eq!(view.theme_index, 2, "Sistema");
        assert!(view.notify_reminders && view.notify_summary);
        assert!(view.notify_streak_risk && view.notify_dnd);
        assert_eq!(view.summary_subtitle, "Todos os dias às 21:00");
        assert_eq!(
            view.streak_risk_subtitle,
            "Avisa às 20:00 se houver pendências"
        );
        assert_eq!(view.dnd_subtitle, "22:00 – 07:00");
        assert_eq!(
            [
                view.water_unit,
                view.energy_unit,
                view.weight_unit,
                view.time_format
            ],
            [0, 0, 0, 0],
            "ml, kcal, kg, 24h"
        );
        assert_eq!((view.week_first_day, view.home_screen), (0, 0));
        assert!(view.haptics && !view.sounds && !view.confirm_uncheck);
        assert_eq!(view.permission_notice, "");
    }

    #[test]
    fn saved_choices_select_the_matching_segments() {
        let settings = AppSettings {
            theme: ThemeSetting::Dark,
            water_unit: WaterUnit::Oz,
            energy_unit: EnergyUnit::Kj,
            weight_unit: WeightUnit::Lb,
            time_format: TIME_FORMAT_12H.to_string(),
            week_first_day: 1,
            home_screen: "analytics".to_string(),
            ..AppSettings::default()
        };
        let view = ConfigView::new(&settings, None, false);
        assert_eq!(view.theme_index, 1);
        assert_eq!(
            [
                view.water_unit,
                view.energy_unit,
                view.weight_unit,
                view.time_format
            ],
            [1, 1, 1, 1]
        );
        assert_eq!((view.week_first_day, view.home_screen), (1, 3));
    }

    #[test]
    fn unknown_stored_values_fall_back_to_the_first_option() {
        let settings = AppSettings {
            week_first_day: 4,
            home_screen: "outra".to_string(),
            time_format: "banana".to_string(),
            ..AppSettings::default()
        };
        let view = ConfigView::new(&settings, None, false);
        assert_eq!(
            (view.week_first_day, view.home_screen, view.time_format),
            (0, 0, 0)
        );
    }

    #[test]
    fn notification_subtitles_follow_the_saved_times() {
        let mut notify = NotificationSettings::default();
        notify.daily_summary.time = NaiveTime::from_hms_opt(20, 30, 0).expect("hora");
        notify.streak_risk.time = NaiveTime::from_hms_opt(19, 5, 0).expect("hora");
        notify.dnd.start = NaiveTime::from_hms_opt(23, 0, 0).expect("hora");
        notify.dnd.end = NaiveTime::from_hms_opt(6, 30, 0).expect("hora");
        notify.reminders_enabled = false;
        let settings = AppSettings {
            notifications: notify,
            ..AppSettings::default()
        };
        let view = ConfigView::new(&settings, None, false);
        assert_eq!(view.summary_subtitle, "Todos os dias às 20:30");
        assert_eq!(
            view.streak_risk_subtitle,
            "Avisa às 19:05 se houver pendências"
        );
        assert_eq!(view.dnd_subtitle, "23:00 – 06:30");
        assert!(!view.notify_reminders);
    }

    #[test]
    fn blocked_notifications_show_the_short_notice() {
        let view = ConfigView::new(&AppSettings::default(), None, true);
        assert_eq!(
            view.permission_notice,
            "Notificações bloqueadas nas configurações do Android"
        );
    }

    // Dados locais.

    fn info(size_bytes: u64, record_count: u64, last: Option<NaiveDateTime>) -> StorageInfo {
        StorageInfo {
            size_bytes,
            record_count,
            last_backup: last,
        }
    }

    #[test]
    fn local_data_reads_like_the_design() {
        let stats = info(4_200_000, 1_284, Some(nov(21, 9)));
        let view = ConfigView::new(&AppSettings::default(), Some(&stats), false);
        assert_eq!(view.storage_title, "4,2 MB neste dispositivo");
        assert_eq!(
            view.storage_subtitle,
            "1.284 registros · último backup em 21 nov"
        );
    }

    #[test]
    fn local_data_without_a_backup_says_so() {
        let stats = info(2_000_000, 0, None);
        let view = ConfigView::new(&AppSettings::default(), Some(&stats), false);
        assert_eq!(view.storage_subtitle, "0 registros · nenhum backup ainda");
        let one = info(2_000_000, 1, None);
        let view = ConfigView::new(&AppSettings::default(), Some(&one), false);
        assert_eq!(view.storage_subtitle, "1 registro · nenhum backup ainda");
    }

    #[test]
    fn a_tiny_database_is_not_shown_as_zero_megabytes() {
        assert_eq!(megabytes(90_000), "< 0,1");
        assert_eq!(megabytes(100_000), "0,1");
        assert_eq!(megabytes(4_249_999), "4,2");
        assert_eq!(megabytes(12_340_000), "12,3");
    }

    #[test]
    fn unreadable_local_data_shows_an_empty_database() {
        let view = ConfigView::new(&AppSettings::default(), None, false);
        assert_eq!(view.storage_title, "< 0,1 MB neste dispositivo");
        assert_eq!(view.storage_subtitle, "0 registros · nenhum backup ainda");
    }

    // Diálogos e textos de resultado.

    #[test]
    fn dialog_follows_the_confirmation_flows() {
        let idle = Flows::default();
        assert_eq!(dialog_of(&idle), ConfiguracoesDialog::None);
        let import = Flows {
            import: ImportFlow::Idle.start(),
            wipe: WipeFlow::Idle,
        };
        assert_eq!(dialog_of(&import), ConfiguracoesDialog::ImportBackup);
        let first = Flows {
            import: ImportFlow::Idle,
            wipe: WipeFlow::Idle.start(),
        };
        assert_eq!(dialog_of(&first), ConfiguracoesDialog::WipeFirst);
        let second = Flows {
            import: ImportFlow::Idle,
            wipe: first.wipe.confirm(),
        };
        assert_eq!(dialog_of(&second), ConfiguracoesDialog::WipeSecond);
        let done = Flows {
            import: ImportFlow::Idle,
            wipe: second.wipe.confirm(),
        };
        assert_eq!(
            dialog_of(&done),
            ConfiguracoesDialog::None,
            "confirmado: fecha"
        );
    }

    #[test]
    fn each_import_problem_has_its_own_message_and_keeps_the_data_promise() {
        let texts: Vec<String> = [
            BackupFileProblem::NotADatabase,
            BackupFileProblem::Corrupt,
            BackupFileProblem::NotRitmo,
            BackupFileProblem::NewerVersion {
                found: 3,
                supported: 1,
            },
        ]
        .into_iter()
        .map(|problem| import_error_text(&AppError::Validation(ValidationError::Backup(problem))))
        .collect();
        for (index, text) in texts.iter().enumerate() {
            assert!(text.ends_with("Seus dados não foram alterados."), "{text}");
            assert!(!texts[..index].contains(text), "mensagem repetida: {text}");
        }
        assert_eq!(
            import_error_text(&AppError::Platform("falhou".to_string())),
            IMPORT_FAILED
        );
    }

    #[test]
    fn the_theme_index_round_trips_through_the_setting() {
        for index in 0..3 {
            let preference = ThemePreference::from_index(index);
            let stored = ThemeSetting::parse(preference.as_str()).expect("valor gravado");
            let settings = AppSettings {
                theme: stored,
                ..AppSettings::default()
            };
            assert_eq!(ConfigView::new(&settings, None, false).theme_index, index);
        }
    }
}
