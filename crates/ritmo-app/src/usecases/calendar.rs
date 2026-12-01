//! Calendário: grade do mês, matriz da semana e card do dia selecionado
//! (docs/telas/calendario.md).
//!
//! Estado de hábito, estado agregado do dia e programação vêm do motor do dia
//! (`engine::RangeData`) e do domínio (`ritmo_domain::{state, day, calendar}`):
//! nada de §6 é reimplementado aqui. A UI só recebe dados prontos e formata.
//!
//! PROVISÓRIO (sessão C): P21 a P31 de docs/telas/calendario.md (Em aberto).

use std::array;

use chrono::{Datelike, NaiveDate, NaiveTime, Weekday};
use ritmo_domain::calendar::{
    self as dates, GoalsMetCount, goals_met_count, month_grid, week_days,
};
use ritmo_domain::day::{DayState, DaySummary};
use ritmo_domain::habit::{Category, Habit};
use ritmo_domain::ids::HabitId;
use ritmo_domain::state::{DayTiming, HabitDayOutcome, HabitDayState};

use super::engine::RangeData;
use super::settings;
use super::today::{TodayHabit, today_habits};
use crate::app::App;
use crate::error::AppResult;

/// Visão do calendário. A seleção do dia é uma só, mantida entre as visões (P30).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CalendarView {
    Day,
    Week,
    Month,
}

impl CalendarView {
    /// O dia selecionado depois de `steps` períodos (‹ e ›): um dia, uma
    /// semana ou um mês, sem limite (P25). No mês o dia é limitado ao último
    /// do mês de destino.
    pub fn shift(self, date: NaiveDate, steps: i32) -> NaiveDate {
        match self {
            CalendarView::Day => dates::shift_days(date, i64::from(steps)),
            CalendarView::Week => dates::shift_days(date, 7 * i64::from(steps)),
            CalendarView::Month => dates::shift_months(date, steps),
        }
    }
}

/// Primeiro dia da semana da configuração "Primeiro dia da semana" (só
/// leitura). Ausente ou inválida: domingo (P29).
pub fn first_weekday(app: &App) -> AppResult<Weekday> {
    Ok(weekday_of_index(
        settings::load_settings(app)?.week_first_day,
    ))
}

/// `week.first_day`: 0 = domingo, 1 = segunda... 6 = sábado.
fn weekday_of_index(index: u8) -> Weekday {
    match index {
        1 => Weekday::Mon,
        2 => Weekday::Tue,
        3 => Weekday::Wed,
        4 => Weekday::Thu,
        5 => Weekday::Fri,
        6 => Weekday::Sat,
        _ => Weekday::Sun,
    }
}

/// Uma célula da grade do mês.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonthCell {
    pub date: NaiveDate,
    /// Estado agregado do dia (§3 com D8): neutro aparece tracejado.
    pub state: DayState,
    /// `false` nos dias dos meses vizinhos (esmaecidos e não selecionáveis, P24).
    pub in_month: bool,
    pub is_today: bool,
}

/// Grade do mês e a contagem "N de M dias com metas cumpridas" (P22).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonthView {
    /// Dia 1 do mês exibido.
    pub month: NaiveDate,
    /// Semanas inteiras, na ordem, começando no primeiro dia da semana.
    pub cells: Vec<MonthCell>,
    pub goals: GoalsMetCount,
}

