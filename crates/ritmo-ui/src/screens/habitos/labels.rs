//! Textos da lista de Hábitos e do sheet Ações do hábito, derivados no Rust (o
//! `.slint` só exibe). Spec: docs/telas/habitos.md.
//!
//! PROVISÓRIO (sessão C): os formatos de recorrência (`Semanal · Seg`, `Seg a Sex`,
//! `Mensal · dias 1, 15`), do selo do mecanismo e das contagens extrapolam os exemplos
//! do `Habits.dc.html`.

use chrono::{NaiveDate, NaiveTime, Weekday};
use ritmo_app::usecases::habits::StatusCounts;
use ritmo_domain::habit::{Category, Frequency, Habit, HabitKind, HabitStatus, Tracking, Weekdays};
use ritmo_domain::state::Mechanism;

use crate::format::{decimal, short_date};

pub fn category_label(category: Category) -> &'static str {
    match category {
        HabitKind::Generic => "Genérico",
        HabitKind::Workout => "Treino",
        HabitKind::Food => "Alimentação",
        HabitKind::Water => "Hidratação",
        HabitKind::Reading => "Leitura",
        HabitKind::Study => "Estudos",
        HabitKind::Sleep => "Sono",
    }
}

pub fn tracking_label(tracking: Tracking) -> &'static str {
    match tracking {
        Tracking::Checkbox => "Checkbox",
        Tracking::Subtasks => "Subtarefas",
        Tracking::Counter => "Contador",
        Tracking::Duration => "Duração",
        Tracking::Quantity => "Quantidade",
    }
}

/// Mecanismo como a lista mostra e filtra (P5): o tipo do hábito vence o `tracking`
/// (hidratação é Contador, alimentação é Quantidade), como no `Habits.dc.html`.
pub fn listing_tracking(habit: &Habit) -> Tracking {
    match Mechanism::of(habit) {
        Mechanism::Checkbox => Tracking::Checkbox,
        Mechanism::Subtasks => Tracking::Subtasks,
        Mechanism::Water => Tracking::Counter,
        Mechanism::Food => Tracking::Quantity,
        Mechanism::LoggedValue => habit.tracking,
    }
}

/// Número sem casas inúteis: `2400.0` vira `2.400`, `2.5` vira `2,5`.
pub fn compact_number(value: f64, max_decimals: usize) -> String {
    let text = decimal(value, max_decimals);
    if text.contains(',') {
        text.trim_end_matches('0').trim_end_matches(',').to_string()
    } else {
        text
    }
}

/// Meta de água em ml ou L: `3000` vira `3 L`, `750` vira `750 ml`.
fn water_amount(ml: f64) -> String {
    if ml >= 1000.0 {
        format!("{} L", compact_number(ml / 1000.0, 2))
    } else {
        format!("{} ml", compact_number(ml, 0))
    }
}

fn logged_goal(habit: &Habit) -> Option<String> {
    let unit = habit
        .unit
        .as_deref()
        .map(str::trim)
        .filter(|unit| !unit.is_empty());
    let with_unit = |value: f64| match unit {
        Some(unit) => format!("{} {unit}", compact_number(value, 1)),
        None => compact_number(value, 1),
    };
    match (habit.goal_ideal, habit.goal_min) {
        (Some(ideal), _) => Some(with_unit(ideal)),
        (None, Some(min)) => Some(format!("mín. {}", with_unit(min))),
        (None, None) => None,
    }
}

/// Selo do mecanismo: `Checkbox`, `Subtarefas · 5`, `Duração · 45 min`,
/// `Quantidade · 2.400 kcal`, `Contador · 3 L`. Alimentação usa a meta de
/// `nutrition_goal` (D5).
pub fn mechanism_badge(habit: &Habit, subtasks_total: u32, kcal_goal: Option<f64>) -> String {
    let name = tracking_label(listing_tracking(habit));
    let goal = match Mechanism::of(habit) {
        Mechanism::Checkbox => None,
        Mechanism::Subtasks => (subtasks_total > 0).then(|| subtasks_total.to_string()),
        Mechanism::Water => habit.goal_ideal.map(water_amount),
        Mechanism::Food => kcal_goal.map(|kcal| format!("{} kcal", compact_number(kcal, 0))),
        Mechanism::LoggedValue => logged_goal(habit),
    };
    match goal {
        Some(goal) => format!("{name} · {goal}"),
        None => name.to_string(),
    }
}

