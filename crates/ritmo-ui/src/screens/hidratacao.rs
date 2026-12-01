//! Hidratação. Spec: docs/telas/hidratacao.md. Sessão S3.
//!
//! A tela só existe para hoje (data do relógio do app). Cada toque grava uma linha em
//! `water_entry` pelo caso de uso e recarrega o `HidratacaoState`; o Dashboard e a
//! sequência atualizam quando o usuário volta, pelo `refresh` que a navegação já faz.
//!
//! PROVISÓRIO (decisões sem doc; ver "Divergências / Em aberto" de docs/telas/hidratacao.md):
//! - H1: o snackbar só aparece depois de uma adição, fica no fluxo da tela, não tem timer e
//!   some ao desfazer, ao apagar um item da lista e ao sair da tela (`refresh`). "Desfazer"
//!   apaga exatamente a linha criada (`entry_id`).
//! - H2: o botão de desfazer por item tem área tocável de 44×44 (no `.slint`).
//! - H3: `Meta N L` abre o Formulário de edição do hábito (`Nav.open-form-edit`, no `.slint`).
//! - H4: `Próximo lembrete` é o próximo horário de hoje depois de agora; sem ele, a caixa some.
//! - H5: oz só muda a exibição dos totais e da meta; botões, campo, registros e snackbar
//!   continuam em ml.
//! - H6: meta superada mostra o percentual real (`117%`); o copo para em 100%.
//! - H7: evolução. Semana = 7 dias e Mês = 30 dias terminando hoje; dia sem registro é lacuna
//!   e fica fora da média; `Meta cumprida` = `X de 7 dias` / `X de 30 dias`.

use chrono::{Datelike, NaiveDate, NaiveTime, Timelike};
use ritmo_app::usecases::settings::load_settings;
use ritmo_app::usecases::water::{self, WaterDay};
use ritmo_app::{App, AppError, AppResult};
use ritmo_domain::habit::HabitKind;
use ritmo_domain::ids::{HabitId, WaterEntryId};
use ritmo_domain::units::{WaterUnit, ml_to_oz};
use ritmo_domain::water::{
    DEFAULT_IDEAL_ML, Evolution, EvolutionRange, QUICK_ADD_ML, WaterGoals, digits_only, evolution,
    parse_ml_input,
};
use slint::{ComponentHandle, ModelRc, VecModel};

use crate::ctx::UiCtx;
use crate::format;
use crate::nav::FormMode;
use crate::{HidratacaoBar, HidratacaoEntry, HidratacaoState, QuickAmount};

/// Posição do dia no eixo do mês onde aparece o rótulo (1º, 15º e 30º dia da janela).
const MONTH_AXIS_MARKS: [usize; 3] = [0, 14, 29];

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<HidratacaoState>();

    let c = ctx.clone();
    state.on_add_water(move |ml| {
        add(&c, i64::from(ml));
    });

    let c = ctx.clone();
    state.on_add_custom(move |text| {
        add_custom(&c, text.as_str());
    });

    // O campo só aceita dígitos: o que não for dígito é descartado na hora.
    let c = ctx.clone();
    state.on_custom_edited(move |text| {
        c.with_ui(|ui| {
            ui.global::<HidratacaoState>()
                .set_custom_text(digits_only(text.as_str()).into());
        });
    });

    let c = ctx.clone();
    state.on_undo_last(move || {
        let id = c.with_ui(|ui| ui.global::<HidratacaoState>().get_last_entry_id());
        if let Some(id) = id.filter(|id| *id > 0) {
            undo(&c, id);
        }
    });

    let c = ctx.clone();
    state.on_undo_entry(move |id| {
        undo(&c, id);
    });

    let c = ctx.clone();
    state.on_set_range(move |index| {
        c.with_ui(|ui| {
            ui.global::<HidratacaoState>().set_range(clamp_range(index));
        });
        load(&c);
    });
}