/// Grade do mês que contém `day`. Os dias dos meses vizinhos vêm com o estado
/// real, para a UI esmaecê-los.
pub fn month_view(app: &App, day: NaiveDate) -> AppResult<MonthView> {
    let today = app.today();
    let month = day.with_day(1).unwrap_or(day);
    let grid = month_grid(day, first_weekday(app)?);
    let (Some(&from), Some(&to)) = (grid.first(), grid.last()) else {
        return Ok(MonthView {
            month,
            cells: Vec::new(),
            goals: GoalsMetCount { met: 0, total: 0 },
        });
    };

    let data = RangeData::load(app, from, to)?;
    let summaries = data.summaries(from, to, today);
    let in_month = |date: NaiveDate| date.year() == month.year() && date.month() == month.month();

    let of_month: Vec<DaySummary> = summaries
        .iter()
        .filter(|summary| in_month(summary.date))
        .copied()
        .collect();
    let cells = summaries
        .iter()
        .map(|summary| MonthCell {
            date: summary.date,
            state: summary.state(),
            in_month: in_month(summary.date),
            is_today: summary.date == today,
        })
        .collect();
    Ok(MonthView {
        month,
        cells,
        goals: goals_met_count(&of_month, today),
    })
}

/// Uma linha da matriz da semana: um hábito e o estado dele em cada dia.
#[derive(Debug, Clone, PartialEq)]
pub struct WeekRow {
    pub habit_id: HabitId,
    pub name: String,
    pub category: Category,
    pub time_of_day: Option<NaiveTime>,
    /// Um estado por dia da semana. `Unscheduled` e `Skipped` desenham o
    /// visual de não programado (P27).
    pub states: [HabitDayState; 7],
}

/// Matriz hábito × dia da semana que contém um dia.
#[derive(Debug, Clone, PartialEq)]
pub struct WeekView {
    /// Os sete dias, do primeiro dia da semana ao último.
    pub days: [NaiveDate; 7],
    /// Um hábito por linha (sem agrupar treinos, P23), por horário e depois
    /// pela ordem manual; sem horário no fim. Só hábitos programados em algum
    /// dia da semana.
    pub rows: Vec<WeekRow>,
}

/// Matriz da semana que contém `day`.
pub fn week_view(app: &App, day: NaiveDate) -> AppResult<WeekView> {
    let today = app.today();
    let days = week_days(day, first_weekday(app)?);
    let data = RangeData::load(app, days[0], days[6])?;

    let mut habits: Vec<&Habit> = data.habits().iter().collect();
    habits.sort_by_key(|habit| {
        (
            habit.time_of_day.is_none(),
            habit.time_of_day,
            habit.sort_order,
            habit.id,
        )
    });

    let rows = habits
        .into_iter()
        .filter_map(|habit| {
            let states: [HabitDayState; 7] =
                array::from_fn(|i| data.evaluate(habit, days[i], today).outcome.state);
            states
                .iter()
                .any(|state| *state != HabitDayState::Unscheduled)
                .then(|| WeekRow {
                    habit_id: habit.id,
                    name: habit.name.clone(),
                    category: habit.category,
                    time_of_day: habit.time_of_day,
                    states,
                })
        })
        .collect();
    Ok(WeekView { days, rows })
}

/// Card do dia selecionado: resumo, tiles e lista por horário.
#[derive(Debug, Clone, PartialEq)]
pub struct DayCard {
    pub date: NaiveDate,
    pub timing: DayTiming,
    /// Contagens do dia (pulados fora). `done`/`scheduled` é o `X/Y` do tile.
    pub summary: DaySummary,
    /// Estado agregado: define o selo.
    pub state: DayState,
    /// Hábitos programados no dia (inclui os pulados, com estado `Skipped`),
    /// por horário e sem horário no fim.
    pub habits: Vec<TodayHabit>,
    /// Soma de kcal das refeições. `None` = nenhuma refeição informou kcal
    /// (ausência, nunca 0, P31).
    pub kcal: Option<f64>,
    /// Água do dia em ml. Sem registro: `None` em dia futuro e `Some(0)` em
    /// hoje e no passado (P31).
    pub water_ml: Option<i64>,
}