fn weekday_short(day: Weekday) -> &'static str {
    match day {
        Weekday::Mon => "Seg",
        Weekday::Tue => "Ter",
        Weekday::Wed => "Qua",
        Weekday::Thu => "Qui",
        Weekday::Fri => "Sex",
        Weekday::Sat => "Sáb",
        Weekday::Sun => "Dom",
    }
}

const WEEK_FROM_MONDAY: [Weekday; 7] = [
    Weekday::Mon,
    Weekday::Tue,
    Weekday::Wed,
    Weekday::Thu,
    Weekday::Fri,
    Weekday::Sat,
    Weekday::Sun,
];

fn weekly_text(weekdays: Weekdays) -> String {
    let positions: Vec<usize> = WEEK_FROM_MONDAY
        .iter()
        .enumerate()
        .filter(|(_, day)| weekdays.contains(**day))
        .map(|(position, _)| position)
        .collect();
    let name = |position: usize| weekday_short(WEEK_FROM_MONDAY[position]);
    let contiguous = positions.windows(2).all(|pair| pair[1] == pair[0] + 1);
    match positions.as_slice() {
        [] => "Semanal".to_string(),
        [_, _, _, _, _, _, _] => "Diário".to_string(),
        [only] => format!("Semanal · {}", name(*only)),
        [first, last] if contiguous => format!("{} e {}", name(*first), name(*last)),
        [first, .., last] if contiguous => format!("{} a {}", name(*first), name(*last)),
        _ => positions
            .iter()
            .map(|position| name(*position))
            .collect::<Vec<_>>()
            .join(", "),
    }
}

fn monthly_text(days: &[u8]) -> String {
    match days {
        [] => "Mensal".to_string(),
        [only] => format!("Mensal · dia {only}"),
        many => {
            let list: Vec<String> = many.iter().map(u8::to_string).collect();
            format!("Mensal · dias {}", list.join(", "))
        }
    }
}

/// Recorrência sem o horário: `Diário`, `Semanal · Seg`, `Seg a Sex`, `Seg, Qua, Sex`,
/// `Mensal · dias 1, 15`.
pub fn recurrence(habit: &Habit) -> String {
    match habit.frequency {
        Frequency::Daily | Frequency::Weekly => weekly_text(habit.weekdays),
        Frequency::Monthly => monthly_text(&habit.month_days),
    }
}

fn clock(time: NaiveTime) -> String {
    time.format("%H:%M").to_string()
}

/// Linha de recorrência do item ativo: `Semanal · Seg · 18:30`.
pub fn recurrence_line(habit: &Habit) -> String {
    match habit.time_of_day {
        Some(time) => format!("{} · {}", recurrence(habit), clock(time)),
        None => recurrence(habit),
    }
}

/// Linha do cabeçalho do sheet de ações: `Quantidade · diário · 21:30`.
pub fn menu_detail(habit: &Habit) -> String {
    let base = format!(
        "{} · {}",
        tracking_label(listing_tracking(habit)),
        recurrence(habit).to_lowercase()
    );
    match habit.time_of_day {
        Some(time) => format!("{base} · {}", clock(time)),
        None => base,
    }
}

fn plural(count: usize, one: &str, many: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { many })
}

/// Subtítulo do cabeçalho: `10 ativos · 2 pausados · 3 arquivados`.
pub fn counts_subtitle(counts: StatusCounts) -> String {
    format!(
        "{} · {} · {}",
        plural(counts.active, "ativo", "ativos"),
        plural(counts.paused, "pausado", "pausados"),
        plural(counts.archived, "arquivado", "arquivados"),
    )
}