/// A tela ficou visível (entrou ou voltou a ela): o snackbar some (H1) e tudo é relido.
pub fn refresh(ctx: &UiCtx) {
    ctx.with_ui(|ui| hide_snackbar(&ui.global::<HidratacaoState>()));
    load(ctx);
}

/// Relê o dia, o lembrete e a evolução e preenche o estado. Não mexe no snackbar.
fn load(ctx: &UiCtx) {
    ctx.with_ui(|ui| {
        let state = ui.global::<HidratacaoState>();
        let unit = load_settings(&ctx.app)
            .map(|settings| settings.water_unit)
            .unwrap_or_default();
        let range = range_of(state.get_range());
        match build_view(&ctx.app, unit, range) {
            Ok(view) => apply(&state, view),
            // Sem o hábito (decisão D4) a tela mostra o dia zerado; quem abre a criação
            // dele é o primeiro toque de adição.
            Err(AppError::MissingHabit(_)) => apply(&state, empty_view(&ctx.app, unit, range)),
            Err(error) => {
                apply(&state, empty_view(&ctx.app, unit, range));
                show_message(&state, &error.to_string());
            }
        }
    });
}

/// Grava `ml` em hoje. `true` se gravou.
fn add(ctx: &UiCtx, ml: i64) -> bool {
    match water::add_water(&ctx.app, ml) {
        Ok(added) => {
            ctx.with_ui(|ui| {
                show_added(&ui.global::<HidratacaoState>(), ml, added.entry_id);
            });
            load(ctx);
            true
        }
        Err(error) => {
            fail(ctx, &error);
            false
        }
    }
}

/// "Adicionar" do campo (ou Enter). Vazio, zero ou número que não cabe não grava e não
/// mostra mensagem (a spec não desenha erro de validação). Gravou: limpa o campo.
fn add_custom(ctx: &UiCtx, text: &str) {
    let Ok(ml) = parse_ml_input(text) else {
        return;
    };
    if add(ctx, ml) {
        ctx.with_ui(|ui| ui.global::<HidratacaoState>().set_custom_text("".into()));
    }
}

/// Apaga exatamente a linha `id` (do snackbar ou da lista) e esconde o snackbar.
fn undo(ctx: &UiCtx, id: i32) {
    let result = water::undo_water(&ctx.app, WaterEntryId(i64::from(id)));
    ctx.with_ui(|ui| hide_snackbar(&ui.global::<HidratacaoState>()));
    match result {
        // Linha que já não existe: a lista relida abaixo reflete o que sobrou.
        Ok(_) | Err(AppError::Validation(_)) => load(ctx),
        Err(error) => fail(ctx, &error),
    }
}

/// Sem o hábito de água, abre a criação dele (D4); qualquer outro erro vira mensagem.
fn fail(ctx: &UiCtx, error: &AppError) {
    if matches!(error, AppError::MissingHabit(HabitKind::Water)) {
        ctx.navigate(|n| n.open_form(FormMode::Create("water".to_owned())));
        return;
    }
    ctx.with_ui(|ui| show_message(&ui.global::<HidratacaoState>(), &error.to_string()));
}

fn show_added(state: &HidratacaoState<'_>, ml: i64, entry_id: WaterEntryId) {
    state.set_last_entry_id(i32::try_from(entry_id.0).unwrap_or(0));
    state.set_snackbar_message(added_message(ml).into());
    state.set_snackbar_action("Desfazer".into());
    state.set_snackbar_visible(true);
}

/// Mensagem sem ação (erro de armazenamento, por exemplo).
fn show_message(state: &HidratacaoState<'_>, message: &str) {
    state.set_last_entry_id(0);
    state.set_snackbar_message(message.into());
    state.set_snackbar_action("".into());
    state.set_snackbar_visible(true);
}

fn hide_snackbar(state: &HidratacaoState<'_>) {
    state.set_snackbar_visible(false);
    state.set_last_entry_id(0);
}

