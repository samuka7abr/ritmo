//! Alimentação. Spec: docs/telas/alimentacao.md. Sessão S3.
//!
//! A tela só existe para hoje (data do relógio do app). Lê tudo de uma vez pelo caso de uso
//! `nutrition_overview` e preenche o `AlimentacaoState`; o `refresh` que a navegação já faz roda
//! quando a tela volta a ficar visível (por exemplo, ao fechar o sheet de refeição). Regra
//! central: nutriente não informado é ausência, nunca 0 (nem em total, nem em barra, nem em chip).
//! Números pt-BR; com `unit.energy = kJ` a energia é convertida só na exibição (o banco guarda
//! kcal).
//!
//! PROVISÓRIO (decisões sem doc; ver "Divergências / Em aberto" de docs/telas/alimentacao.md):
//! - A1: `Editar metas` fica oculto (não há tela de edição de metas de nutrientes).
//! - A2: `Refeições` mostra só a contagem do dia (`3`), sem `de 4 planejadas`.
//! - A3: nota de cobertura `Informadas em 2 de 3 refeições. Fora deste total: Lanche.` (domínio).
//! - A4: refeição sem kcal mostra `—`; dia sem kcal informada: centro do anel e `Restam` em `—`
//!   e anel vazio.
//! - A5: o donut usa os macros informados sobre a soma deles; macro ausente é `—` na legenda;
//!   sem macro (ou soma 0) o card some.
//! - A6: acima da meta, `Restam` é `0 kcal` e o anel fica cheio.
//! - A7: o botão de data só exibe `Hoje, <d> <mês>`; as linhas do Histórico não têm ação.
//! - A8: Histórico = os dias dos 7 anteriores a hoje que têm refeição, mais recente primeiro;
//!   resumo com até dois entre P, C, G e F informados no dia (nessa ordem de prioridade).
//! - A9: `+ Adicionar` da salva usa a hora atual, sem snackbar; o botão tem 44 de altura.
//! - A10: subtítulo da salva `420 kcal · 3 nutrientes` (N = nutrientes além de kcal).
//! - A11: Últimos 7 dias = 7 dias terminando hoje; dia sem kcal informada fica sem barra; a média
//!   só conta os dias fechados (sem hoje) com kcal informada.
//! - A12: `Nutrientes registrados` mostra só proteínas, carboidratos, gorduras e fibras (as que
//!   têm cor no design; sódio e açúcar não aparecem na tela); sem meta do nutriente, só o valor
//!   (`98 g`), sem `/ meta` e sem barra; sem nenhum dos quatro informado o card some.
//! - A13: sem refeição salva, a seção `Refeições salvas` some; sem refeição hoje, só a linha
//!   `Adicionar refeição`.
//! - A14: sem meta de kcal, o centro do anel traz só a unidade, `Restam` é `—`, o anel fica
//!   vazio e não há linha de meta no gráfico.
//! - A15: sem nenhum dia anterior com refeição, o card `Histórico` some.
//! - A16: os chips de nutriente quebram em linhas de três (dois em tela estreita).
//! - A17: hoje, mesmo acima da meta, é tracejada na cor de gorduras (a regra das duas
//!   convenções juntas).
//! - A18: a descrição de uma linha do cartão vem de `meal.description` (só o seed a preenche);
//!   sem descrição, a linha não aparece.

use chrono::{Datelike, NaiveDate, NaiveTime, Timelike};
use ritmo_app::AppError;
use ritmo_app::usecases::nutrition::{self, NutritionDay, NutritionOverview};
use ritmo_app::usecases::settings::load_settings;
use ritmo_domain::habit::HabitKind;
use ritmo_domain::ids::SavedMealId;
use ritmo_domain::nutrition::{
    HistoryDay, KcalWeek, MacroDistribution, Meal, Nutrient, NutrientAmounts, coverage_note_text,
    kcal_ring, percent_of_goal, saved_meal_summary,
};
use ritmo_domain::units::{EnergyUnit, kcal_to_kj};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::ctx::UiCtx;
use crate::format;
use crate::nav::FormMode;
use crate::{
    AlimentacaoChip, AlimentacaoDay, AlimentacaoHistory, AlimentacaoMacro, AlimentacaoMeal,
    AlimentacaoNutrient, AlimentacaoSaved, AlimentacaoShare, AlimentacaoState,
};

const LOAD_ERROR: &str = "Não foi possível carregar a alimentação.";
const ACTION_ERROR: &str = "Não foi possível adicionar a refeição. Tente de novo.";
/// Valor que falta (A4): nutriente ou kcal não informado nunca vira zero.
const DASH: &str = "—";

/// Nutriente com cor própria na tela: textos e a cor (pelo `Theme`, no `.slint`).
struct MacroInfo {
    nutrient: Nutrient,
    kind: AlimentacaoMacro,
    /// Linha de `Nutrientes registrados` e legenda do donut.
    name: &'static str,
    /// Chip da refeição.
    chip: &'static str,
    /// Resumo do Histórico.
    initial: &'static str,
}

/// Na ordem de exibição e de prioridade do resumo do Histórico (P, C, G, F).
const MACROS: [MacroInfo; 4] = [
    MacroInfo {
        nutrient: Nutrient::Protein,
        kind: AlimentacaoMacro::Protein,
        name: "Proteínas",
        chip: "Prot",
        initial: "P",
    },
    MacroInfo {
        nutrient: Nutrient::Carbs,
        kind: AlimentacaoMacro::Carbs,
        name: "Carboidratos",
        chip: "Carb",
        initial: "C",
    },
    MacroInfo {
        nutrient: Nutrient::Fat,
        kind: AlimentacaoMacro::Fat,
        name: "Gorduras",
        chip: "Gord",
        initial: "G",
    },
    MacroInfo {
        nutrient: Nutrient::Fiber,
        kind: AlimentacaoMacro::Fiber,
        name: "Fibras",
        chip: "Fibras",
        initial: "F",
    },
];