/// Card de `date`: qualquer dia, passado, hoje ou futuro. Dia futuro nunca
/// aparece como não cumprido (domínio).
pub fn day_card(app: &App, date: NaiveDate) -> AppResult<DayCard> {
    let timing = DayTiming::of(date, app.today());
    let habits = today_habits(app, date)?;
    let summary = DaySummary::from_outcomes(
        date,
        habits.iter().map(|habit| HabitDayOutcome {
            state: habit.state,
            min_reached: habit.min_reached,
        }),
    );

    let store = app.store();
    let kcal = store
        .kcal_totals_between(date, date)?
        .into_iter()
        .find_map(|(day, kcal)| (day == date).then_some(kcal));
    let water_ml = store
        .water_totals_between(date, date)?
        .into_iter()
        .find_map(|(day, ml)| (day == date).then_some(ml))
        .or_else(|| (timing != DayTiming::Future).then_some(0));

    Ok(DayCard {
        date,
        timing,
        summary,
        state: summary.state(),
        habits,
        kcal,
        water_ml,
    })
}

#[cfg(test)]
mod tests {
    use ritmo_domain::habit::{Frequency, Weekdays};
    use ritmo_domain::nutrition::{Nutrient, NutrientAmounts};

    use super::*;
    use crate::testing::{
        TestEnv, at, checkbox, counter, date, food_habit, test_env, time, water_habit,
    };
    use crate::usecases::checkin::{skip_habit, toggle_checkbox};
    use crate::usecases::habits::{create_habit, pause_habit, resume_habit};
    use crate::usecases::nutrition::{MealInput, add_meal};
    use crate::usecases::settings::update_settings;
    use crate::usecases::water::add_water;

    fn create(env: &TestEnv, write: crate::ports::habits::HabitWrite) -> HabitId {
        create_habit(&env.app, write).expect("cria o hábito")
    }

    /// Hábito semanal que só ocorre na terça-feira.
    fn tuesdays(name: &str) -> crate::ports::habits::HabitWrite {
        let mut write = checkbox(name);
        write.config.frequency = Frequency::Weekly;
        write.config.weekdays = Weekdays(4);
        write
    }

    fn cell(view: &MonthView, day: NaiveDate) -> &MonthCell {
        view.cells
            .iter()
            .find(|cell| cell.date == day)
            .expect("dia na grade")
    }

    #[test]
    fn month_cells_aggregate_the_day_and_leave_unscheduled_days_neutral() {
        let env = test_env();
        let habit = create(&env, tuesdays("Terça"));
        toggle_checkbox(&env.app, habit, date(2026, 11, 3)).expect("marca");
        toggle_checkbox(&env.app, habit, date(2026, 11, 17)).expect("marca");

        let view = month_view(&env.app, date(2026, 11, 30)).expect("lê");
        assert_eq!(view.month, date(2026, 11, 1));
        assert_eq!(cell(&view, date(2026, 11, 1)).state, DayState::Neutral);
        assert_eq!(cell(&view, date(2026, 11, 3)).state, DayState::Done);
        assert_eq!(cell(&view, date(2026, 11, 10)).state, DayState::Missed);
        assert_eq!(cell(&view, date(2026, 11, 17)).state, DayState::Done);
        assert_eq!(cell(&view, date(2026, 11, 24)).state, DayState::Missed);
        // Hoje é segunda: sem hábito programado, neutro (D8).
        assert_eq!(cell(&view, date(2026, 11, 30)).state, DayState::Neutral);
        // 1º de dezembro é terça e futuro: pendente, nunca não cumprido.
        assert_eq!(cell(&view, date(2026, 12, 1)).state, DayState::Pending);
    }

    #[test]
    fn month_grid_flags_today_and_the_days_of_the_next_month() {
        let env = test_env();
        create(&env, checkbox("Meditar"));
        let view = month_view(&env.app, date(2026, 11, 12)).expect("lê");
        assert_eq!(view.cells.len(), 35, "cinco semanas a partir do domingo");
        assert_eq!(view.cells[0].date, date(2026, 11, 1));
        assert!(view.cells[0].in_month);
        let last = view.cells.last().expect("célula");
        assert_eq!(last.date, date(2026, 12, 5));
        assert!(!last.in_month);
        let today: Vec<NaiveDate> = view
            .cells
            .iter()
            .filter(|cell| cell.is_today)
            .map(|cell| cell.date)
            .collect();
        assert_eq!(today, vec![date(2026, 11, 30)]);
        // Hoje pendente (D8); dias passados sem registro, não cumpridos.
        assert_eq!(cell(&view, date(2026, 11, 30)).state, DayState::Pending);
        assert_eq!(cell(&view, date(2026, 11, 29)).state, DayState::Missed);
    }