fn clamp_range(index: i32) -> i32 {
    index.clamp(0, 1)
}

fn range_of(index: i32) -> EvolutionRange {
    if index == 1 {
        EvolutionRange::Month
    } else {
        EvolutionRange::Week
    }
}

/// Tudo que a tela mostra, já formatado.
#[derive(Debug, Clone, PartialEq)]
struct View {
    habit_id: i32,
    goal_label: String,
    fill: f32,
    vessel_label: String,
    total_label: String,
    goal_text: String,
    percent_label: String,
    remaining_label: String,
    reminder_time: Option<String>,
    entries_count_label: String,
    entries: Vec<HidratacaoEntry>,
    average_label: String,
    goal_days_label: String,
    bars: Vec<HidratacaoBar>,
    goal_fraction: f32,
    chart_label: String,
}

fn build_view(app: &App, unit: WaterUnit, range: EvolutionRange) -> AppResult<View> {
    let day = water::water_day(app, app.today())?;
    let reminder = water::next_water_reminder(app)?;
    let evolution = water::water_evolution(app, range)?;
    Ok(view_of(&day, reminder, &evolution, unit))
}

/// Dia zerado, com a meta padrão: o que a tela mostra sem o hábito de água.
fn empty_view(app: &App, unit: WaterUnit, range: EvolutionRange) -> View {
    let today = app.today();
    let ideal_ml = DEFAULT_IDEAL_ML;
    let goals = WaterGoals::SEED;
    let day = WaterDay {
        date: today,
        habit_id: HabitId(0),
        total_ml: 0,
        ideal_ml,
        min_ml: goals.min_ml(),
        remaining_ml: ideal_ml,
        ideal_reached: false,
        min_reached: false,
        percent: 0,
        fill: 0.0,
        entries: Vec::new(),
    };
    view_of(&day, None, &evolution(range, today, &[], ideal_ml), unit)
}

fn view_of(
    day: &WaterDay,
    reminder: Option<NaiveTime>,
    evolution: &Evolution,
    unit: WaterUnit,
) -> View {
    let goal = total_label(day.ideal_ml, unit);
    View {
        habit_id: i32::try_from(day.habit_id.0).unwrap_or(0),
        goal_label: format!("Meta {}", goal_label(day.ideal_ml, unit)),
        fill: day.fill as f32,
        vessel_label: format!("Copo com {}% da meta diária de água", day.percent),
        total_label: total_label(day.total_ml, unit),
        goal_text: format!("de {goal} ·"),
        percent_label: format!("{}%", day.percent),
        remaining_label: if day.ideal_reached {
            "Meta atingida".to_owned()
        } else {
            total_label(day.remaining_ml, unit)
        },
        reminder_time: reminder.map(clock_label),
        entries_count_label: entries_count_label(day.entries.len()),
        entries: day
            .entries
            .iter()
            .map(|entry| HidratacaoEntry {
                id: i32::try_from(entry.id.0).unwrap_or(0),
                value: volume_label(entry.ml).into(),
                time: clock_label(entry.time).into(),
            })
            .collect(),
        average_label: average_label(evolution.average_ml, unit),
        goal_days_label: goal_days_label(evolution),
        bars: bars(evolution, day.ideal_ml),
        goal_fraction: share(day.ideal_ml, evolution.chart_max_ml),
        chart_label: format!("Barras de consumo diário de água com linha de meta em {goal}"),
    }
}

