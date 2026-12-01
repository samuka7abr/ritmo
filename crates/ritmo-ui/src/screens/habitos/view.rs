//! O que a lista de Hábitos mostra: aplica aba, categoria, tipo e busca ao
//! `HabitsOverview` e monta os textos e as barras. Sem Slint, para ser testável.
//!
//! PROVISÓRIO (sessão C): P5 (filtro Tipo = mecanismo), P6 (busca só na aba atual, por
//! nome ou categoria, sem diferenciar maiúsculas nem acentos) e P7 (mini-barras com os
//! estados reais dos últimos 14 dias).

use ritmo_app::ports::templates::Template;
use ritmo_app::usecases::habits::{HabitListItem, HabitsOverview, SPARK_DAYS, StatusCounts};
use ritmo_domain::habit::{Category, HabitKind, HabitStatus, Tracking};
use ritmo_domain::state::HabitDayState;

use super::labels;

/// Legenda da taxa dos itens ativos.
const RATE_CAPTION: &str = "30 dias";

/// Filtros ativos da lista (aba, chip de categoria, tipo e busca).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filter {
    pub status: HabitStatus,
    pub category: Option<Category>,
    pub tracking: Option<Tracking>,
    pub query: String,
}

impl Filter {
    /// A partir dos índices que o `.slint` guarda: aba (0 Ativos, 1 Pausados, 2 Arquivados),
    /// chip (0 Todos, 1.. na ordem de `HabitKind::ALL`) e tipo (0 Todos, 1.. na ordem de
    /// `Tracking::ALL`). Índice fora da faixa vale como "todos"/"Ativos".
    pub fn from_indices(tab: i32, category: i32, tracking: i32, query: &str) -> Self {
        let pick = |index: i32| usize::try_from(index).ok().and_then(|i| i.checked_sub(1));
        Filter {
            status: match tab {
                1 => HabitStatus::Paused,
                2 => HabitStatus::Archived,
                _ => HabitStatus::Active,
            },
            category: pick(category).and_then(|i| HabitKind::ALL.get(i).copied()),
            tracking: pick(tracking).and_then(|i| Tracking::ALL.get(i).copied()),
            query: query.trim().to_string(),
        }
    }
}

/// Minúsculas e sem acento: a busca não diferencia `Hidratação` de `hidratacao`.
fn fold(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            other => other,
        })
        .collect()
}

/// A busca acha o hábito pelo nome ou pelo nome da categoria?
fn matches_query(item: &HabitListItem, folded_query: &str) -> bool {
    folded_query.is_empty()
        || fold(&item.habit.name).contains(folded_query)
        || fold(labels::category_label(item.habit.category)).contains(folded_query)
}