    #[test]
    fn paused_days_are_neutral_and_do_not_turn_into_missed() {
        let env = test_env();
        let habit = create(&env, checkbox("Meditar"));
        env.clock.set(at(date(2026, 11, 23), 9, 0));
        pause_habit(&env.app, habit).expect("pausa");
        env.clock.set(at(date(2026, 11, 27), 9, 0));
        resume_habit(&env.app, habit).expect("retoma");
        env.clock.set(at(date(2026, 11, 30), 10, 0));

        let view = month_view(&env.app, date(2026, 11, 30)).expect("lê");
        assert_eq!(cell(&view, date(2026, 11, 22)).state, DayState::Missed);
        for day in 23..=26 {
            assert_eq!(
                cell(&view, date(2026, 11, day)).state,
                DayState::Neutral,
                "pausado em {day}"
            );
        }
        assert_eq!(cell(&view, date(2026, 11, 27)).state, DayState::Missed);
        // Dias pausados ficam fora de N e de M.
        let missed_days = (1..=22).count() + (27..=29).count();
        assert_eq!(
            view.goals,
            GoalsMetCount {
                met: 0,
                total: u32::try_from(missed_days).expect("cabe em u32"),
            }
        );
    }

    #[test]
    fn month_counts_closed_days_with_goals_met_and_today_only_when_met() {
        let env = test_env();
        let mut write = checkbox("Meditar");
        write.config.start_date = date(2026, 11, 20);
        let habit = create(&env, write);
        for day in [20, 21, 22] {
            toggle_checkbox(&env.app, habit, date(2026, 11, day)).expect("marca");
        }

        // 20 a 29 são fechados com hábito (M = 10); antes de 20 é neutro.
        let view = month_view(&env.app, date(2026, 11, 30)).expect("lê");
        assert_eq!(view.goals, GoalsMetCount { met: 3, total: 10 });

        toggle_checkbox(&env.app, habit, env.app.today()).expect("marca hoje");
        let view = month_view(&env.app, date(2026, 11, 30)).expect("lê");
        assert_eq!(view.goals, GoalsMetCount { met: 4, total: 11 });
    }

    #[test]
    fn month_in_the_future_has_no_closed_days() {
        let env = test_env();
        create(&env, checkbox("Meditar"));
        let view = month_view(&env.app, date(2026, 12, 15)).expect("lê");
        assert_eq!(view.goals, GoalsMetCount { met: 0, total: 0 });
        assert!(
            view.cells
                .iter()
                .filter(|cell| cell.in_month)
                .all(|cell| cell.state == DayState::Pending),
            "dezembro inteiro é futuro: pendente"
        );
    }

    #[test]
    fn week_starts_on_sunday_and_follows_the_configured_first_day() {
        let env = test_env();
        let habit = create(&env, checkbox("Meditar"));
        toggle_checkbox(&env.app, habit, date(2026, 11, 30)).expect("marca");

        let sunday = week_view(&env.app, date(2026, 11, 30)).expect("lê");
        assert_eq!(sunday.days[0], date(2026, 11, 29));
        assert_eq!(sunday.days[6], date(2026, 12, 5));
        assert_eq!(
            sunday.rows[0].states,
            [
                HabitDayState::Missed,
                HabitDayState::Done,
                HabitDayState::Pending,
                HabitDayState::Pending,
                HabitDayState::Pending,
                HabitDayState::Pending,
                HabitDayState::Pending,
            ]
        );

        update_settings(&env.app, |settings| settings.week_first_day = 1).expect("grava");
        assert_eq!(first_weekday(&env.app).expect("lê"), Weekday::Mon);
        let monday = week_view(&env.app, date(2026, 11, 30)).expect("lê");
        assert_eq!(monday.days[0], date(2026, 11, 30));
        assert_eq!(monday.days[6], date(2026, 12, 6));
        assert_eq!(monday.rows[0].states[0], HabitDayState::Done);

        // Dia na ponta da semana anterior.
        let previous = week_view(&env.app, date(2026, 11, 29)).expect("lê");
        assert_eq!(previous.days[0], date(2026, 11, 23));
    }