fn apply(state: &HidratacaoState<'_>, view: View) {
    state.set_habit_id(view.habit_id);
    state.set_goal_label(view.goal_label.into());
    state.set_fill(view.fill);
    state.set_vessel_label(view.vessel_label.into());
    state.set_total_label(view.total_label.into());
    state.set_goal_text(view.goal_text.into());
    state.set_percent_label(view.percent_label.into());
    state.set_remaining_label(view.remaining_label.into());
    state.set_reminder_visible(view.reminder_time.is_some());
    state.set_reminder_time(view.reminder_time.unwrap_or_default().into());
    state.set_amounts(ModelRc::new(VecModel::from(quick_amounts())));
    state.set_entries_count_label(view.entries_count_label.into());
    state.set_entries(ModelRc::new(VecModel::from(view.entries)));
    state.set_average_label(view.average_label.into());
    state.set_goal_days_label(view.goal_days_label.into());
    state.set_bars(ModelRc::new(VecModel::from(view.bars)));
    state.set_goal_fraction(view.goal_fraction);
    state.set_chart_label(view.chart_label.into());
}

/// Blocos de adição rápida: sempre em ml, mesmo com a unidade em oz (H5).
fn quick_amounts() -> Vec<QuickAmount> {
    QUICK_ADD_ML
        .iter()
        .map(|&ml| QuickAmount {
            label: format!("+{}", volume_label(ml)).into(),
            ml: i32::try_from(ml).unwrap_or(0),
        })
        .collect()
}

/// Barras da evolução: altura relativa à escala, lacuna para dia sem registro, e o último
/// dia (hoje) marcado.
fn bars(evolution: &Evolution, ideal_ml: i64) -> Vec<HidratacaoBar> {
    let last = evolution.days.len().saturating_sub(1);
    evolution
        .days
        .iter()
        .enumerate()
        .map(|(index, day)| HidratacaoBar {
            fraction: day
                .total_ml
                .map_or(0.0, |ml| share(ml, evolution.chart_max_ml)),
            has_data: day.total_ml.is_some(),
            met: day.total_ml.is_some_and(|ml| ml >= ideal_ml),
            today: index == last,
            label: axis_label(evolution.range, index, day.date).into(),
        })
        .collect()
}

/// Rótulo do eixo: a inicial do dia da semana (Semana) ou o dia do mês no 1º, 15º e 30º
/// ponto da janela (Mês).
fn axis_label(range: EvolutionRange, index: usize, date: NaiveDate) -> String {
    match range {
        EvolutionRange::Week => format::weekday_initial(date.weekday()).to_string(),
        EvolutionRange::Month if MONTH_AXIS_MARKS.contains(&index) => date.day().to_string(),
        EvolutionRange::Month => String::new(),
    }
}

/// `part / whole` limitado a 0..=1.
fn share(part: i64, whole: i64) -> f32 {
    if whole <= 0 {
        return 0.0;
    }
    (part.max(0) as f64 / whole as f64).clamp(0.0, 1.0) as f32
}

/// Volume como no design: abaixo de 1 L em ml (`250 ml`), de 1 L para cima em litros
/// (`1 L`, `1,25 L`). É o formato dos botões, dos registros e do snackbar.
fn volume_label(ml: i64) -> String {
    if ml >= 1000 {
        format!("{} L", liters(ml))
    } else {
        format!("{ml} ml")
    }
}

/// Litros com até 3 casas, sem zeros à direita: `3`, `2,4`, `1,25`.
fn liters(ml: i64) -> String {
    let text = format::decimal(ml as f64 / 1000.0, 3);
    text.trim_end_matches('0').trim_end_matches(',').to_owned()
}

/// Litros com uma casa, arredondados ao mais próximo (350 ml = `0,4`). Em inteiros, para o
/// meio sempre subir (um `f64` dá `0,3` para 0,35).
fn liters_one_decimal(ml: i64) -> String {
    let tenths = (ml.max(0) + 50) / 100;
    format!("{},{}", format::thousands(tenths / 10), tenths % 10)
}

/// Total ou meta na unidade escolhida: `1.750 ml` ou `59,2 oz` (H5).
fn total_label(ml: i64, unit: WaterUnit) -> String {
    match unit {
        WaterUnit::Ml => format!("{} ml", format::thousands(ml)),
        WaterUnit::Oz => format!("{} oz", format::decimal(ml_to_oz(ml as f64), 1)),
    }
}

