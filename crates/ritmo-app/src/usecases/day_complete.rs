//! Casos de uso do estado vazio (primeiro uso) e da tela "Dia completo"
//! (docs/telas/estados-especiais.md). O Dashboard tem os dele em `dashboard.rs`.

use chrono::{Days, NaiveDate};
use ritmo_domain::day::{StreakResult, Streaks};
use ritmo_domain::habit::{Category, HabitKind};
use ritmo_domain::ids::TemplateId;
use ritmo_domain::state::HabitDayState;

use super::{habits, today, water};
use crate::app::App;
use crate::error::AppResult;
use crate::ports::Template;

// ---------------------------------------------------------------- estado vazio

/// É o primeiro uso: não existe nenhum hábito? PROVISÓRIO (estados-especiais.md, Em aberto):
/// pausados e arquivados contam como existentes, então só excluir o último hábito volta ao
/// estado vazio.
pub fn is_first_use(app: &App) -> AppResult<bool> {
    Ok(app.store().habits()?.is_empty())
}

/// Quantos templates o estado vazio sugere.
pub const SUGGESTED_TEMPLATES: usize = 3;

/// Os três templates do design (EmptyState.dc.html), na ordem em que aparecem.
const DESIGN_TEMPLATES: [&str; SUGGESTED_TEMPLATES] =
    ["Rotina matinal", "Treino ABC", "Beber 3 L de água"];

/// Um template sugerido no estado vazio.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EmptyStateTemplate {
    pub id: TemplateId,
    pub name: String,
    pub description: Option<String>,
    /// Categoria e ícone do primeiro hábito do template (cor e ícone da linha).
    pub category: Category,
    pub icon: String,
}

/// Escolhe até três templates embutidos. PROVISÓRIO (estados-especiais.md, Em aberto): os do design
/// que existirem por nome, na ordem do design; se faltar, completa com os primeiros embutidos
/// (por `id`). Os templates do usuário nunca entram.
pub fn suggest_templates(templates: &[Template]) -> Vec<&Template> {
    let mut builtin: Vec<&Template> = templates.iter().filter(|t| t.builtin).collect();
    builtin.sort_by_key(|t| t.id);

    let mut picked: Vec<&Template> = DESIGN_TEMPLATES
        .iter()
        .filter_map(|name| builtin.iter().copied().find(|t| t.name == *name))
        .collect();
    for template in builtin {
        if picked.len() >= SUGGESTED_TEMPLATES {
            break;
        }
        if !picked.iter().any(|p| p.id == template.id) {
            picked.push(template);
        }
    }
    picked
}

/// Templates sugeridos do estado vazio, a partir dos embutidos do banco (`template.builtin = 1`).
pub fn empty_state_templates(app: &App) -> AppResult<Vec<EmptyStateTemplate>> {
    let all = habits::templates(app)?;
    Ok(suggest_templates(&all)
        .into_iter()
        .map(|template| {
            let first = template.snapshot.habits.first();
            EmptyStateTemplate {
                id: template.id,
                name: template.name.clone(),
                description: template.description.clone(),
                category: first.map_or(HabitKind::Generic, |habit| habit.category),
                icon: first.map_or_else(|| "cat-generic".to_string(), |habit| habit.icon.clone()),
            }
        })
        .collect())
}

// ---------------------------------------------------------------- dia completo

/// Um dos sete círculos de "Dia completo".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WeekDay {
    pub date: NaiveDate,
    /// `Met` = metas cumpridas (check), `Failed` = não cumprido (×), `Neutral` = nenhum hábito
    /// programado (tracejado).
    pub result: StreakResult,
}

/// Subtarefas feitas e total de hoje, somando os treinos programados.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkoutProgress {
    pub done: u32,
    pub total: u32,
}