    #[test]
    fn week_has_one_row_per_habit_scheduled_that_week_ordered_by_time() {
        let env = test_env();
        let mut late = checkbox("Tarde");
        late.config.time_of_day = Some(time(18, 0));
        let mut early = checkbox("Cedo");
        early.config.time_of_day = Some(time(7, 0));
        let untimed = create(&env, checkbox("Sem horário"));
        let late = create(&env, late);
        let early = create(&env, early);
        // Começa só em dezembro de 2026, depois da semana exibida.
        let mut later = checkbox("Depois");
        later.config.start_date = date(2026, 12, 20);
        create(&env, later);
        // Pausado desde antes da semana: sem linha.
        let paused = create(&env, checkbox("Pausado"));
        env.clock.set(at(date(2026, 11, 20), 9, 0));
        pause_habit(&env.app, paused).expect("pausa");
        env.clock.set(at(date(2026, 11, 30), 10, 0));

        let week = week_view(&env.app, date(2026, 11, 30)).expect("lê");
        let order: Vec<HabitId> = week.rows.iter().map(|row| row.habit_id).collect();
        assert_eq!(order, vec![early, late, untimed]);
    }

    #[test]
    fn week_row_is_unscheduled_on_days_the_habit_does_not_occur_and_skipped_looks_the_same() {
        let env = test_env();
        let habit = create(&env, tuesdays("Terça"));
        let week = week_view(&env.app, date(2026, 11, 30)).expect("lê");
        let states = week.rows[0].states;
        // Dom 29 a sáb 5: só a terça (índice 2) é programada.
        assert_eq!(states[2], HabitDayState::Pending);
        assert_eq!(
            states
                .iter()
                .filter(|state| **state == HabitDayState::Unscheduled)
                .count(),
            6
        );

        skip_habit(&env.app, habit, date(2026, 12, 1)).expect("pula");
        let week = week_view(&env.app, date(2026, 11, 30)).expect("lê");
        assert_eq!(week.rows[0].states[2], HabitDayState::Skipped);
    }

    #[test]
    fn day_card_of_a_future_day_is_pending_with_dashes_and_never_missed() {
        let env = test_env();
        create(&env, checkbox("Meditar"));
        create(&env, counter("Leitura", Some(10.0), 20.0));
        create(&env, water_habit());
        create(&env, food_habit());

        let card = day_card(&env.app, date(2026, 12, 5)).expect("lê");
        assert_eq!(card.timing, DayTiming::Future);
        assert_eq!(card.state, DayState::Pending);
        assert_eq!(card.habits.len(), 4);
        assert!(
            card.habits
                .iter()
                .all(|habit| habit.state == HabitDayState::Pending)
        );
        assert_eq!((card.summary.done, card.summary.scheduled), (0, 4));
        assert_eq!(card.kcal, None, "calorias de dia futuro: ausência");
        assert_eq!(card.water_ml, None, "água de dia futuro: ausência");
    }