fn macro_info(nutrient: Nutrient) -> Option<&'static MacroInfo> {
    MACROS.iter().find(|info| info.nutrient == nutrient)
}

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let c = ctx.clone();
    ui.global::<AlimentacaoState>().on_add_saved(move |id| {
        add_saved(&c, id);
    });
}

/// A tela ficou visível (entrou, voltou a ela ou o sheet fechou): relê o dia.
pub fn refresh(ctx: &UiCtx) {
    ctx.with_ui(|ui| {
        let state = ui.global::<AlimentacaoState>();
        let today = ctx.today();
        let unit = load_settings(&ctx.app)
            .map(|settings| settings.energy_unit)
            .unwrap_or_default();
        match nutrition::nutrition_overview(&ctx.app, today) {
            Ok(overview) => {
                apply(&state, build_view(&overview, today, unit));
                state.set_error(SharedString::new());
            }
            Err(_) => {
                apply(&state, empty_view(today, unit));
                state.set_error(LOAD_ERROR.into());
            }
        }
    });
}

/// `+ Adicionar` da refeição salva (A9): copia nome e nutrientes para hoje, com a hora atual, e
/// recarrega. Sem o hábito de alimentação, abre a criação dele (decisão D4).
fn add_saved(ctx: &UiCtx, id: i32) {
    let saved = SavedMealId(i64::from(id));
    match nutrition::use_saved_meal(&ctx.app, saved, ctx.today()) {
        Ok(_) => refresh(ctx),
        Err(AppError::MissingHabit(HabitKind::Food)) => {
            ctx.navigate(|n| n.open_form(FormMode::Create("food".to_owned())));
        }
        Err(_) => {
            ctx.with_ui(|ui| {
                ui.global::<AlimentacaoState>()
                    .set_error(ACTION_ERROR.into());
            });
        }
    }
}

/// Tudo que a tela mostra, já formatado.
#[derive(Debug, Clone)]
struct View {
    date_label: String,
    kcal_total: String,
    kcal_goal_text: String,
    kcal_fraction: f32,
    kcal_label: String,
    remaining: String,
    meals_count: String,
    nutrients: Vec<AlimentacaoNutrient>,
    shares: Vec<AlimentacaoShare>,
    distribution_visible: bool,
    distribution_label: String,
    meals: Vec<AlimentacaoMeal>,
    saved: Vec<AlimentacaoSaved>,
    average_label: String,
    days: Vec<AlimentacaoDay>,
    goal_visible: bool,
    goal_fraction: f32,
    goal_label: String,
    chart_label: String,
    history: Vec<AlimentacaoHistory>,
}

fn build_view(overview: &NutritionOverview, today: NaiveDate, unit: EnergyUnit) -> View {
    let day = &overview.day;
    let calories = calories(day, unit);
    let distribution = day.macros.as_ref().map(shares);
    let (shares, distribution_label) = distribution.unwrap_or_default();
    let goal = day.kcal_goals;
    View {
        date_label: format!("Hoje, {}", format::short_date(today)),
        kcal_total: calories.total,
        kcal_goal_text: calories.goal_text,
        kcal_fraction: calories.fraction,
        kcal_label: calories.label,
        remaining: calories.remaining,
        meals_count: day.summary.meals_in_day.to_string(),
        nutrients: MACROS
            .iter()
            .filter_map(|info| nutrient_row(info, day))
            .collect(),
        distribution_visible: !shares.is_empty(),
        shares,
        distribution_label,
        meals: day
            .meals
            .iter()
            .map(|meal| meal_card(meal, overview.descriptions.get(&meal.id), unit))
            .collect(),
        saved: overview
            .saved
            .iter()
            .map(|saved| AlimentacaoSaved {
                id: i32::try_from(saved.id.0).unwrap_or(0),
                name: saved.name.as_str().into(),
                subtitle: saved_subtitle(&saved.nutrients, unit).into(),
            })
            .collect(),
        average_label: average_label(&overview.week, unit),
        days: week_days(&overview.week, unit),
        goal_visible: goal.is_some(),
        goal_fraction: overview.week.goal_fraction as f32,
        goal_label: goal.map_or_else(String::new, |goal| {
            format!("meta {}", energy_number(goal.ideal(), unit))
        }),
        chart_label: chart_label(day, unit),
        history: overview
            .history
            .iter()
            .map(|row| history_row(row, unit))
            .collect(),
    }
}

/// Estado sem dados (falha ao ler): nada de zeros inventados, só travessões e listas vazias.
fn empty_view(today: NaiveDate, unit: EnergyUnit) -> View {
    View {
        date_label: format!("Hoje, {}", format::short_date(today)),
        kcal_total: DASH.to_owned(),
        kcal_goal_text: unit.as_str().to_owned(),
        kcal_fraction: 0.0,
        kcal_label: NO_KCAL_LABEL.to_owned(),
        remaining: DASH.to_owned(),
        meals_count: "0".to_owned(),
        nutrients: Vec::new(),
        shares: Vec::new(),
        distribution_visible: false,
        distribution_label: String::new(),
        meals: Vec::new(),
        saved: Vec::new(),
        average_label: format!("Média {DASH}"),
        days: Vec::new(),
        goal_visible: false,
        goal_fraction: 0.0,
        goal_label: String::new(),
        chart_label: "Barras de calorias dos últimos 7 dias".to_owned(),
        history: Vec::new(),
    }
}