/// Tudo que "Dia completo" mostra, em unidades canônicas (ml, kcal): a UI formata.
#[derive(Debug, Clone, PartialEq)]
pub struct DayCompleteView {
    pub date: NaiveDate,
    /// `os N hábitos de hoje`: programados hoje, sem os pulados.
    pub habits_today: u32,
    pub streaks: Streaks,
    /// Os últimos sete dias até hoje, do mais antigo ao de hoje.
    pub week: Vec<WeekDay>,
    /// `None` = sem treino programado hoje (a tela mostra `—`, PROVISÓRIO).
    pub workout: Option<WorkoutProgress>,
    /// Soma de `water_entry` do dia. `None` = sem hábito de hidratação programado hoje.
    pub water_ml: Option<i64>,
    /// Soma de kcal do dia. `None` = sem hábito de alimentação programado hoje ou nenhuma
    /// kcal informada (ausência, nunca 0).
    pub kcal: Option<f64>,
}

/// Lê "Dia completo" para hoje (`app.today()`).
pub fn day_complete_view(app: &App) -> AppResult<DayCompleteView> {
    let date = app.today();
    let from = date.checked_sub_days(Days::new(6)).unwrap_or(date);
    let summaries = today::day_summaries(app, from, date)?;
    let habits_today = summaries.last().map_or(0, |summary| summary.scheduled);
    let week = summaries
        .iter()
        .map(|summary| WeekDay {
            date: summary.date,
            result: summary.streak_result(),
        })
        .collect();

    // Só conta o que está programado hoje e não foi pulado.
    let rows: Vec<_> = today::today_habits(app, date)?
        .into_iter()
        .filter(|row| row.state != HabitDayState::Skipped)
        .collect();

    let workouts: Vec<_> = rows
        .iter()
        .filter(|row| row.kind == HabitKind::Workout && row.subtasks_total > 0)
        .collect();
    let workout = (!workouts.is_empty()).then(|| WorkoutProgress {
        done: workouts.iter().map(|row| row.subtasks_done).sum(),
        total: workouts.iter().map(|row| row.subtasks_total).sum(),
    });

    let water_ml = if rows.iter().any(|row| row.kind == HabitKind::Water) {
        Some(water::water_total(app, date)?)
    } else {
        None
    };

    let kcal = if rows.iter().any(|row| row.kind == HabitKind::Food) {
        // Só dias com kcal informada voltam linha: sem kcal hoje é ausência, nunca 0.
        let totals = app.store().kcal_totals_between(date, date)?;
        totals.first().map(|(_, kcal)| *kcal)
    } else {
        None
    };

    Ok(DayCompleteView {
        date,
        habits_today,
        streaks: today::streaks(app, date)?,
        week,
        workout,
        water_ml,
        kcal,
    })
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDateTime;
    use ritmo_domain::lifecycle::{HabitSnapshot, TemplateSnapshot};
    use ritmo_domain::nutrition::{Nutrient, NutrientAmounts};

    use super::*;
    use crate::testing::{
        TestEnv, at, checkbox, date, food_habit, test_env, time, water_habit, workout,
    };
    use crate::usecases::checkin::{skip_habit, toggle_checkbox, toggle_subtask};
    use crate::usecases::habits::{create_habit, delete_habit, pause_habit};
    use crate::usecases::nutrition::{MealInput, add_meal};
    use crate::usecases::water::add_water;

    fn create(
        env: &TestEnv,
        write: crate::ports::habits::HabitWrite,
    ) -> ritmo_domain::ids::HabitId {
        create_habit(&env.app, write).expect("cria o hábito")
    }

    // Estado vazio: critério.

    #[test]
    fn first_use_until_a_habit_exists() {
        let env = test_env();
        assert!(is_first_use(&env.app).expect("lê"));
        let habit = create(&env, checkbox("Ler"));
        assert!(!is_first_use(&env.app).expect("lê"));
        delete_habit(&env.app, habit).expect("exclui");
        assert!(
            is_first_use(&env.app).expect("lê"),
            "excluir o último volta"
        );
    }

    #[test]
    fn paused_and_archived_habits_still_count_as_existing() {
        let env = test_env();
        let paused = create(&env, checkbox("Ler"));
        pause_habit(&env.app, paused).expect("pausa");
        assert!(!is_first_use(&env.app).expect("lê"), "só pausado");
        delete_habit(&env.app, paused).expect("exclui");
        assert!(is_first_use(&env.app).expect("lê"));

        let archived = create(&env, checkbox("Meditar"));
        crate::usecases::habits::archive_habit(&env.app, archived).expect("arquiva");
        assert!(!is_first_use(&env.app).expect("lê"), "só arquivado");
    }

    // Estado vazio: templates sugeridos.

    fn template(id: i64, name: &str, builtin: bool) -> Template {
        Template {
            id: TemplateId(id),
            name: name.to_string(),
            description: Some(format!("descrição de {name}")),
            snapshot: TemplateSnapshot::new(Vec::<HabitSnapshot>::new()),
            builtin,
            created_at: NaiveDateTime::default(),
        }
    }

    fn names(picked: &[&Template]) -> Vec<String> {
        picked.iter().map(|t| t.name.clone()).collect()
    }

    #[test]
    fn the_three_design_templates_come_first_and_in_design_order() {
        let all = vec![
            template(1, "Beber 3 L de água", true),
            template(2, "Outro", true),
            template(3, "Treino ABC", true),
            template(4, "Rotina matinal", true),
        ];
        assert_eq!(
            names(&suggest_templates(&all)),
            ["Rotina matinal", "Treino ABC", "Beber 3 L de água"]
        );
    }

    #[test]
    fn missing_design_templates_are_replaced_by_the_first_builtin_ones() {
        let all = vec![
            template(1, "Zebra", true),
            template(2, "Treino ABC", true),
            template(3, "Alfa", true),
            template(4, "Beta", true),
        ];
        assert_eq!(
            names(&suggest_templates(&all)),
            ["Treino ABC", "Zebra", "Alfa"],
            "o do design primeiro, depois os embutidos por id"
        );
    }

    #[test]
    fn user_templates_are_never_suggested() {
        let all = vec![
            template(1, "Rotina matinal", false),
            template(2, "Meu modelo", false),
        ];
        assert!(suggest_templates(&all).is_empty());
    }

    #[test]
    fn at_most_three_templates_are_suggested() {
        let all: Vec<Template> = (1..=6)
            .map(|id| template(id, &format!("T{id}"), true))
            .collect();
        assert_eq!(suggest_templates(&all).len(), 3);
    }

    #[test]
    fn without_builtin_templates_in_the_database_the_list_is_empty() {
        // O MemoryStore só cria templates do usuário.
        let env = test_env();
        let habit = create(&env, checkbox("Ler"));
        crate::usecases::habits::save_as_template(&env.app, habit, "Meu modelo", None)
            .expect("template");
        assert!(empty_state_templates(&env.app).expect("lê").is_empty());
    }

    // Dia completo.

    /// Dia `day` de novembro de 2026.
    fn nov(day: u32) -> NaiveDate {
        date(2026, 11, day)
    }

    #[test]
    fn habit_count_is_the_scheduled_habits_without_the_skipped() {
        let env = test_env();
        let today = env.app.today();
        let done = create(&env, checkbox("Meditar"));
        let skipped = create(&env, checkbox("Correr"));
        create(&env, checkbox("Ler"));
        toggle_checkbox(&env.app, done, today).expect("marca");
        skip_habit(&env.app, skipped, today).expect("pula");

        let view = day_complete_view(&env.app).expect("lê");
        assert_eq!(view.habits_today, 2);
        assert_eq!(view.date, today);
    }

    #[test]
    fn week_shows_the_real_result_of_each_of_the_last_seven_days() {
        // Hábito diário desde 1/11. Cumpridos: 26, 27, 29 e hoje (30). Falhos: 24, 25 e 28.
        let env = test_env();
        let habit = create(&env, checkbox("Meditar"));
        for day in [26, 27, 29, 30] {
            toggle_checkbox(&env.app, habit, nov(day)).expect("marca");
        }

        let view = day_complete_view(&env.app).expect("lê");
        let results: Vec<(NaiveDate, StreakResult)> =
            view.week.iter().map(|d| (d.date, d.result)).collect();
        assert_eq!(
            results,
            vec![
                (nov(24), StreakResult::Failed),
                (nov(25), StreakResult::Failed),
                (nov(26), StreakResult::Met),
                (nov(27), StreakResult::Met),
                (nov(28), StreakResult::Failed),
                (nov(29), StreakResult::Met),
                (nov(30), StreakResult::Met),
            ]
        );
        assert_eq!(view.streaks.current, 2, "29 e 30");
        assert_eq!(view.streaks.record, 2);
    }

    #[test]
    fn days_before_any_habit_existed_are_neutral() {
        let env = test_env();
        let mut write = checkbox("Meditar");
        write.config.start_date = nov(28);
        let habit = create(&env, write);
        toggle_checkbox(&env.app, habit, env.app.today()).expect("marca");

        let view = day_complete_view(&env.app).expect("lê");
        let results: Vec<StreakResult> = view.week.iter().map(|d| d.result).collect();
        assert_eq!(&results[..4], &[StreakResult::Neutral; 4], "24 a 27");
        assert_eq!(view.week.len(), 7);
        assert_eq!(view.week[6].date, nov(30));
        assert_eq!(view.week[6].result, StreakResult::Met);
    }

    #[test]
    fn tiles_carry_the_workout_water_and_kcal_of_the_day() {
        let env = test_env();
        let today = env.app.today();
        let train = create(&env, workout("Treino", &["A", "B", "C"]));
        create(&env, water_habit());
        create(&env, food_habit());
        let subtasks = env.app.store().subtasks(train).expect("lê");
        toggle_subtask(&env.app, subtasks[0].id, today).expect("marca");
        toggle_subtask(&env.app, subtasks[1].id, today).expect("marca");
        add_water(&env.app, 1500).expect("água");
        add_water(&env.app, 1500).expect("água");
        let nutrients = NutrientAmounts::from_pairs(&[(Nutrient::Kcal, 2380.0)]).expect("valores");
        add_meal(
            &env.app,
            today,
            MealInput::new("Almoço", time(12, 0), nutrients),
        )
        .expect("refeição");

        let view = day_complete_view(&env.app).expect("lê");
        assert_eq!(view.workout, Some(WorkoutProgress { done: 2, total: 3 }));
        assert_eq!(view.water_ml, Some(3000));
        assert_eq!(view.kcal, Some(2380.0));
    }

    #[test]
    fn kcal_not_informed_is_absent_not_zero() {
        let env = test_env();
        let today = env.app.today();
        create(&env, food_habit());
        let nutrients = NutrientAmounts::from_pairs(&[(Nutrient::Protein, 30.0)]).expect("valores");
        add_meal(
            &env.app,
            today,
            MealInput::new("Lanche", time(16, 0), nutrients),
        )
        .expect("refeição");

        let view = day_complete_view(&env.app).expect("lê");
        assert_eq!(view.kcal, None);
    }

    #[test]
    fn tiles_without_a_scheduled_habit_have_no_data() {
        let env = test_env();
        create(&env, checkbox("Meditar"));
        let view = day_complete_view(&env.app).expect("lê");
        assert_eq!(view.workout, None);
        assert_eq!(view.water_ml, None);
        assert_eq!(view.kcal, None);
    }

    #[test]
    fn a_skipped_workout_has_no_tile_data() {
        let env = test_env();
        let train = create(&env, workout("Treino", &["A", "B"]));
        skip_habit(&env.app, train, env.app.today()).expect("pula");
        assert_eq!(day_complete_view(&env.app).expect("lê").workout, None);
    }

    #[test]
    fn water_tile_is_zero_when_the_habit_exists_but_nothing_was_drunk() {
        let env = test_env();
        create(&env, water_habit());
        let view = day_complete_view(&env.app).expect("lê");
        assert_eq!(view.water_ml, Some(0));
    }

    #[test]
    fn view_works_without_any_habit() {
        let env = test_env();
        let view = day_complete_view(&env.app).expect("lê");
        assert_eq!(view.habits_today, 0);
        assert_eq!(view.week.len(), 7);
        assert!(view.week.iter().all(|d| d.result == StreakResult::Neutral));
        assert_eq!((view.streaks.current, view.streaks.record), (0, 0));
    }

    #[test]
    fn the_week_follows_the_clock() {
        let env = test_env();
        create(&env, checkbox("Meditar"));
        env.clock.set(at(nov(5), 8, 0));
        let view = day_complete_view(&env.app).expect("lê");
        assert_eq!(view.week[0].date, date(2026, 10, 30), "seis dias antes");
        assert_eq!(view.week[6].date, nov(5));
    }
}