    #[test]
    fn day_card_of_today_has_zero_water_and_no_calories_until_there_is_data() {
        let env = test_env();
        let today = env.app.today();
        create(&env, water_habit());
        create(&env, food_habit());

        let card = day_card(&env.app, today).expect("lê");
        assert_eq!(card.timing, DayTiming::Today);
        assert_eq!(card.water_ml, Some(0), "hoje sem registro: 0 L");
        assert_eq!(card.kcal, None, "sem refeição com kcal: ausência, não 0");

        add_water(&env.app, 1750).expect("água");
        let nutrients = NutrientAmounts::from_pairs(&[(Nutrient::Kcal, 1480.0)]).expect("valores");
        add_meal(
            &env.app,
            today,
            MealInput::new("Almoço", time(12, 30), nutrients),
        )
        .expect("refeição");
        let card = day_card(&env.app, today).expect("lê");
        assert_eq!(card.water_ml, Some(1750));
        assert_eq!(card.kcal, Some(1480.0));
        assert_eq!(card.state, DayState::Partial);
    }

    #[test]
    fn day_card_of_a_past_day_without_records_shows_zero_water() {
        let env = test_env();
        create(&env, checkbox("Meditar"));
        let card = day_card(&env.app, date(2026, 11, 25)).expect("lê");
        assert_eq!(card.timing, DayTiming::Past);
        assert_eq!(card.water_ml, Some(0));
        assert_eq!(card.kcal, None);
        assert_eq!(card.state, DayState::Missed);
    }

    #[test]
    fn day_card_of_a_neutral_day_has_no_habits_and_no_percent() {
        let env = test_env();
        create(&env, tuesdays("Terça"));
        let card = day_card(&env.app, env.app.today()).expect("lê");
        assert_eq!(card.state, DayState::Neutral);
        assert!(card.habits.is_empty());
        assert!(card.summary.is_neutral());
        assert_eq!(card.summary.percent(), None);
    }

    #[test]
    fn day_card_lists_skipped_habits_but_keeps_them_out_of_the_count() {
        let env = test_env();
        let today = env.app.today();
        let done = create(&env, checkbox("Meditar"));
        let skipped = create(&env, checkbox("Correr"));
        toggle_checkbox(&env.app, done, today).expect("marca");
        skip_habit(&env.app, skipped, today).expect("pula");

        let card = day_card(&env.app, today).expect("lê");
        assert_eq!(card.habits.len(), 2);
        assert_eq!(
            card.habits
                .iter()
                .find(|habit| habit.id == skipped)
                .map(|habit| habit.state),
            Some(HabitDayState::Skipped)
        );
        assert_eq!((card.summary.done, card.summary.scheduled), (1, 1));
        assert_eq!(card.state, DayState::Done);
    }

    #[test]
    fn day_card_orders_by_time_with_no_time_last() {
        let env = test_env();
        let mut early = checkbox("Cedo");
        early.config.time_of_day = Some(time(7, 0));
        create(&env, checkbox("Sem horário"));
        let early = create(&env, early);
        let card = day_card(&env.app, env.app.today()).expect("lê");
        assert_eq!(card.habits[0].id, early);
        assert_eq!(card.habits[1].time_of_day, None);
    }

    #[test]
    fn shifting_a_view_moves_the_selected_day_by_one_period() {
        let day = date(2026, 11, 30);
        assert_eq!(CalendarView::Day.shift(day, 1), date(2026, 12, 1));
        assert_eq!(CalendarView::Day.shift(day, -1), date(2026, 11, 29));
        assert_eq!(CalendarView::Week.shift(day, 1), date(2026, 12, 7));
        assert_eq!(CalendarView::Week.shift(day, -1), date(2026, 11, 23));
        assert_eq!(CalendarView::Month.shift(day, 1), date(2026, 12, 30));
        assert_eq!(CalendarView::Month.shift(day, -1), date(2026, 10, 30));
        assert_eq!(
            CalendarView::Month.shift(date(2026, 3, 31), -1),
            date(2026, 2, 28),
            "limitado ao fim do mês"
        );
    }

    #[test]
    fn first_weekday_is_sunday_without_the_setting() {
        let env = test_env();
        assert_eq!(first_weekday(&env.app).expect("lê"), Weekday::Sun);
    }
}