fn apply(state: &AlimentacaoState<'_>, view: View) {
    state.set_date_label(view.date_label.into());
    state.set_kcal_total(view.kcal_total.into());
    state.set_kcal_goal_text(view.kcal_goal_text.into());
    state.set_kcal_fraction(view.kcal_fraction);
    state.set_kcal_label(view.kcal_label.into());
    state.set_remaining(view.remaining.into());
    state.set_meals_count(view.meals_count.into());
    state.set_nutrients(ModelRc::new(VecModel::from(view.nutrients)));
    state.set_distribution_visible(view.distribution_visible);
    state.set_shares(ModelRc::new(VecModel::from(view.shares)));
    state.set_distribution_label(view.distribution_label.into());
    state.set_meals(ModelRc::new(VecModel::from(view.meals)));
    state.set_saved(ModelRc::new(VecModel::from(view.saved)));
    state.set_average_label(view.average_label.into());
    state.set_days(ModelRc::new(VecModel::from(view.days)));
    state.set_goal_visible(view.goal_visible);
    state.set_goal_fraction(view.goal_fraction);
    state.set_goal_label(view.goal_label.into());
    state.set_chart_label(view.chart_label.into());
    state.set_history(ModelRc::new(VecModel::from(view.history)));
}

// ---------- Energia e números ----------

/// kcal na unidade de exibição (o banco guarda kcal).
fn energy_value(kcal: f64, unit: EnergyUnit) -> f64 {
    match unit {
        EnergyUnit::Kcal => kcal,
        EnergyUnit::Kj => kcal_to_kj(kcal),
    }
}

/// Inteiro com ponto de milhar na unidade escolhida: `1.480`, ou `6.192` em kJ.
fn energy_number(kcal: f64, unit: EnergyUnit) -> String {
    format::thousands(energy_value(kcal, unit).round() as i64)
}

/// `2.236 kcal` ou `9.355 kJ`.
fn energy_text(kcal: f64, unit: EnergyUnit) -> String {
    format!("{} {}", energy_number(kcal, unit), unit.as_str())
}

/// Gramas sem zeros à direita: `26`, `5,5`, `1.234`.
fn grams(value: f64) -> String {
    let text = format::decimal(value, 1);
    match text.strip_suffix(",0") {
        Some(whole) => whole.to_owned(),
        None => text,
    }
}

fn clock_label(time: NaiveTime) -> String {
    format!("{:02}:{:02}", time.hour(), time.minute())
}

// ---------- Card de calorias ----------

const NO_KCAL_LABEL: &str = "Nenhuma caloria informada hoje";

struct Calories {
    total: String,
    goal_text: String,
    fraction: f32,
    label: String,
    remaining: String,
}

fn calories(day: &NutritionDay, unit: EnergyUnit) -> Calories {
    let total = day.summary.total(Nutrient::Kcal);
    let goal = day.kcal_goals;
    let ring = kcal_ring(total, goal);
    let unit_text = unit.as_str();
    Calories {
        total: total.map_or_else(|| DASH.to_owned(), |kcal| energy_number(kcal, unit)),
        goal_text: goal.map_or_else(
            || unit_text.to_owned(),
            |goal| format!("de {} {unit_text}", energy_number(goal.ideal(), unit)),
        ),
        fraction: ring.fraction as f32,
        label: match (total, goal) {
            (Some(total), Some(goal)) => format!(
                "{} de {} {unit_text} consumidas",
                energy_number(total, unit),
                energy_number(goal.ideal(), unit)
            ),
            (Some(total), None) => format!("{} consumidas", energy_text(total, unit)),
            (None, Some(_) | None) => NO_KCAL_LABEL.to_owned(),
        },
        remaining: ring
            .remaining
            .map_or_else(|| DASH.to_owned(), |kcal| energy_text(kcal, unit)),
    }
}

// ---------- Nutrientes registrados e distribuição ----------

/// Linha de um nutriente com valor no dia; `None` se nenhuma refeição o informou (A12).
fn nutrient_row(info: &MacroInfo, day: &NutritionDay) -> Option<AlimentacaoNutrient> {
    let nutrient_day = day.summary.nutrient(info.nutrient)?;
    let total = nutrient_day.total;
    let goal = day.goals.target(info.nutrient);
    let note = nutrient_day.coverage_note().map(|note| {
        let names: Vec<&str> = nutrient_day
            .omitted_meals
            .iter()
            .filter_map(|id| day.meals.iter().find(|meal| meal.id == *id))
            .map(|meal| meal.name.as_str())
            .collect();
        coverage_note_text(note, &names)
    });
    Some(AlimentacaoNutrient {
        kind: info.kind,
        name: info.name.into(),
        value: format!("{} g", grams(total)).into(),
        goal: goal
            .map(|goal| format!("/ {} g", grams(goal)))
            .unwrap_or_default()
            .into(),
        has_goal: goal.is_some(),
        fraction: goal
            .and_then(|goal| percent_of_goal(total, goal))
            .map_or(0.0, |percent| (percent / 100.0).clamp(0.0, 1.0) as f32),
        note: note.unwrap_or_default().into(),
    })
}

/// Fatias do donut (proteínas, carboidratos, gorduras) e o texto de acessibilidade. Macro
/// ausente fica sem fatia e com `—` na legenda (A5).
fn shares(distribution: &MacroDistribution) -> (Vec<AlimentacaoShare>, String) {
    let parts = [
        (Nutrient::Protein, distribution.protein),
        (Nutrient::Carbs, distribution.carbs),
        (Nutrient::Fat, distribution.fat),
    ];
    let mut start = 0.0_f64;
    let mut shares = Vec::new();
    let mut spoken = Vec::new();
    for (nutrient, part) in parts {
        let Some(info) = macro_info(nutrient) else {
            continue;
        };
        let (percent, share) = match part {
            Some(part) => (
                format!("{}%", (part.share * 100.0).round() as i64),
                part.share,
            ),
            None => (DASH.to_owned(), 0.0),
        };
        spoken.push(match part {
            Some(_) => format!("{} {percent}", info.name.to_lowercase()),
            None => format!("{} sem registro", info.name.to_lowercase()),
        });
        shares.push(AlimentacaoShare {
            kind: info.kind,
            name: info.name.into(),
            percent: percent.into(),
            start: start as f32,
            share: share as f32,
        });
        start += share;
    }
    (
        shares,
        format!("Distribuição calórica: {}", spoken.join(", ")),
    )
}