/// Meta do botão do cabeçalho: `3 L`, `2,4 L`, `500 ml` ou `101,4 oz`.
fn goal_label(ml: i64, unit: WaterUnit) -> String {
    match unit {
        WaterUnit::Ml => volume_label(ml),
        WaterUnit::Oz => total_label(ml, unit),
    }
}

/// Média diária: `2,6 L` (uma casa) ou `87,9 oz`; `—` sem nenhum dia com registro (H7).
fn average_label(average_ml: Option<i64>, unit: WaterUnit) -> String {
    match (average_ml, unit) {
        (None, _) => "—".to_owned(),
        (Some(ml), WaterUnit::Ml) => format!("{} L", liters_one_decimal(ml)),
        (Some(ml), WaterUnit::Oz) => total_label(ml, unit),
    }
}

/// `3 de 7 dias` / `19 de 30 dias`.
fn goal_days_label(evolution: &Evolution) -> String {
    format!("{} de {} dias", evolution.goal_days, evolution.range.days())
}

fn entries_count_label(count: usize) -> String {
    if count == 1 {
        "1 registro".to_owned()
    } else {
        format!("{count} registros")
    }
}

fn added_message(ml: i64) -> String {
    format!("+{} adicionado", volume_label(ml))
}

fn clock_label(time: NaiveTime) -> String {
    format!("{:02}:{:02}", time.hour(), time.minute())
}

#[cfg(test)]
mod tests {
    use chrono::TimeDelta;
    use ritmo_app::ports::habits::ReminderDraft;
    use ritmo_app::testing::{TestEnv, test_env, time, water_habit};
    use ritmo_app::usecases::habits::create_habit;
    use ritmo_domain::reminders::ReminderSchedule;
    use ritmo_domain::units::WaterUnit::{Ml, Oz};

    use super::*;

    fn env_with_water() -> TestEnv {
        let env = test_env();
        let mut write = water_habit();
        write.reminders.push(ReminderDraft {
            schedule: ReminderSchedule::Interval {
                minutes: 120,
                window_start: time(9, 0),
                window_end: time(21, 0),
            },
            only_if_pending: true,
            enabled: true,
        });
        create_habit(&env.app, write).expect("cria o hábito de água");
        env
    }

    /// 500, 250, 500, 250, 250 de hoje (o dado do §7) = 1.750 ml.
    fn add_seed_entries(env: &TestEnv) {
        for ml in [500, 250, 500, 250, 250] {
            water::add_water(&env.app, ml).expect("toque");
            env.clock.advance(TimeDelta::minutes(5));
        }
    }

    #[test]
    fn volumes_read_like_the_design() {
        assert_eq!(volume_label(100), "100 ml");
        assert_eq!(volume_label(250), "250 ml");
        assert_eq!(volume_label(999), "999 ml");
        assert_eq!(volume_label(1000), "1 L");
        assert_eq!(volume_label(1250), "1,25 L");
        assert_eq!(volume_label(2400), "2,4 L");
        assert_eq!(volume_label(3000), "3 L");
    }

    #[test]
    fn totals_use_the_chosen_unit() {
        assert_eq!(total_label(1750, Ml), "1.750 ml");
        assert_eq!(total_label(3000, Ml), "3.000 ml");
        assert_eq!(total_label(250, Oz), "8,5 oz");
        assert_eq!(total_label(3000, Oz), "101,4 oz");
    }

    #[test]
    fn goal_button_shows_liters_or_oz() {
        assert_eq!(goal_label(3000, Ml), "3 L");
        assert_eq!(goal_label(2400, Ml), "2,4 L");
        assert_eq!(goal_label(500, Ml), "500 ml");
        assert_eq!(goal_label(3000, Oz), "101,4 oz");
    }