/// Linha de contagem da lista: `10 hábitos`, `1 hábito`, `3 hábitos em Treino`.
pub fn count_label(count: usize, category: Option<Category>) -> String {
    let base = plural(count, "hábito", "hábitos");
    match category {
        Some(category) => format!("{base} em {}", category_label(category)),
        None => base,
    }
}

/// Recorrência do item pausado ou arquivado: `Pausado desde 12 nov`, `Arquivado em 14 set`.
pub fn status_line(status: HabitStatus, since: Option<NaiveDate>) -> Option<String> {
    let date = since.map(short_date);
    match (status, date) {
        (HabitStatus::Active, _) => None,
        (HabitStatus::Paused, Some(date)) => Some(format!("Pausado desde {date}")),
        (HabitStatus::Paused, None) => Some("Pausado".to_string()),
        (HabitStatus::Archived, Some(date)) => Some(format!("Arquivado em {date}")),
        (HabitStatus::Archived, None) => Some("Arquivado".to_string()),
    }
}

/// Taxa de 30 dias: `97%` ou `—`.
pub fn rate_text(rate: Option<u8>) -> String {
    rate.map_or_else(|| "—".to_string(), |rate| format!("{rate}%"))
}

/// Texto da lista vazia (P6). `filtered` = a aba tem hábitos, mas a busca ou os filtros
/// escondem todos.
pub fn empty_text(status: HabitStatus, filtered: bool) -> &'static str {
    if filtered {
        return "Nenhum hábito encontrado";
    }
    match status {
        HabitStatus::Active => "Nenhum hábito ativo",
        HabitStatus::Paused => "Nenhum hábito pausado",
        HabitStatus::Archived => "Nenhum hábito arquivado",
    }
}

/// Subtítulo do card de template: a descrição, ou `3 hábitos · 18 subtarefas`.
pub fn template_subtitle(description: Option<&str>, habits: usize, subtasks: usize) -> String {
    if let Some(text) = description.map(str::trim).filter(|text| !text.is_empty()) {
        return text.to_string();
    }
    let base = plural(habits, "hábito", "hábitos");
    if subtasks > 0 {
        format!("{base} · {}", plural(subtasks, "subtarefa", "subtarefas"))
    } else {
        base
    }
}

#[cfg(test)]
mod tests {
    use ritmo_domain::ids::HabitId;

    use super::*;