// ---------- Refeições ----------

fn meal_card(meal: &Meal, description: Option<&String>, unit: EnergyUnit) -> AlimentacaoMeal {
    let time = clock_label(meal.time);
    let (kcal, kcal_unit) = match meal.nutrients.get(Nutrient::Kcal) {
        Some(kcal) => (energy_number(kcal, unit), unit.as_str()),
        None => (DASH.to_owned(), ""),
    };
    let chips: Vec<AlimentacaoChip> = MACROS
        .iter()
        .filter_map(|info| {
            meal.nutrients
                .get(info.nutrient)
                .map(|amount| AlimentacaoChip {
                    kind: info.kind,
                    label: format!("{} {} g", info.chip, grams(amount)).into(),
                })
        })
        .collect();
    let spoken_kcal = match meal.nutrients.get(Nutrient::Kcal) {
        Some(kcal) => energy_text(kcal, unit),
        None => "calorias não informadas".to_owned(),
    };
    let mut label = format!("{}, {time}, {spoken_kcal}", meal.name);
    for chip in &chips {
        label.push_str(", ");
        label.push_str(chip.label.as_str());
    }
    AlimentacaoMeal {
        id: i32::try_from(meal.id.0).unwrap_or(0),
        time: time.into(),
        name: meal.name.as_str().into(),
        description: description.map_or("", String::as_str).into(),
        kcal: kcal.into(),
        kcal_unit: kcal_unit.into(),
        chips: ModelRc::new(VecModel::from(chips)),
        label: label.into(),
    }
}

/// Subtítulo da refeição salva (A10): `420 kcal · 3 nutrientes`, `420 kcal · 1 nutriente`,
/// `420 kcal` ou, sem kcal, `2 nutrientes`.
fn saved_subtitle(nutrients: &NutrientAmounts, unit: EnergyUnit) -> String {
    let summary = saved_meal_summary(nutrients);
    let others = match summary.other_nutrients {
        0 => None,
        1 => Some("1 nutriente".to_owned()),
        count => Some(format!("{count} nutrientes")),
    };
    match (summary.kcal, others) {
        (Some(kcal), Some(others)) => format!("{} · {others}", energy_text(kcal, unit)),
        (Some(kcal), None) => energy_text(kcal, unit),
        (None, Some(others)) => others,
        (None, None) => String::new(),
    }
}

// ---------- Últimos 7 dias e Histórico ----------

fn average_label(week: &KcalWeek, unit: EnergyUnit) -> String {
    match week.average {
        Some(kcal) => format!("Média {}", energy_text(kcal, unit)),
        None => format!("Média {DASH}"),
    }
}

fn week_days(week: &KcalWeek, unit: EnergyUnit) -> Vec<AlimentacaoDay> {
    week.days
        .iter()
        .map(|day| {
            let weekday = format::weekday_name(day.date.weekday());
            let mut description = format!(
                "{weekday}, {}, {}",
                format::short_date(day.date),
                day.kcal.map_or_else(
                    || "calorias não informadas".to_owned(),
                    |kcal| energy_text(kcal, unit)
                )
            );
            if day.is_today {
                description.push_str(", em andamento");
            }
            if day.above_goal {
                description.push_str(", acima da meta");
            }
            AlimentacaoDay {
                label: format::weekday_initial(day.date.weekday())
                    .to_string()
                    .into(),
                fraction: day.fraction as f32,
                has_data: day.kcal.is_some(),
                above_goal: day.above_goal,
                today: day.is_today,
                description: description.into(),
            }
        })
        .collect()
}

fn chart_label(day: &NutritionDay, unit: EnergyUnit) -> String {
    match day.kcal_goals {
        Some(goal) => format!(
            "Barras de calorias dos últimos 7 dias com linha de meta em {} {}",
            energy_number(goal.ideal(), unit),
            unit.as_str()
        ),
        None => "Barras de calorias dos últimos 7 dias".to_owned(),
    }
}

/// `Domingo, 29 nov` · `4 refeições · P 138 g · C 240 g` · `2.110 kcal` (A8).
fn history_row(row: &HistoryDay, unit: EnergyUnit) -> AlimentacaoHistory {
    let mut summary = match row.meals {
        1 => "1 refeição".to_owned(),
        count => format!("{count} refeições"),
    };
    for (nutrient, total) in &row.highlights {
        if let Some(info) = macro_info(*nutrient) {
            summary.push_str(&format!(" · {} {} g", info.initial, grams(*total)));
        }
    }
    AlimentacaoHistory {
        date: format!(
            "{}, {}",
            format::weekday_name(row.date.weekday()),
            format::short_date(row.date)
        )
        .into(),
        summary: summary.into(),
        total: row
            .kcal
            .map_or_else(|| DASH.to_owned(), |kcal| energy_text(kcal, unit))
            .into(),
    }
}

#[cfg(test)]
mod tests {
    use ritmo_app::testing::{TestEnv, date, food_habit, test_env, time};
    use ritmo_app::usecases::habits::create_habit;
    use ritmo_app::usecases::nutrition::{
        MealInput, add_meal, save_reusable_meal, set_nutrition_goal,
    };
    use slint::Model;

