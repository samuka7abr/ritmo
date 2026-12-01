//! Backup: exportar, importar, apagar todos os dados e os números de "Dados locais"
//! (docs/dominio/backup.md, docs/telas/configuracoes.md).
//!
//! O seletor de arquivos do Android é assíncrono e passa por content URI, então o app nunca grava
//! nem lê o destino direto: exporta para um arquivo temporário em `Platform::scratch_dir` e o
//! entrega a `save_backup_file`; para importar, pede `open_backup_file` para um temporário e
//! importa dele. O temporário é apagado em todos os caminhos.
//!
//! As confirmações (importar, apagar) são do domínio (`ritmo_domain::backup`) e da tela: estes
//! casos de uso só executam depois da confirmação.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use chrono::{NaiveDate, NaiveDateTime};
use ritmo_domain::backup::{ExportOutcome, last_backup_after};

use super::{analytics, reminders, settings};
use crate::app::App;
use crate::error::AppResult;

/// "Exportar backup" que não deu erro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportResult {
    /// O arquivo foi salvo no destino que o usuário escolheu e `backup.last_at` foi atualizado.
    Saved,
    /// O usuário cancelou o seletor de arquivos: nada mudou.
    Cancelled,
}

/// "Importar backup" que não deu erro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportResult {
    /// O banco foi substituído pelo do arquivo.
    Imported,
    /// O usuário cancelou o seletor de arquivos: o banco atual não foi tocado.
    Cancelled,
}

/// Tamanho, registros e último backup de "Dados locais".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StorageInfo {
    pub size_bytes: u64,
    pub record_count: u64,
    /// `None` = nunca houve backup.
    pub last_backup: Option<NaiveDateTime>,
}

/// Nome sugerido ao seletor de arquivos: `ritmo-backup-2026-11-30.sqlite`. PROVISÓRIO.
pub fn suggested_backup_name(date: NaiveDate) -> String {
    format!("ritmo-backup-{date}.sqlite")
}

/// Um nome novo na pasta de temporários da plataforma.
fn scratch_file(app: &App, purpose: &str) -> PathBuf {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let number = COUNTER.fetch_add(1, Ordering::Relaxed);
    app.platform().scratch_dir().join(format!(
        "ritmo-{purpose}-{}-{number}.sqlite",
        std::process::id()
    ))
}

/// Apaga o temporário e os arquivos auxiliares que o SQLite pode ter deixado ao lado dele.
/// Falha ao apagar é ignorada de propósito: é só lixo em pasta temporária e não muda o resultado.
fn remove_scratch(path: &Path) {
    let _ = fs::remove_file(path);
    for suffix in ["-wal", "-shm", "-journal"] {
        let mut auxiliary = path.as_os_str().to_owned();
        auxiliary.push(suffix);
        let _ = fs::remove_file(PathBuf::from(auxiliary));
    }
}

/// Exportação no meio do caminho: o temporário já tem a cópia do banco e espera o seletor de
/// arquivos. Feita em duas etapas para o seletor poder rodar fora da thread da UI
/// (`Platform::background_picker`); `export_backup` faz tudo de uma vez.
#[derive(Debug)]
pub struct PendingExport {
    temp: PathBuf,
    name: String,
    now: NaiveDateTime,
}

impl PendingExport {
    /// O arquivo a entregar ao seletor.
    pub fn temp(&self) -> &Path {
        &self.temp
    }

    /// O nome sugerido ao seletor.
    pub fn suggested_name(&self) -> &str {
        &self.name
    }
}

/// Etapa 1 da exportação: cópia consistente do banco para um temporário. Falhou: o temporário
/// é apagado e nada mais muda.
pub fn start_export(app: &App) -> AppResult<PendingExport> {
    let now = app.clock().now();
    let temp = scratch_file(app, "export");
    remove_scratch(&temp);
    if let Err(error) = app.store().export_to(&temp) {
        remove_scratch(&temp);
        return Err(error);
    }
    Ok(PendingExport {
        temp,
        name: suggested_backup_name(now.date()),
        now,
    })
}