    #[test]
    fn average_is_a_dash_without_any_recorded_day() {
        assert_eq!(average_label(None, Ml), "—");
        assert_eq!(average_label(None, Oz), "—");
        assert_eq!(average_label(Some(2600), Ml), "2,6 L");
        assert_eq!(average_label(Some(3000), Ml), "3,0 L");
        assert_eq!(average_label(Some(350), Ml), "0,4 L", "o meio sobe");
        assert_eq!(average_label(Some(2483), Ml), "2,5 L");
        assert_eq!(average_label(Some(12_345), Ml), "12,3 L");
        assert_eq!(average_label(Some(2600), Oz), "87,9 oz");
    }

    #[test]
    fn entry_count_is_singular_for_one() {
        assert_eq!(entries_count_label(0), "0 registros");
        assert_eq!(entries_count_label(1), "1 registro");
        assert_eq!(entries_count_label(5), "5 registros");
    }

    #[test]
    fn quick_blocks_are_ml_even_when_the_unit_is_oz() {
        let labels: Vec<String> = quick_amounts()
            .iter()
            .map(|amount| amount.label.to_string())
            .collect();
        assert_eq!(labels, ["+100 ml", "+250 ml", "+500 ml", "+1 L"]);
        let sent: Vec<i32> = quick_amounts().iter().map(|amount| amount.ml).collect();
        assert_eq!(sent, [100, 250, 500, 1000]);
    }

    #[test]
    fn snackbar_message_reads_like_the_design() {
        assert_eq!(added_message(250), "+250 ml adicionado");
        assert_eq!(added_message(1000), "+1 L adicionado");
    }

    #[test]
    fn the_seed_day_shows_progress_remaining_and_the_next_reminder() {
        let env = env_with_water();
        add_seed_entries(&env); // 10:00 a 10:25, total 1.750 ml
        let view = build_view(&env.app, Ml, EvolutionRange::Week).expect("monta");
        assert_eq!(view.goal_label, "Meta 3 L");
        assert_eq!(view.total_label, "1.750 ml");
        assert_eq!(view.goal_text, "de 3.000 ml ·");
        assert_eq!(view.percent_label, "58%");
        assert_eq!(view.vessel_label, "Copo com 58% da meta diária de água");
        assert_eq!(view.remaining_label, "1.250 ml");
        assert!((view.fill - 0.583).abs() < 0.001);
        assert_eq!(view.reminder_time.as_deref(), Some("11:00"));
        assert_eq!(view.entries_count_label, "5 registros");
        let values: Vec<&str> = view.entries.iter().map(|e| e.value.as_str()).collect();
        assert_eq!(values, ["250 ml", "250 ml", "500 ml", "250 ml", "500 ml"]);
        let times: Vec<&str> = view.entries.iter().map(|e| e.time.as_str()).collect();
        assert_eq!(times, ["10:20", "10:15", "10:10", "10:05", "10:00"]);
    }

    #[test]
    fn reaching_the_goal_says_so_and_a_surplus_shows_the_real_percent() {
        let env = env_with_water();
        water::add_water(&env.app, 3500).expect("toque");
        let view = build_view(&env.app, Ml, EvolutionRange::Week).expect("monta");
        assert_eq!(view.remaining_label, "Meta atingida");
        assert_eq!(view.percent_label, "117%");
        assert_eq!(view.vessel_label, "Copo com 117% da meta diária de água");
        assert_eq!(view.fill, 1.0, "o copo para em 100%");
        assert_eq!(
            view.reminder_time, None,
            "concluído: o lembrete não dispara"
        );
    }

    #[test]
    fn oz_changes_the_totals_and_the_goal_only() {
        let env = env_with_water();
        water::add_water(&env.app, 250).expect("toque");
        let view = build_view(&env.app, Oz, EvolutionRange::Week).expect("monta");
        assert_eq!(view.goal_label, "Meta 101,4 oz");
        assert_eq!(view.total_label, "8,5 oz");
        assert_eq!(view.goal_text, "de 101,4 oz ·");
        assert_eq!(view.remaining_label, "93,0 oz");
        assert_eq!(view.entries[0].value, "250 ml", "o registro continua em ml");
    }