/// 0 = nada (cor `line`), 1 = parcial (meio tom), 2 = concluído. Pendente, não cumprido,
/// pulado e não programado ficam em "nada" (P7).
pub fn bar_level(state: HabitDayState) -> i32 {
    match state {
        HabitDayState::Done => 2,
        HabitDayState::Partial => 1,
        HabitDayState::Pending
        | HabitDayState::Missed
        | HabitDayState::Unscheduled
        | HabitDayState::Skipped => 0,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ItemView {
    pub id: i64,
    pub name: String,
    pub recurrence: String,
    pub badge: String,
    pub icon: String,
    pub category: Category,
    pub bars: [i32; SPARK_DAYS],
    pub rate: String,
    pub rate_caption: String,
    /// `Retomar` (pausado) ou `Restaurar` (arquivado); vazio nos ativos.
    pub action: &'static str,
    pub archived: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TemplateView {
    pub id: i64,
    pub name: String,
    pub subtitle: String,
    /// Até três categorias distintas, na ordem do snapshot.
    pub categories: Vec<Category>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ListView {
    pub subtitle: String,
    pub counts: StatusCounts,
    pub count_label: String,
    pub type_label: String,
    /// Texto da lista vazia; `None` quando há itens.
    pub empty_text: Option<&'static str>,
    pub items: Vec<ItemView>,
    pub templates: Vec<TemplateView>,
}

fn item_view(item: &HabitListItem, kcal_goal: Option<f64>) -> ItemView {
    let habit = &item.habit;
    let active = habit.status == HabitStatus::Active;
    let (rate, rate_caption) = if active {
        (labels::rate_text(item.rate_30), RATE_CAPTION.to_string())
    } else {
        // Pausado e arquivado: `—` e o nome da categoria (Habits.dc.html).
        (
            labels::rate_text(None),
            labels::category_label(habit.category).to_string(),
        )
    };
    ItemView {
        id: habit.id.0,
        name: habit.name.clone(),
        recurrence: labels::status_line(habit.status, item.status_since)
            .unwrap_or_else(|| labels::recurrence_line(habit)),
        badge: labels::mechanism_badge(habit, item.subtasks_total, kcal_goal),
        icon: habit.icon.clone(),
        category: habit.category,
        bars: item.last_days.map(bar_level),
        rate,
        rate_caption,
        action: match habit.status {
            HabitStatus::Active => "",
            HabitStatus::Paused => "Retomar",
            HabitStatus::Archived => "Restaurar",
        },
        archived: habit.status == HabitStatus::Archived,
    }
}

fn template_view(template: &Template) -> TemplateView {
    let habits = &template.snapshot.habits;
    let mut categories: Vec<Category> = Vec::new();
    for habit in habits {
        if categories.len() < 3 && !categories.contains(&habit.category) {
            categories.push(habit.category);
        }
    }
    let subtasks = habits.iter().map(|habit| habit.subtasks.len()).sum();
    TemplateView {
        id: template.id.0,
        name: template.name.clone(),
        subtitle: labels::template_subtitle(
            template.description.as_deref(),
            habits.len(),
            subtasks,
        ),
        categories,
    }
}

/// Monta a tela: itens da aba filtrados pela categoria, pelo tipo e pela busca, mais as
/// contagens (que não dependem dos filtros) e os templates.
pub fn build(overview: &HabitsOverview, templates: &[Template], filter: &Filter) -> ListView {
    let counts = overview.counts();
    let folded_query = fold(filter.query.trim());
    let in_tab: Vec<&HabitListItem> = overview
        .items
        .iter()
        .filter(|item| item.habit.status == filter.status)
        .collect();
    let items: Vec<ItemView> = in_tab
        .iter()
        .filter(|item| filter.category.is_none_or(|c| item.habit.category == c))
        .filter(|item| {
            filter
                .tracking
                .is_none_or(|t| labels::listing_tracking(&item.habit) == t)
        })
        .filter(|item| matches_query(item, &folded_query))
        .map(|item| item_view(item, overview.kcal_goal))
        .collect();
    ListView {
        subtitle: labels::counts_subtitle(counts),
        counts,
        count_label: labels::count_label(items.len(), filter.category),
        type_label: match filter.tracking {
            Some(tracking) => format!("Tipo: {}", labels::tracking_label(tracking)),
            None => "Tipo: todos".to_string(),
        },
        empty_text: items
            .is_empty()
            .then(|| labels::empty_text(filter.status, !in_tab.is_empty())),
        items,
        templates: templates.iter().map(template_view).collect(),
    }
}

#[cfg(test)]
mod tests {
    use chrono::{NaiveDate, NaiveTime};
    use ritmo_app::ports::templates::Template;
    use ritmo_domain::habit::{Frequency, Habit, Weekdays};
    use ritmo_domain::ids::{HabitId, TemplateId};
    use ritmo_domain::lifecycle::{HabitSnapshot, SubtaskSnapshot, TemplateSnapshot};

    use super::*;

    fn d(month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, month, day).expect("data válida")
    }

    fn habit(
        id: i64,
        name: &str,
        kind: HabitKind,
        tracking: Tracking,
        status: HabitStatus,
    ) -> Habit {
        Habit {
            id: HabitId(id),
            name: name.to_string(),
            description: None,
            kind,
            category: kind,
            icon: format!("cat-{}", kind.as_str()),
            color_index: 0,
            tracking,
            unit: None,
            step_value: None,
            goal_min: None,
            goal_ideal: None,
            frequency: Frequency::Daily,
            weekdays: Weekdays::ALL,
            month_days: Vec::new(),
            time_of_day: NaiveTime::from_hms_opt(7, 0, 0),
            start_date: d(11, 1),
            end_date: None,
            auto_complete: true,
            status,
            sort_order: id,
        }
    }

    fn list_item(habit: Habit, rate: Option<u8>) -> HabitListItem {
        let since = (habit.status != HabitStatus::Active).then(|| d(11, 12));
        HabitListItem {
            habit,
            subtasks_total: 0,
            status_since: since,
            last_days: [HabitDayState::Unscheduled; SPARK_DAYS],
            rate_30: rate,
        }
    }

    fn overview() -> HabitsOverview {
        use HabitKind::{Generic, Sleep, Study, Water, Workout};
        use HabitStatus::{Active, Archived, Paused};
        use Tracking::{Checkbox, Counter, Duration, Subtasks};
        HabitsOverview {
            items: vec![
                list_item(habit(1, "Meditação", Generic, Checkbox, Active), Some(97)),
                list_item(habit(2, "Sono", Sleep, Duration, Active), Some(90)),
                list_item(habit(3, "Upper Body", Workout, Subtasks, Active), Some(92)),
                list_item(habit(4, "Hidratação", Water, Counter, Active), Some(63)),
                list_item(habit(5, "Corrida 5 km", Workout, Duration, Paused), None),
                list_item(habit(6, "Duolingo", Study, Counter, Archived), None),
            ],
            kcal_goal: None,
        }
    }

    fn filter(status: HabitStatus) -> Filter {
        Filter {
            status,
            category: None,
            tracking: None,
            query: String::new(),
        }
    }

    fn names(view: &ListView) -> Vec<&str> {
        view.items.iter().map(|i| i.name.as_str()).collect()
    }

    // Filtros.

    #[test]
    fn each_tab_lists_only_its_status_in_manual_order() {
        let overview = overview();
        let active = build(&overview, &[], &filter(HabitStatus::Active));
        assert_eq!(
            names(&active),
            ["Meditação", "Sono", "Upper Body", "Hidratação"]
        );
        let paused = build(&overview, &[], &filter(HabitStatus::Paused));
        assert_eq!(names(&paused), ["Corrida 5 km"]);
        let archived = build(&overview, &[], &filter(HabitStatus::Archived));
        assert_eq!(names(&archived), ["Duolingo"]);
    }

    #[test]
    fn the_counts_ignore_the_filters() {
        let overview = overview();
        let mut f = filter(HabitStatus::Active);
        f.category = Some(HabitKind::Workout);
        f.query = "zzz".to_string();
        let view = build(&overview, &[], &f);
        assert_eq!(
            (view.counts.active, view.counts.paused, view.counts.archived),
            (4, 1, 1)
        );
        assert_eq!(view.subtitle, "4 ativos · 1 pausado · 1 arquivado");
    }

    #[test]
    fn category_chip_filters_and_shows_in_the_count_line() {
        let overview = overview();
        let mut f = filter(HabitStatus::Active);
        f.category = Some(HabitKind::Workout);
        let view = build(&overview, &[], &f);
        assert_eq!(names(&view), ["Upper Body"]);
        assert_eq!(view.count_label, "1 hábito em Treino");
        assert_eq!(
            build(&overview, &[], &filter(HabitStatus::Active)).count_label,
            "4 hábitos"
        );
    }

    #[test]
    fn type_filter_follows_the_displayed_mechanism() {
        let overview = overview();
        let mut f = filter(HabitStatus::Active);
        f.tracking = Some(Tracking::Counter);
        let view = build(&overview, &[], &f);
        assert_eq!(names(&view), ["Hidratação"], "hidratação é Contador");
        assert_eq!(view.type_label, "Tipo: Contador");
        f.tracking = Some(Tracking::Duration);
        assert_eq!(names(&build(&overview, &[], &f)), ["Sono"]);
        assert_eq!(
            build(&overview, &[], &filter(HabitStatus::Active)).type_label,
            "Tipo: todos"
        );
    }

    #[test]
    fn search_matches_name_or_category_without_case_or_accents() {
        let overview = overview();
        let search = |query: &str| {
            let mut f = filter(HabitStatus::Active);
            f.query = query.to_string();
            names(&build(&overview, &[], &f))
                .into_iter()
                .map(str::to_string)
                .collect::<Vec<_>>()
        };
        assert_eq!(search("medita"), ["Meditação"]);
        assert_eq!(search("MEDITACAO"), ["Meditação"]);
        assert_eq!(
            search("  hidratacao "),
            ["Hidratação"],
            "pela categoria e pelo nome"
        );
        assert_eq!(search("treino"), ["Upper Body"], "pelo nome da categoria");
        assert_eq!(search("body"), ["Upper Body"]);
        assert!(search("xyz").is_empty());
    }

    #[test]
    fn search_only_looks_at_the_current_tab() {
        let overview = overview();
        let mut f = filter(HabitStatus::Active);
        f.query = "corrida".to_string();
        assert!(build(&overview, &[], &f).items.is_empty());
        f.status = HabitStatus::Paused;
        assert_eq!(build(&overview, &[], &f).items.len(), 1);
    }

    #[test]
    fn filters_combine() {
        let overview = overview();
        let mut f = filter(HabitStatus::Active);
        f.category = Some(HabitKind::Sleep);
        f.tracking = Some(Tracking::Duration);
        f.query = "son".to_string();
        assert_eq!(names(&build(&overview, &[], &f)), ["Sono"]);
        f.tracking = Some(Tracking::Checkbox);
        assert!(build(&overview, &[], &f).items.is_empty());
    }

    #[test]
    fn indices_map_to_filters_and_out_of_range_means_all() {
        let f = Filter::from_indices(1, 2, 5, "  oi ");
        assert_eq!(f.status, HabitStatus::Paused);
        assert_eq!(f.category, Some(HabitKind::Workout));
        assert_eq!(f.tracking, Some(Tracking::Quantity));
        assert_eq!(f.query, "oi");

        let all = Filter::from_indices(0, 0, 0, "");
        assert_eq!(all.status, HabitStatus::Active);
        assert_eq!((all.category, all.tracking), (None, None));
        assert_eq!(
            Filter::from_indices(2, 7, 1, "").category,
            Some(HabitKind::Sleep)
        );
        let wild = Filter::from_indices(9, 99, -3, "");
        assert_eq!(wild.status, HabitStatus::Active);
        assert_eq!((wild.category, wild.tracking), (None, None));
    }

    // Listas vazias.

    #[test]
    fn empty_tab_and_empty_search_have_different_texts() {
        let none = HabitsOverview {
            items: Vec::new(),
            kcal_goal: None,
        };
        for (status, text) in [
            (HabitStatus::Active, "Nenhum hábito ativo"),
            (HabitStatus::Paused, "Nenhum hábito pausado"),
            (HabitStatus::Archived, "Nenhum hábito arquivado"),
        ] {
            assert_eq!(build(&none, &[], &filter(status)).empty_text, Some(text));
        }
        let mut f = filter(HabitStatus::Active);
        f.query = "xyz".to_string();
        let view = build(&overview(), &[], &f);
        assert_eq!(view.empty_text, Some("Nenhum hábito encontrado"));
        assert_eq!(view.count_label, "0 hábitos");
        assert_eq!(
            build(&overview(), &[], &filter(HabitStatus::Active)).empty_text,
            None
        );
    }

    // Itens.

    #[test]
    fn active_item_shows_recurrence_badge_and_rate() {
        let view = build(&overview(), &[], &filter(HabitStatus::Active));
        let first = &view.items[0];
        assert_eq!(first.recurrence, "Diário · 07:00");
        assert_eq!(first.badge, "Checkbox");
        assert_eq!(first.rate, "97%");
        assert_eq!(first.rate_caption, "30 dias");
        assert_eq!(first.action, "");
        assert!(!first.archived);
        assert_eq!(first.icon, "cat-generic");
    }

    #[test]
    fn paused_and_archived_items_show_the_date_a_dash_and_the_action() {
        let overview = overview();
        let paused = build(&overview, &[], &filter(HabitStatus::Paused));
        let item = &paused.items[0];
        assert_eq!(item.recurrence, "Pausado desde 12 nov");
        assert_eq!(
            (item.rate.as_str(), item.rate_caption.as_str()),
            ("—", "Treino")
        );
        assert_eq!(item.action, "Retomar");
        assert!(!item.archived);

        let archived = build(&overview, &[], &filter(HabitStatus::Archived));
        let item = &archived.items[0];
        assert_eq!(item.recurrence, "Arquivado em 12 nov");
        assert_eq!(item.rate_caption, "Estudos");
        assert_eq!(item.action, "Restaurar");
        assert!(item.archived);
    }

    #[test]
    fn bars_map_the_last_days_to_three_levels() {
        use HabitDayState::{Done, Missed, Partial, Pending, Skipped, Unscheduled};
        assert_eq!(bar_level(Done), 2);
        assert_eq!(bar_level(Partial), 1);
        for state in [Pending, Missed, Skipped, Unscheduled] {
            assert_eq!(bar_level(state), 0, "{state:?}");
        }

        let mut overview = overview();
        overview.items[0].last_days[13] = Done;
        overview.items[0].last_days[12] = Partial;
        let view = build(&overview, &[], &filter(HabitStatus::Active));
        assert_eq!(view.items[0].bars[13], 2);
        assert_eq!(view.items[0].bars[12], 1);
        assert_eq!(view.items[0].bars[0], 0);
    }

    // Templates.

    fn snapshot(name: &str, kind: HabitKind, subtasks: usize) -> HabitSnapshot {
        let source = habit(1, name, kind, Tracking::Subtasks, HabitStatus::Active);
        let subtasks: Vec<SubtaskSnapshot> = (0..subtasks)
            .map(|i| SubtaskSnapshot {
                name: format!("S{i}"),
                detail: None,
            })
            .collect();
        HabitSnapshot::from_habit(&source, &subtasks)
    }

    fn template(id: i64, description: Option<&str>, habits: Vec<HabitSnapshot>) -> Template {
        Template {
            id: TemplateId(id),
            name: format!("Template {id}"),
            description: description.map(str::to_string),
            snapshot: TemplateSnapshot::new(habits),
            builtin: false,
            created_at: d(11, 1).and_hms_opt(8, 0, 0).expect("hora válida"),
        }
    }

    #[test]
    fn template_cards_show_up_to_three_distinct_categories_and_a_subtitle() {
        let many = template(
            1,
            None,
            vec![
                snapshot("A", HabitKind::Workout, 3),
                snapshot("B", HabitKind::Workout, 2),
                snapshot("C", HabitKind::Water, 0),
                snapshot("D", HabitKind::Reading, 0),
                snapshot("E", HabitKind::Sleep, 0),
            ],
        );
        let described = template(2, Some("Água, meditação e leitura"), Vec::new());
        let view = build(
            &overview(),
            &[many, described],
            &filter(HabitStatus::Active),
        );
        assert_eq!(view.templates.len(), 2);
        assert_eq!(view.templates[0].id, 1);
        assert_eq!(
            view.templates[0].categories,
            [HabitKind::Workout, HabitKind::Water, HabitKind::Reading]
        );
        assert_eq!(view.templates[0].subtitle, "5 hábitos · 5 subtarefas");
        assert_eq!(view.templates[1].subtitle, "Água, meditação e leitura");
    }

    #[test]
    fn fold_drops_accents_and_case() {
        assert_eq!(fold("Hidratação"), "hidratacao");
        assert_eq!(fold("ÁÉÍÓÚ ãõ ç"), "aeiou ao c");
    }
}