/// Exporta o banco: cópia consistente para um temporário, entregue ao seletor de arquivos.
/// `backup.last_at` só é gravado depois de salvar com sucesso (casos 3, 9 e 10 de backup.md).
/// Cancelar o seletor devolve `Cancelled`; falha ao copiar ou gravar devolve o erro. Em ambos o
/// banco e `backup.last_at` ficam como estavam.
pub fn export_backup(app: &App) -> AppResult<ExportResult> {
    let pending = start_export(app)?;
    let delivered = app
        .platform()
        .save_backup_file(pending.temp(), pending.suggested_name());
    finish_export(app, pending, delivered)
}

/// Etapa 2 da exportação, com a resposta do seletor (`Ok(true)` salvo, `Ok(false)` cancelado):
/// apaga o temporário e grava `backup.last_at` só se salvou.
pub fn finish_export(
    app: &App,
    pending: PendingExport,
    delivered: AppResult<bool>,
) -> AppResult<ExportResult> {
    let PendingExport { temp, now, .. } = pending;
    remove_scratch(&temp);

    let outcome = match &delivered {
        Ok(true) => ExportOutcome::Saved,
        Ok(false) => ExportOutcome::Cancelled,
        Err(_) => ExportOutcome::Failed,
    };
    let previous = settings::last_backup_at(app)?;
    if let Some(at) = last_backup_after(previous, outcome, now)
        && Some(at) != previous
    {
        settings::record_last_backup(app, at)?;
    }
    delivered.map(|saved| {
        if saved {
            ExportResult::Saved
        } else {
            ExportResult::Cancelled
        }
    })
}

/// Importa um backup: o seletor de arquivos entrega a cópia a um temporário, o armazenamento a
/// valida e substitui o banco (se algo falhar, o banco atual fica intacto) e os alarmes de
/// lembrete são reconstruídos do banco novo. Chame só depois da confirmação do usuário
/// (`ImportFlow`). Arquivo inválido: `AppError::Validation(Backup(..))`.
pub fn import_backup(app: &App) -> AppResult<ImportResult> {
    let pending = start_import(app);
    let picked = app.platform().open_backup_file(pending.temp());
    finish_import(app, pending, picked)
}

/// Importação no meio do caminho: o temporário onde o seletor de arquivos deve copiar o arquivo
/// escolhido. Como `PendingExport`, para o seletor poder rodar fora da thread da UI.
#[derive(Debug)]
pub struct PendingImport {
    temp: PathBuf,
}

impl PendingImport {
    /// Onde o seletor copia o arquivo escolhido.
    pub fn temp(&self) -> &Path {
        &self.temp
    }
}

/// Etapa 1 da importação: reserva o temporário. Chame só depois da confirmação do usuário.
pub fn start_import(app: &App) -> PendingImport {
    let temp = scratch_file(app, "import");
    remove_scratch(&temp);
    PendingImport { temp }
}

/// Etapa 2 da importação, com a resposta do seletor (`Ok(true)` copiado, `Ok(false)` cancelado):
/// valida e importa o arquivo, apaga o temporário e reconstrói os alarmes.
pub fn finish_import(
    app: &App,
    pending: PendingImport,
    picked: AppResult<bool>,
) -> AppResult<ImportResult> {
    let PendingImport { temp } = pending;
    let imported = match picked {
        Ok(true) => app
            .store()
            .import_from(&temp)
            .map(|()| ImportResult::Imported),
        Ok(false) => Ok(ImportResult::Cancelled),
        Err(error) => Err(error),
    };
    remove_scratch(&temp);

    let result = imported?;
    if result == ImportResult::Imported {
        // O banco já foi trocado: daqui em diante nada pode virar erro, senão a tela diria
        // "falhou" com os dados novos já no lugar. O armazenamento já descarta o cache de
        // agregados do arquivo antes de trocar o banco; esta limpeza é só reforço.
        if let Err(error) = analytics::clear_aggregates(app) {
            eprintln!("importar backup: não limpou o cache de agregados: {error}");
        }
        reminders::refresh(app);
    }
    Ok(result)
}