    #[test]
    fn a_day_without_records_has_no_reminder_gap_and_a_dash_for_the_average() {
        let env = test_env();
        create_habit(&env.app, water_habit()).expect("cria");
        let view = build_view(&env.app, Ml, EvolutionRange::Week).expect("monta");
        assert_eq!(view.total_label, "0 ml");
        assert_eq!(view.reminder_time, None, "sem lembrete, a caixa some");
        assert_eq!(view.average_label, "—");
        assert_eq!(view.goal_days_label, "0 de 7 dias");
        assert!(view.bars.iter().all(|bar| !bar.has_data), "só lacunas");
    }

    #[test]
    fn week_bars_have_a_gap_per_empty_day_and_mark_today_last() {
        let env = env_with_water();
        water::add_water(&env.app, 3000).expect("toque");
        let view = build_view(&env.app, Ml, EvolutionRange::Week).expect("monta");
        assert_eq!(view.bars.len(), 7);
        let labels: String = view.bars.iter().map(|bar| bar.label.to_string()).collect();
        assert_eq!(labels, "TQQSSDS", "a semana termina na segunda de hoje");
        assert!(view.bars[..6].iter().all(|bar| !bar.has_data));
        let today = &view.bars[6];
        assert!(today.has_data && today.today && today.met);
        assert!((today.fraction - 3000.0 / 3600.0).abs() < 1e-6);
        assert!((view.goal_fraction - 3000.0 / 3600.0).abs() < 1e-6);
        assert_eq!(view.average_label, "3,0 L");
        assert_eq!(view.goal_days_label, "1 de 7 dias");
    }

    #[test]
    fn month_axis_marks_the_first_middle_and_last_day_of_the_window() {
        let env = env_with_water();
        water::add_water(&env.app, 1000).expect("toque");
        let view = build_view(&env.app, Ml, EvolutionRange::Month).expect("monta");
        assert_eq!(view.bars.len(), 30);
        let marks: Vec<(usize, String)> = view
            .bars
            .iter()
            .enumerate()
            .filter(|(_, bar)| !bar.label.is_empty())
            .map(|(index, bar)| (index, bar.label.to_string()))
            .collect();
        assert_eq!(
            marks,
            [
                (0, "1".to_owned()),
                (14, "15".to_owned()),
                (29, "30".to_owned())
            ]
        );
        assert_eq!(view.goal_days_label, "0 de 30 dias");
    }

    #[test]
    fn below_the_goal_a_bar_is_not_marked_as_met() {
        let env = env_with_water();
        water::add_water(&env.app, 2999).expect("toque");
        let view = build_view(&env.app, Ml, EvolutionRange::Week).expect("monta");
        assert!(!view.bars[6].met);
    }

    #[test]
    fn without_the_water_habit_the_view_is_a_zeroed_day_with_the_default_goal() {
        let env = test_env();
        assert!(matches!(
            build_view(&env.app, Ml, EvolutionRange::Week),
            Err(AppError::MissingHabit(HabitKind::Water))
        ));
        let view = empty_view(&env.app, Ml, EvolutionRange::Week);
        assert_eq!(view.habit_id, 0);
        assert_eq!(view.goal_label, "Meta 3 L");
        assert_eq!(view.total_label, "0 ml");
        assert_eq!(view.remaining_label, "3.000 ml");
        assert!(view.entries.is_empty());
    }

    #[test]
    fn bar_scale_follows_the_tallest_day_above_120_percent_of_the_goal() {
        let env = env_with_water();
        water::add_water(&env.app, 4500).expect("toque");
        let view = build_view(&env.app, Ml, EvolutionRange::Week).expect("monta");
        assert_eq!(view.bars[6].fraction, 1.0);
        assert!((view.goal_fraction - 3000.0 / 4500.0).abs() < 1e-6);
    }
}