    use super::*;

    fn amounts(pairs: &[(Nutrient, f64)]) -> NutrientAmounts {
        NutrientAmounts::from_pairs(pairs).expect("valores válidos")
    }

    fn env_with_food() -> TestEnv {
        let env = test_env();
        create_habit(&env.app, food_habit()).expect("cria o hábito de alimentação");
        set_nutrition_goal(&env.app, Nutrient::Kcal, Some(2400.0)).expect("meta de kcal");
        env
    }

    fn goals(env: &TestEnv) {
        for (nutrient, target) in [
            (Nutrient::Protein, 160.0),
            (Nutrient::Carbs, 270.0),
            (Nutrient::Fat, 75.0),
            (Nutrient::Fiber, 30.0),
        ] {
            set_nutrition_goal(&env.app, nutrient, Some(target)).expect("meta");
        }
    }

    fn add(env: &TestEnv, day: NaiveDate, name: &str, at: NaiveTime, pairs: &[(Nutrient, f64)]) {
        add_meal(&env.app, day, MealInput::new(name, at, amounts(pairs))).expect("grava");
    }

    /// As refeições de hoje do seed (§7). O lanche não tem fibras.
    fn add_seed_day(env: &TestEnv) {
        use Nutrient::{Carbs, Fat, Fiber, Kcal, Protein};
        let today = env.app.today();
        add(
            env,
            today,
            "Café da manhã",
            time(7, 40),
            &[
                (Kcal, 420.0),
                (Protein, 26.0),
                (Carbs, 38.0),
                (Fat, 18.0),
                (Fiber, 5.0),
            ],
        );
        add(
            env,
            today,
            "Almoço",
            time(12, 30),
            &[
                (Kcal, 720.0),
                (Protein, 52.0),
                (Carbs, 88.0),
                (Fat, 16.0),
                (Fiber, 13.0),
            ],
        );
        add(
            env,
            today,
            "Lanche",
            time(16, 0),
            &[(Kcal, 340.0), (Protein, 20.0), (Carbs, 39.0), (Fat, 10.0)],
        );
    }

    fn view_of(env: &TestEnv, unit: EnergyUnit) -> View {
        let today = env.app.today();
        let overview = nutrition::nutrition_overview(&env.app, today).expect("lê");
        build_view(&overview, today, unit)
    }

    fn texts(items: &[SharedString]) -> Vec<&str> {
        items.iter().map(SharedString::as_str).collect()
    }

    fn chip_labels(meal: &AlimentacaoMeal) -> Vec<String> {
        meal.chips
            .iter()
            .map(|chip| chip.label.to_string())
            .collect()
    }

    // Números.

    #[test]
    fn energy_reads_with_thousands_and_converts_to_kj_only_for_display() {
        use EnergyUnit::{Kcal, Kj};
        assert_eq!(energy_number(1480.0, Kcal), "1.480");
        assert_eq!(energy_number(920.4, Kcal), "920");
        assert_eq!(energy_text(2236.0, Kcal), "2.236 kcal");
        assert_eq!(energy_number(1480.0, Kj), "6.192");
        assert_eq!(energy_number(2400.0, Kj), "10.042");
        assert_eq!(energy_text(1480.0, Kj), "6.192 kJ");
    }

    #[test]
    fn grams_drop_a_trailing_zero_decimal() {
        assert_eq!(grams(26.0), "26");
        assert_eq!(grams(0.0), "0");
        assert_eq!(grams(5.5), "5,5");
        assert_eq!(grams(1234.0), "1.234");
        assert_eq!(grams(12.04), "12");
    }

    #[test]
    fn saved_subtitle_counts_nutrients_beyond_kcal() {
        use Nutrient::{Carbs, Fat, Fiber, Kcal, Protein};
        let kcal = EnergyUnit::Kcal;
        let full = amounts(&[(Kcal, 420.0), (Protein, 26.0), (Carbs, 38.0), (Fat, 18.0)]);
        assert_eq!(saved_subtitle(&full, kcal), "420 kcal · 3 nutrientes");
        let one = amounts(&[(Kcal, 380.0), (Protein, 35.0)]);
        assert_eq!(saved_subtitle(&one, kcal), "380 kcal · 1 nutriente");
        let only_kcal = amounts(&[(Kcal, 640.0)]);
        assert_eq!(saved_subtitle(&only_kcal, kcal), "640 kcal");
        let no_kcal = amounts(&[(Protein, 35.0), (Fiber, 0.0)]);
        assert_eq!(saved_subtitle(&no_kcal, kcal), "2 nutrientes");
        assert_eq!(saved_subtitle(&NutrientAmounts::new(), kcal), "");
        assert_eq!(
            saved_subtitle(&full, EnergyUnit::Kj),
            "1.757 kJ · 3 nutrientes"
        );
    }

    // Card de calorias.

    #[test]
    fn the_seed_day_fills_the_calorie_card() {
        let env = env_with_food();
        add_seed_day(&env);
        let view = view_of(&env, EnergyUnit::Kcal);
        assert_eq!(view.date_label, "Hoje, 30 nov");
        assert_eq!(view.kcal_total, "1.480");
        assert_eq!(view.kcal_goal_text, "de 2.400 kcal");
        assert_eq!(view.kcal_label, "1.480 de 2.400 kcal consumidas");
        assert_eq!(view.remaining, "920 kcal");
        assert!((view.kcal_fraction - 1480.0 / 2400.0).abs() < 1e-6);
        assert_eq!(view.meals_count, "3", "só a contagem do dia (A2)");
    }