/// Apaga todos os dados do usuário e cancela os alarmes. Chame só depois da confirmação dupla
/// (`WipeFlow`). Mantém o esquema, o catálogo de nutrientes, os templates embutidos e as demais
/// configurações (PROVISÓRIO, backup.md Em aberto 3).
pub fn wipe_all_data(app: &App) -> AppResult<()> {
    app.store().wipe_user_data()?;
    analytics::clear_aggregates(app)?;
    reminders::cancel_all(app)
}

/// Números de "Dados locais".
pub fn storage_info(app: &App) -> AppResult<StorageInfo> {
    let stats = app.store().stats()?;
    Ok(StorageInfo {
        size_bytes: stats.size_bytes,
        record_count: stats.record_count,
        last_backup: settings::last_backup_at(app)?,
    })
}

#[cfg(test)]
mod tests {
    use ritmo_domain::backup::BackupFileProblem;

    use super::*;
    use crate::error::{AppError, ValidationError};
    use crate::ports::{OpenResponse, SaveResponse};
    use crate::testing::{TestEnv, at, checkbox, date, test_env, water_habit};
    use crate::usecases::checkin::toggle_checkbox;
    use crate::usecases::habits::create_habit;
    use crate::usecases::settings::{last_backup_at, mark_day_complete_shown};

    /// Pasta de temporários própria do teste, apagada no fim.
    struct Scratch(PathBuf);

    impl Scratch {
        fn new(env: &TestEnv) -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let dir = std::env::temp_dir().join(format!(
                "ritmo-test-backup-{}-{}",
                std::process::id(),
                COUNTER.fetch_add(1, Ordering::Relaxed)
            ));
            fs::create_dir_all(&dir).expect("cria a pasta de teste");
            env.platform.set_scratch_dir(dir.clone());
            Scratch(dir)
        }