    fn d(month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, month, day).expect("data válida")
    }

    fn habit() -> Habit {
        Habit {
            id: HabitId(1),
            name: "Leitura".to_string(),
            description: None,
            kind: HabitKind::Reading,
            category: HabitKind::Reading,
            icon: "cat-reading".to_string(),
            color_index: 0,
            tracking: Tracking::Quantity,
            unit: Some("págs".to_string()),
            step_value: None,
            goal_min: None,
            goal_ideal: Some(20.0),
            frequency: Frequency::Daily,
            weekdays: Weekdays::ALL,
            month_days: Vec::new(),
            time_of_day: NaiveTime::from_hms_opt(21, 30, 0),
            start_date: d(11, 1),
            end_date: None,
            auto_complete: true,
            status: HabitStatus::Active,
            sort_order: 0,
        }
    }

    fn weekly(mask: u8) -> Habit {
        Habit {
            frequency: Frequency::Weekly,
            weekdays: Weekdays(mask),
            ..habit()
        }
    }

    // Recorrência.

    #[test]
    fn daily_habit_reads_diario_with_its_time() {
        assert_eq!(recurrence(&habit()), "Diário");
        assert_eq!(recurrence_line(&habit()), "Diário · 21:30");
        let mut no_time = habit();
        no_time.time_of_day = None;
        assert_eq!(recurrence_line(&no_time), "Diário");
    }

    #[test]
    fn weekly_habit_names_the_days_like_the_design() {
        // Seg = 2, Qua = 8, Sex = 32, Sáb = 64, Dom = 1.
        assert_eq!(recurrence_line(&weekly(2)), "Semanal · Seg · 21:30");
        assert_eq!(recurrence(&weekly(62)), "Seg a Sex");
        assert_eq!(recurrence(&weekly(2 + 8 + 32)), "Seg, Qua, Sex");
        assert_eq!(recurrence(&weekly(64 + 1)), "Sáb e Dom");
        assert_eq!(recurrence(&weekly(2 + 4)), "Seg e Ter");
        assert_eq!(recurrence(&weekly(127)), "Diário");
        assert_eq!(recurrence(&weekly(0)), "Semanal");
    }

    #[test]
    fn monthly_habit_lists_the_days() {
        let monthly = |days: &[u8]| Habit {
            frequency: Frequency::Monthly,
            month_days: days.to_vec(),
            ..habit()
        };
        assert_eq!(recurrence(&monthly(&[15])), "Mensal · dia 15");
        assert_eq!(recurrence(&monthly(&[1, 15])), "Mensal · dias 1, 15");
        assert_eq!(recurrence(&monthly(&[])), "Mensal");
    }

    #[test]
    fn menu_detail_joins_mechanism_recurrence_and_time() {
        assert_eq!(menu_detail(&habit()), "Quantidade · diário · 21:30");
        let mut upper = weekly(2);
        upper.tracking = Tracking::Subtasks;
        upper.kind = HabitKind::Workout;
        upper.time_of_day = None;
        assert_eq!(menu_detail(&upper), "Subtarefas · semanal · seg");
    }

    // Selo do mecanismo e filtro de tipo.

    #[test]
    fn badge_names_the_mechanism_and_its_goal() {
        assert_eq!(mechanism_badge(&habit(), 0, None), "Quantidade · 20 págs");

        let checkbox = Habit {
            tracking: Tracking::Checkbox,
            goal_ideal: None,
            unit: None,
            ..habit()
        };
        assert_eq!(mechanism_badge(&checkbox, 0, None), "Checkbox");

        let subtasks = Habit {
            kind: HabitKind::Workout,
            tracking: Tracking::Subtasks,
            goal_ideal: None,
            ..habit()
        };
        assert_eq!(mechanism_badge(&subtasks, 5, None), "Subtarefas · 5");

        let duration = Habit {
            tracking: Tracking::Duration,
            unit: Some("min".to_string()),
            goal_ideal: Some(45.0),
            ..habit()
        };
        assert_eq!(mechanism_badge(&duration, 0, None), "Duração · 45 min");

        let min_only = Habit {
            tracking: Tracking::Duration,
            unit: Some("h".to_string()),
            goal_min: Some(7.0),
            goal_ideal: None,
            ..habit()
        };
        assert_eq!(mechanism_badge(&min_only, 0, None), "Duração · mín. 7 h");
    }

    #[test]
    fn badge_of_water_and_food_follows_the_kind() {
        let water = Habit {
            kind: HabitKind::Water,
            tracking: Tracking::Counter,
            goal_ideal: Some(3000.0),
            unit: Some("ml".to_string()),
            ..habit()
        };
        assert_eq!(mechanism_badge(&water, 0, None), "Contador · 3 L");
        let small = Habit {
            goal_ideal: Some(750.0),
            ..water.clone()
        };
        assert_eq!(mechanism_badge(&small, 0, None), "Contador · 750 ml");
        let fractional = Habit {
            goal_ideal: Some(2500.0),
            ..water
        };
        assert_eq!(mechanism_badge(&fractional, 0, None), "Contador · 2,5 L");

        let food = Habit {
            kind: HabitKind::Food,
            tracking: Tracking::Quantity,
            goal_ideal: None,
            ..habit()
        };
        assert_eq!(
            mechanism_badge(&food, 0, Some(2400.0)),
            "Quantidade · 2.400 kcal"
        );
        assert_eq!(mechanism_badge(&food, 0, None), "Quantidade");
    }

    #[test]
    fn listing_tracking_lets_the_kind_win_over_the_stored_tracking() {
        let water = Habit {
            kind: HabitKind::Water,
            tracking: Tracking::Checkbox,
            ..habit()
        };
        assert_eq!(listing_tracking(&water), Tracking::Counter);
        let food = Habit {
            kind: HabitKind::Food,
            tracking: Tracking::Checkbox,
            ..habit()
        };
        assert_eq!(listing_tracking(&food), Tracking::Quantity);
        assert_eq!(listing_tracking(&habit()), Tracking::Quantity);
    }

    #[test]
    fn compact_number_drops_useless_decimals() {
        assert_eq!(compact_number(3.0, 2), "3");
        assert_eq!(compact_number(2.5, 2), "2,5");
        assert_eq!(compact_number(1.75, 2), "1,75");
        assert_eq!(compact_number(2400.0, 0), "2.400");
        assert_eq!(compact_number(100.0, 1), "100");
        assert_eq!(compact_number(0.0, 1), "0");
    }

    // Cabeçalho, contagens e listas vazias.

    #[test]
    fn subtitle_counts_every_status_with_singular_and_zero() {
        let counts = |active, paused, archived| StatusCounts {
            active,
            paused,
            archived,
        };
        assert_eq!(
            counts_subtitle(counts(10, 2, 3)),
            "10 ativos · 2 pausados · 3 arquivados"
        );
        assert_eq!(
            counts_subtitle(counts(1, 1, 1)),
            "1 ativo · 1 pausado · 1 arquivado"
        );
        assert_eq!(
            counts_subtitle(counts(0, 0, 0)),
            "0 ativos · 0 pausados · 0 arquivados"
        );
    }

    #[test]
    fn count_label_has_singular_and_the_category() {
        assert_eq!(count_label(10, None), "10 hábitos");
        assert_eq!(count_label(1, None), "1 hábito");
        assert_eq!(count_label(0, None), "0 hábitos");
        assert_eq!(
            count_label(3, Some(HabitKind::Workout)),
            "3 hábitos em Treino"
        );
        assert_eq!(
            count_label(1, Some(HabitKind::Water)),
            "1 hábito em Hidratação"
        );
    }

    #[test]
    fn status_line_names_the_date() {
        assert_eq!(status_line(HabitStatus::Active, Some(d(11, 1))), None);
        assert_eq!(
            status_line(HabitStatus::Paused, Some(d(11, 12))),
            Some("Pausado desde 12 nov".to_string())
        );
        assert_eq!(
            status_line(HabitStatus::Archived, Some(d(9, 14))),
            Some("Arquivado em 14 set".to_string())
        );
        assert_eq!(
            status_line(HabitStatus::Paused, None),
            Some("Pausado".to_string())
        );
    }

    #[test]
    fn rate_text_shows_a_dash_without_data() {
        assert_eq!(rate_text(Some(97)), "97%");
        assert_eq!(rate_text(Some(0)), "0%");
        assert_eq!(rate_text(None), "—");
    }

    #[test]
    fn empty_text_depends_on_the_tab_and_on_filtering() {
        assert_eq!(
            empty_text(HabitStatus::Active, false),
            "Nenhum hábito ativo"
        );
        assert_eq!(
            empty_text(HabitStatus::Paused, false),
            "Nenhum hábito pausado"
        );
        assert_eq!(
            empty_text(HabitStatus::Archived, false),
            "Nenhum hábito arquivado"
        );
        assert_eq!(
            empty_text(HabitStatus::Paused, true),
            "Nenhum hábito encontrado"
        );
    }

    #[test]
    fn template_subtitle_prefers_the_description() {
        assert_eq!(
            template_subtitle(Some("Água, meditação e leitura"), 3, 0),
            "Água, meditação e leitura"
        );
        assert_eq!(template_subtitle(None, 3, 18), "3 hábitos · 18 subtarefas");
        assert_eq!(
            template_subtitle(Some("  "), 1, 1),
            "1 hábito · 1 subtarefa"
        );
        assert_eq!(template_subtitle(None, 2, 0), "2 hábitos");
    }
}