    #[test]
    fn above_the_goal_nothing_remains_and_the_ring_is_full() {
        let env = env_with_food();
        add(
            &env,
            env.app.today(),
            "Banquete",
            time(20, 0),
            &[(Nutrient::Kcal, 2980.0)],
        );
        let view = view_of(&env, EnergyUnit::Kcal);
        assert_eq!(view.kcal_total, "2.980");
        assert_eq!(view.remaining, "0 kcal");
        assert_eq!(view.kcal_fraction, 1.0);
    }

    #[test]
    fn a_day_without_any_kcal_shows_dashes_and_an_empty_ring() {
        let env = env_with_food();
        add(
            &env,
            env.app.today(),
            "Água de coco",
            time(9, 0),
            &[(Nutrient::Fiber, 1.0)],
        );
        let view = view_of(&env, EnergyUnit::Kcal);
        assert_eq!(view.kcal_total, "—");
        assert_eq!(view.remaining, "—");
        assert_eq!(view.kcal_fraction, 0.0);
        assert_eq!(view.kcal_goal_text, "de 2.400 kcal");
        assert_eq!(view.kcal_label, "Nenhuma caloria informada hoje");
    }

    #[test]
    fn typed_zero_kcal_is_informed_and_the_whole_goal_remains() {
        let env = env_with_food();
        add(
            &env,
            env.app.today(),
            "Café preto",
            time(8, 0),
            &[(Nutrient::Kcal, 0.0)],
        );
        let view = view_of(&env, EnergyUnit::Kcal);
        assert_eq!(view.kcal_total, "0");
        assert_eq!(view.remaining, "2.400 kcal");
        assert_eq!(view.meals[0].kcal.as_str(), "0");
        assert_eq!(view.meals[0].kcal_unit.as_str(), "kcal");
    }

    #[test]
    fn without_a_kcal_goal_the_ring_only_shows_the_unit() {
        let env = test_env();
        create_habit(&env.app, food_habit()).expect("cria");
        add(
            &env,
            env.app.today(),
            "Almoço",
            time(12, 0),
            &[(Nutrient::Kcal, 700.0)],
        );
        let view = view_of(&env, EnergyUnit::Kcal);
        assert_eq!(view.kcal_total, "700");
        assert_eq!(view.kcal_goal_text, "kcal");
        assert_eq!(view.remaining, "—");
        assert_eq!(view.kcal_fraction, 0.0);
        assert!(!view.goal_visible);
        assert_eq!(view.chart_label, "Barras de calorias dos últimos 7 dias");
    }

    #[test]
    fn kj_converts_the_whole_calorie_card_for_display() {
        let env = env_with_food();
        add_seed_day(&env);
        let view = view_of(&env, EnergyUnit::Kj);
        assert_eq!(view.kcal_total, "6.192");
        assert_eq!(view.kcal_goal_text, "de 10.042 kJ");
        assert_eq!(view.remaining, "3.849 kJ");
        assert_eq!(view.goal_label, "meta 10.042");
        assert_eq!(view.meals[0].kcal.as_str(), "1.757");
        assert_eq!(view.meals[0].kcal_unit.as_str(), "kJ");
    }

    // Nutrientes registrados.

    #[test]
    fn nutrient_rows_show_value_goal_bar_and_the_coverage_note() {
        let env = env_with_food();
        goals(&env);
        add_seed_day(&env);
        let view = view_of(&env, EnergyUnit::Kcal);
        let names: Vec<&str> = view.nutrients.iter().map(|row| row.name.as_str()).collect();
        assert_eq!(names, ["Proteínas", "Carboidratos", "Gorduras", "Fibras"]);
        let protein = &view.nutrients[0];
        assert_eq!(protein.value.as_str(), "98 g");
        assert_eq!(protein.goal.as_str(), "/ 160 g");
        assert!(protein.has_goal);
        assert!((protein.fraction - 98.0 / 160.0).abs() < 1e-6);
        assert_eq!(protein.note.as_str(), "");
        let fiber = &view.nutrients[3];
        assert_eq!(fiber.value.as_str(), "18 g");
        assert_eq!(
            fiber.note.as_str(),
            "Informadas em 2 de 3 refeições. Fora deste total: Lanche."
        );
    }

    #[test]
    fn a_nutrient_nobody_informed_has_no_row_and_never_shows_as_zero() {
        let env = env_with_food();
        goals(&env);
        add(
            &env,
            env.app.today(),
            "Lanche",
            time(16, 0),
            &[
                (Nutrient::Kcal, 300.0),
                (Nutrient::Protein, 20.0),
                (Nutrient::Sodium, 400.0),
            ],
        );
        let view = view_of(&env, EnergyUnit::Kcal);
        let names: Vec<&str> = view.nutrients.iter().map(|row| row.name.as_str()).collect();
        assert_eq!(names, ["Proteínas"], "sódio fica fora da tela (A12)");
    }

    #[test]
    fn typed_zero_fiber_is_a_row_with_zero_grams() {
        let env = env_with_food();
        goals(&env);
        add(
            &env,
            env.app.today(),
            "Lanche",
            time(16, 0),
            &[(Nutrient::Fiber, 0.0)],
        );
        let view = view_of(&env, EnergyUnit::Kcal);
        assert_eq!(view.nutrients.len(), 1);
        assert_eq!(view.nutrients[0].value.as_str(), "0 g");
        assert_eq!(view.nutrients[0].fraction, 0.0);
    }

    #[test]
    fn without_a_nutrient_goal_the_row_has_only_the_value() {
        let env = env_with_food();
        add(
            &env,
            env.app.today(),
            "Almoço",
            time(12, 0),
            &[(Nutrient::Protein, 52.0)],
        );
        let view = view_of(&env, EnergyUnit::Kcal);
        let row = &view.nutrients[0];
        assert_eq!(row.value.as_str(), "52 g");
        assert_eq!(row.goal.as_str(), "");
        assert!(!row.has_goal);
    }