        fn files(&self) -> usize {
            fs::read_dir(&self.0).map_or(0, Iterator::count)
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    // Exportar (casos 3, 9 e 10).

    #[test]
    fn export_saves_the_file_and_records_the_last_backup() {
        let env = test_env();
        let scratch = Scratch::new(&env);
        env.platform.set_save_response(SaveResponse::Save);
        assert_eq!(last_backup_at(&env.app).expect("lê"), None);

        assert_eq!(export_backup(&env.app), Ok(ExportResult::Saved));

        let saved = env.platform.saved_backups();
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].name, "ritmo-backup-2026-11-30.sqlite");
        assert!(!saved[0].bytes.is_empty(), "o arquivo tinha conteúdo");
        assert_eq!(
            last_backup_at(&env.app).expect("lê"),
            Some(at(date(2026, 11, 30), 10, 0))
        );
        assert_eq!(scratch.files(), 0, "o temporário foi apagado");
    }

    #[test]
    fn export_cancelled_in_the_picker_keeps_the_last_backup() {
        let env = test_env();
        let scratch = Scratch::new(&env);
        let earlier = at(date(2026, 11, 21), 9, 0);
        settings::record_last_backup(&env.app, earlier).expect("grava");
        // O padrão do seletor é cancelar.

        assert_eq!(export_backup(&env.app), Ok(ExportResult::Cancelled));

        assert!(env.platform.saved_backups().is_empty());
        assert_eq!(last_backup_at(&env.app).expect("lê"), Some(earlier));
        assert_eq!(scratch.files(), 0);
    }

    #[test]
    fn export_cancelled_without_a_previous_backup_stays_at_never() {
        let env = test_env();
        let _scratch = Scratch::new(&env);
        assert_eq!(export_backup(&env.app), Ok(ExportResult::Cancelled));
        assert_eq!(last_backup_at(&env.app).expect("lê"), None);
    }

    #[test]
    fn export_that_fails_to_write_keeps_the_last_backup_and_reports_the_error() {
        let env = test_env();
        let scratch = Scratch::new(&env);
        let earlier = at(date(2026, 11, 21), 9, 0);
        settings::record_last_backup(&env.app, earlier).expect("grava");
        env.platform
            .set_save_response(SaveResponse::Fail("sem espaço".to_string()));

        let error = export_backup(&env.app).expect_err("falha ao gravar");
        assert_eq!(error, AppError::Platform("sem espaço".to_string()));
        assert_eq!(last_backup_at(&env.app).expect("lê"), Some(earlier));
        assert_eq!(scratch.files(), 0);
    }

    #[test]
    fn a_second_export_moves_the_last_backup_forward() {
        let env = test_env();
        let _scratch = Scratch::new(&env);
        env.platform.set_save_response(SaveResponse::Save);
        export_backup(&env.app).expect("primeiro");
        env.clock.advance(chrono::TimeDelta::hours(5));
        export_backup(&env.app).expect("segundo");
        assert_eq!(
            last_backup_at(&env.app).expect("lê"),
            Some(at(date(2026, 11, 30), 15, 0))
        );
    }

    // Em duas etapas, com o seletor em outra thread (Android: Platform::background_picker).

    #[test]
    fn export_in_two_steps_lets_the_picker_run_on_another_thread() {
        let env = test_env();
        let scratch = Scratch::new(&env);
        let pending = start_export(&env.app).expect("prepara");
        assert_eq!(pending.suggested_name(), "ritmo-backup-2026-11-30.sqlite");
        assert_eq!(scratch.files(), 1, "a cópia espera o seletor");

        let temp = pending.temp().to_path_buf();
        let delivered = std::thread::spawn(move || Ok::<bool, AppError>(temp.exists()))
            .join()
            .expect("a thread do seletor termina");

        assert_eq!(
            finish_export(&env.app, pending, delivered),
            Ok(ExportResult::Saved)
        );
        assert_eq!(scratch.files(), 0, "o temporário foi apagado");
        assert_eq!(
            last_backup_at(&env.app).expect("lê"),
            Some(at(date(2026, 11, 30), 10, 0))
        );
    }

    #[test]
    fn export_in_two_steps_keeps_the_last_backup_when_the_picker_fails() {
        let env = test_env();
        let scratch = Scratch::new(&env);
        let pending = start_export(&env.app).expect("prepara");
        let result = finish_export(
            &env.app,
            pending,
            Err(AppError::Platform("sem espaço".to_string())),
        );
        assert_eq!(result, Err(AppError::Platform("sem espaço".to_string())));
        assert_eq!(last_backup_at(&env.app).expect("lê"), None);
        assert_eq!(scratch.files(), 0);
    }

    #[test]
    fn import_in_two_steps_imports_what_the_picker_copied_on_another_thread() {
        let env = test_env();
        let scratch = Scratch::new(&env);
        env.platform.set_save_response(SaveResponse::Save);
        export_backup(&env.app).expect("exporta");
        let bytes = env.platform.saved_backups()[0].bytes.clone();
        let before = env.platform.schedule_calls();

        let pending = start_import(&env.app);
        let dest = pending.temp().to_path_buf();
        let picked = std::thread::spawn(move || {
            fs::write(&dest, bytes)
                .map(|()| true)
                .map_err(|error| AppError::Platform(error.to_string()))
        })
        .join()
        .expect("a thread do seletor termina");

        assert_eq!(
            finish_import(&env.app, pending, picked),
            Ok(ImportResult::Imported)
        );
        assert!(
            env.platform.schedule_calls() > before,
            "alarmes reconstruídos"
        );
        assert_eq!(scratch.files(), 0, "o temporário foi apagado");
    }

    #[test]
    fn import_in_two_steps_cancelled_changes_nothing() {
        let env = test_env();
        let scratch = Scratch::new(&env);
        let before = env.platform.schedule_calls();
        let pending = start_import(&env.app);
        assert_eq!(
            finish_import(&env.app, pending, Ok(false)),
            Ok(ImportResult::Cancelled)
        );
        assert_eq!(env.platform.schedule_calls(), before);
        assert_eq!(scratch.files(), 0);
    }

    // Importar (casos 4 e 5: a confirmação é da tela; aqui, o que acontece depois dela).

    #[test]
    fn import_rebuilds_the_alarms_after_replacing_the_data() {
        let env = test_env();
        let scratch = Scratch::new(&env);
        env.platform.set_save_response(SaveResponse::Save);
        export_backup(&env.app).expect("exporta");
        let backup = scratch.0.join("escolhido.sqlite");
        fs::write(&backup, &env.platform.saved_backups()[0].bytes).expect("grava o escolhido");
        env.platform.set_open_response(OpenResponse::Pick(backup));
        let before = env.platform.schedule_calls();

        assert_eq!(import_backup(&env.app), Ok(ImportResult::Imported));

        assert!(
            env.platform.schedule_calls() > before,
            "alarmes reconstruídos"
        );
        assert_eq!(
            scratch.files(),
            1,
            "só o arquivo escolhido pelo teste sobrou"
        );
    }

    #[test]
    fn import_succeeds_even_if_clearing_the_cache_fails_afterwards() {
        let store = crate::memory::MemoryStore::new();
        let failure = store.clear_aggregates_failure();
        let env = test_env();
        let app = App::new(
            Box::new(store),
            Box::new(env.clock.clone()),
            Box::new(env.platform.clone()),
        );
        let scratch = Scratch::new(&env);
        env.platform.set_save_response(SaveResponse::Save);
        export_backup(&app).expect("exporta");
        let backup = scratch.0.join("escolhido.sqlite");
        fs::write(&backup, &env.platform.saved_backups()[0].bytes).expect("grava o escolhido");
        env.platform.set_open_response(OpenResponse::Pick(backup));
        failure.store(true, Ordering::Relaxed);
        let before = env.platform.schedule_calls();

        assert_eq!(import_backup(&app), Ok(ImportResult::Imported));
        assert!(
            env.platform.schedule_calls() > before,
            "os alarmes são reconstruídos mesmo assim"
        );
    }

    #[test]
    fn import_cancelled_in_the_picker_changes_nothing() {
        let env = test_env();
        let scratch = Scratch::new(&env);
        let before = env.platform.schedule_calls();

        assert_eq!(import_backup(&env.app), Ok(ImportResult::Cancelled));

        assert_eq!(env.platform.open_calls(), 1);
        assert_eq!(env.platform.schedule_calls(), before, "nada reagendado");
        assert_eq!(scratch.files(), 0);
    }

    #[test]
    fn import_of_an_invalid_file_is_refused_and_leaves_no_temporary() {
        let env = test_env();
        let scratch = Scratch::new(&env);
        let junk = scratch.0.join("lixo.txt");
        fs::write(&junk, "isto não é um banco").expect("grava");
        env.platform.set_open_response(OpenResponse::Pick(junk));
        let before = env.platform.schedule_calls();

        let error = import_backup(&env.app).expect_err("arquivo inválido");

        assert_eq!(
            error,
            AppError::Validation(ValidationError::Backup(BackupFileProblem::NotADatabase))
        );
        assert_eq!(env.platform.schedule_calls(), before);
        assert_eq!(scratch.files(), 1, "só o arquivo do teste");
    }

    #[test]
    fn import_reports_a_picker_failure() {
        let env = test_env();
        let _scratch = Scratch::new(&env);
        env.platform
            .set_open_response(OpenResponse::Fail("sem permissão".to_string()));
        assert_eq!(
            import_backup(&env.app),
            Err(AppError::Platform("sem permissão".to_string()))
        );
    }

    // Apagar tudo (caso 7: a confirmação dupla é do domínio e da tela).

    #[test]
    fn wipe_removes_the_user_data_and_cancels_the_alarms() {
        let env = test_env();
        let habit = create_habit(&env.app, checkbox("Ler")).expect("cria");
        create_habit(&env.app, water_habit()).expect("cria a água");
        toggle_checkbox(&env.app, habit, env.app.today()).expect("marca");
        crate::usecases::water::add_water(&env.app, 250).expect("água");
        mark_day_complete_shown(&env.app).expect("grava");
        settings::record_last_backup(&env.app, at(date(2026, 11, 21), 9, 0)).expect("grava");
        assert_eq!(storage_info(&env.app).expect("lê").record_count, 2);

        wipe_all_data(&env.app).expect("apaga");

        assert!(env.app.store().habits().expect("lê").is_empty());
        assert_eq!(storage_info(&env.app).expect("lê").record_count, 0);
        assert_eq!(last_backup_at(&env.app).expect("lê"), None);
        assert_eq!(settings::day_complete_shown_on(&env.app).expect("lê"), None);
        assert!(env.platform.alarms().is_empty());
        assert_eq!(env.platform.cancel_calls(), 1);
    }

    #[test]
    fn wipe_keeps_the_other_settings_and_the_nutrient_catalog() {
        let env = test_env();
        settings::update_settings(&env.app, |s| {
            s.theme = settings::Theme::Dark;
            s.haptics = false;
        })
        .expect("grava");
        wipe_all_data(&env.app).expect("apaga");
        let kept = settings::load_settings(&env.app).expect("lê");
        assert_eq!(kept.theme, settings::Theme::Dark);
        assert!(!kept.haptics);
        assert!(!env.app.store().nutrient_defs().expect("lê").is_empty());
    }

    #[test]
    fn wipe_removes_user_templates_goals_and_saved_meals() {
        use ritmo_domain::nutrition::{Nutrient, NutrientAmounts};

        let env = test_env();
        let habit = create_habit(&env.app, checkbox("Ler")).expect("cria");
        crate::usecases::habits::save_as_template(&env.app, habit, "Meu modelo", None)
            .expect("template");
        crate::usecases::nutrition::set_nutrition_goal(&env.app, Nutrient::Kcal, Some(2400.0))
            .expect("meta");
        let amounts = NutrientAmounts::from_pairs(&[(Nutrient::Kcal, 300.0)]).expect("valores");
        crate::usecases::nutrition::save_reusable_meal(&env.app, "Lanche", &amounts)
            .expect("refeição salva");

        wipe_all_data(&env.app).expect("apaga");

        assert!(env.app.store().templates().expect("lê").is_empty());
        assert!(env.app.store().saved_meals().expect("lê").is_empty());
        assert_eq!(
            env.app
                .store()
                .nutrition_goals()
                .expect("lê")
                .target(Nutrient::Kcal),
            None
        );
    }

    // Dados locais.

    #[test]
    fn storage_info_counts_records_and_reads_the_last_backup() {
        let env = test_env();
        let habit = create_habit(&env.app, checkbox("Ler")).expect("cria");
        toggle_checkbox(&env.app, habit, env.app.today()).expect("marca");
        let moment = at(date(2026, 11, 21), 9, 0);
        settings::record_last_backup(&env.app, moment).expect("grava");

        let info = storage_info(&env.app).expect("lê");
        assert_eq!(info.record_count, 1);
        assert_eq!(info.last_backup, Some(moment));
    }

    #[test]
    fn suggested_name_carries_the_date() {
        assert_eq!(
            suggested_backup_name(date(2026, 3, 5)),
            "ritmo-backup-2026-03-05.sqlite"
        );
    }
}