    #[test]
    fn a_day_with_no_meals_has_no_nutrient_rows_no_donut_and_a_dash() {
        let env = env_with_food();
        let view = view_of(&env, EnergyUnit::Kcal);
        assert!(view.nutrients.is_empty());
        assert!(!view.distribution_visible);
        assert!(view.meals.is_empty());
        assert_eq!(view.meals_count, "0");
        assert_eq!(view.kcal_total, "—");
    }

    // Distribuição.

    #[test]
    fn the_donut_shows_the_share_of_each_macro_over_the_derived_kcal() {
        let env = env_with_food();
        add_seed_day(&env);
        let view = view_of(&env, EnergyUnit::Kcal);
        assert!(view.distribution_visible);
        let percents: Vec<&str> = view.shares.iter().map(|s| s.percent.as_str()).collect();
        assert_eq!(percents, ["27%", "46%", "27%"]);
        let starts: Vec<f32> = view.shares.iter().map(|s| s.start).collect();
        assert_eq!(starts[0], 0.0);
        assert!((starts[1] - 392.0 / 1448.0).abs() < 1e-5);
        assert!((starts[2] - 1052.0 / 1448.0).abs() < 1e-5);
        assert_eq!(
            view.distribution_label,
            "Distribuição calórica: proteínas 27%, carboidratos 46%, gorduras 27%"
        );
    }

    #[test]
    fn an_absent_macro_is_a_dash_in_the_legend_and_not_a_slice() {
        let env = env_with_food();
        add(
            &env,
            env.app.today(),
            "Almoço",
            time(12, 0),
            &[(Nutrient::Protein, 100.0), (Nutrient::Carbs, 100.0)],
        );
        let view = view_of(&env, EnergyUnit::Kcal);
        let percents: Vec<&str> = view.shares.iter().map(|s| s.percent.as_str()).collect();
        assert_eq!(percents, ["50%", "50%", "—"]);
        assert_eq!(view.shares[2].share, 0.0);
        assert!(view.distribution_label.ends_with("gorduras sem registro"));
    }

    #[test]
    fn the_donut_is_hidden_without_macros_or_when_they_sum_to_zero() {
        let env = env_with_food();
        add(
            &env,
            env.app.today(),
            "Almoço",
            time(12, 0),
            &[(Nutrient::Kcal, 700.0)],
        );
        assert!(!view_of(&env, EnergyUnit::Kcal).distribution_visible);
        add(
            &env,
            env.app.today(),
            "Água",
            time(13, 0),
            &[(Nutrient::Protein, 0.0)],
        );
        assert!(!view_of(&env, EnergyUnit::Kcal).distribution_visible);
    }

    // Refeições.

    #[test]
    fn meal_cards_show_time_name_kcal_and_only_the_informed_chips() {
        let env = env_with_food();
        add_seed_day(&env);
        let view = view_of(&env, EnergyUnit::Kcal);
        let names: Vec<&str> = view.meals.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(names, ["Café da manhã", "Almoço", "Lanche"]);
        let first = &view.meals[0];
        assert_eq!(first.time.as_str(), "07:40");
        assert_eq!(first.kcal.as_str(), "420");
        assert_eq!(first.kcal_unit.as_str(), "kcal");
        assert_eq!(
            chip_labels(first),
            ["Prot 26 g", "Carb 38 g", "Gord 18 g", "Fibras 5 g"]
        );
        assert_eq!(
            chip_labels(&view.meals[2]),
            ["Prot 20 g", "Carb 39 g", "Gord 10 g"],
            "o lanche não tem chip de fibras"
        );
        assert_eq!(
            first.label.as_str(),
            "Café da manhã, 07:40, 420 kcal, Prot 26 g, Carb 38 g, Gord 18 g, Fibras 5 g"
        );
    }

    #[test]
    fn a_meal_without_kcal_shows_a_dash_and_a_typed_zero_chip_shows_zero() {
        let env = env_with_food();
        add(
            &env,
            env.app.today(),
            "Fruta",
            time(10, 0),
            &[(Nutrient::Fiber, 0.0), (Nutrient::Carbs, 12.5)],
        );
        let view = view_of(&env, EnergyUnit::Kcal);
        let meal = &view.meals[0];
        assert_eq!(meal.kcal.as_str(), "—");
        assert_eq!(meal.kcal_unit.as_str(), "");
        assert_eq!(chip_labels(meal), ["Carb 12,5 g", "Fibras 0 g"]);
        assert!(meal.label.as_str().contains("calorias não informadas"));
    }

    #[test]
    fn a_meal_with_nothing_informed_has_no_chips() {
        let env = env_with_food();
        add(&env, env.app.today(), "Jantar", time(20, 0), &[]);
        let view = view_of(&env, EnergyUnit::Kcal);
        assert_eq!(view.meals[0].chips.row_count(), 0);
        assert_eq!(view.meals[0].kcal.as_str(), "—");
    }

    #[test]
    fn the_description_line_comes_from_the_store_and_blank_ones_are_dropped() {
        let env = env_with_food();
        add_seed_day(&env);
        let today = env.app.today();
        let mut overview = nutrition::nutrition_overview(&env.app, today).expect("lê");
        let ids: Vec<_> = overview.day.meals.iter().map(|m| m.id).collect();
        overview
            .descriptions
            .insert(ids[0], "Ovos mexidos".to_owned());
        let view = build_view(&overview, today, EnergyUnit::Kcal);
        assert_eq!(view.meals[0].description.as_str(), "Ovos mexidos");
        assert_eq!(view.meals[1].description.as_str(), "");
    }

    #[test]
    fn saved_meals_list_name_and_subtitle() {
        let env = env_with_food();
        save_reusable_meal(
            &env.app,
            "Pós-treino",
            &amounts(&[(Nutrient::Kcal, 380.0), (Nutrient::Protein, 35.0)]),
        )
        .expect("salva");
        let view = view_of(&env, EnergyUnit::Kcal);
        assert_eq!(view.saved.len(), 1);
        assert_eq!(view.saved[0].name.as_str(), "Pós-treino");
        assert_eq!(view.saved[0].subtitle.as_str(), "380 kcal · 1 nutriente");
        assert!(view.saved[0].id > 0);
    }

    // Últimos 7 dias.

    fn add_seed_week(env: &TestEnv) {
        for (day, kcal) in [
            (24, 2310.0),
            (25, 2180.0),
            (26, 2450.0),
            (27, 2290.0),
            (28, 2620.0),
            (29, 2110.0),
        ] {
            add(
                env,
                date(2026, 11, day),
                "Dia",
                time(12, 0),
                &[(Nutrient::Kcal, kcal)],
            );
        }
    }

    #[test]
    fn the_week_has_seven_bars_ending_today_with_the_weekday_initials() {
        let env = env_with_food();
        add_seed_week(&env);
        add_seed_day(&env);
        let view = view_of(&env, EnergyUnit::Kcal);
        let initials: String = view.days.iter().map(|d| d.label.to_string()).collect();
        assert_eq!(initials, "TQQSSDS");
        let above: Vec<bool> = view.days.iter().map(|d| d.above_goal).collect();
        assert_eq!(above, [false, false, true, false, true, false, false]);
        assert!(view.days.iter().all(|d| d.has_data));
        assert!(view.days[6].today && !view.days[5].today);
        assert_eq!(view.goal_label, "meta 2.400");
        assert!(view.goal_visible);
        assert!((view.goal_fraction - 2400.0 / 2800.0).abs() < 1e-6);
        assert_eq!(
            view.chart_label,
            "Barras de calorias dos últimos 7 dias com linha de meta em 2.400 kcal"
        );
    }

    #[test]
    fn the_average_ignores_today_and_days_without_kcal() {
        let env = env_with_food();
        add_seed_week(&env);
        add_seed_day(&env);
        let view = view_of(&env, EnergyUnit::Kcal);
        // (2310 + 2180 + 2450 + 2290 + 2620 + 2110) / 6 = 2326,67.
        assert_eq!(view.average_label, "Média 2.327 kcal");
        let alone = env_with_food();
        add_seed_day(&alone);
        assert_eq!(view_of(&alone, EnergyUnit::Kcal).average_label, "Média —");
        assert_eq!(
            view_of(&env_with_food(), EnergyUnit::Kcal).average_label,
            "Média —"
        );
    }

    #[test]
    fn a_day_without_kcal_is_a_gap_not_a_bar() {
        let env = env_with_food();
        add(
            &env,
            date(2026, 11, 28),
            "Sem kcal",
            time(12, 0),
            &[(Nutrient::Protein, 30.0)],
        );
        add(
            &env,
            date(2026, 11, 29),
            "Com kcal",
            time(12, 0),
            &[(Nutrient::Kcal, 2000.0)],
        );
        let view = view_of(&env, EnergyUnit::Kcal);
        assert!(!view.days[4].has_data);
        assert!(view.days[5].has_data);
        assert!(
            view.days[4]
                .description
                .as_str()
                .contains("calorias não informadas")
        );
    }

    // Histórico.

    #[test]
    fn history_rows_read_like_the_design() {
        use Nutrient::{Carbs, Kcal, Protein};
        let env = env_with_food();
        let day = date(2026, 11, 29);
        add(
            &env,
            day,
            "Café",
            time(8, 0),
            &[(Kcal, 700.0), (Protein, 40.0)],
        );
        add(
            &env,
            day,
            "Almoço",
            time(12, 0),
            &[(Kcal, 900.0), (Protein, 60.0), (Carbs, 120.0)],
        );
        add(
            &env,
            day,
            "Jantar",
            time(20, 0),
            &[(Kcal, 510.0), (Protein, 38.0), (Carbs, 120.0)],
        );
        add(
            &env,
            date(2026, 11, 28),
            "Almoço",
            time(12, 0),
            &[(Protein, 30.0)],
        );
        let view = view_of(&env, EnergyUnit::Kcal);
        assert_eq!(view.history.len(), 2);
        assert_eq!(view.history[0].date.as_str(), "Domingo, 29 nov");
        assert_eq!(
            view.history[0].summary.as_str(),
            "3 refeições · P 138 g · C 240 g"
        );
        assert_eq!(view.history[0].total.as_str(), "2.110 kcal");
        assert_eq!(view.history[1].date.as_str(), "Sábado, 28 nov");
        assert_eq!(view.history[1].summary.as_str(), "1 refeição · P 30 g");
        assert_eq!(view.history[1].total.as_str(), "—", "sem kcal informada");
    }

    #[test]
    fn history_is_empty_without_previous_meals() {
        let env = env_with_food();
        add_seed_day(&env);
        assert!(view_of(&env, EnergyUnit::Kcal).history.is_empty());
    }

    #[test]
    fn the_empty_view_has_dashes_and_no_lists() {
        let view = empty_view(date(2026, 11, 30), EnergyUnit::Kcal);
        assert_eq!(view.date_label, "Hoje, 30 nov");
        assert_eq!(view.kcal_total, "—");
        assert_eq!(view.remaining, "—");
        assert!(view.meals.is_empty() && view.nutrients.is_empty() && view.history.is_empty());
        assert_eq!(texts(&[view.average_label.as_str().into()]), ["Média —"]);
    }
}
