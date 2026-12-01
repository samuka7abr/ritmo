//! Alimentação (§6.6): nutriente não informado é ausência (`None`), nunca 0.
//! Regras em docs/dominio/alimentacao.md. Zero digitado é valor válido.
//! Energia sempre em kcal; kJ só na entrada e na exibição (`units`).

use std::collections::BTreeMap;

use chrono::{NaiveDate, NaiveTime};
use thiserror::Error;

use crate::ids::{MealId, SavedMealId};
use crate::units::{self, EnergyUnit};

/// Fração da meta de kcal que vale como mínima (decisões D3 e D5), em porcento.
pub const MIN_KCAL_PERCENT: f64 = 80.0;
/// kcal por grama de proteína.
pub const KCAL_PER_G_PROTEIN: f64 = 4.0;
/// kcal por grama de carboidrato.
pub const KCAL_PER_G_CARBS: f64 = 4.0;
/// kcal por grama de gordura.
pub const KCAL_PER_G_FAT: f64 = 9.0;

/// Nutrientes do catálogo (`nutrient_def.key`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Nutrient {
    Kcal,
    Protein,
    Carbs,
    Fat,
    Fiber,
    Sodium,
    Sugar,
}

impl Nutrient {
    pub const ALL: [Nutrient; 7] = [
        Nutrient::Kcal,
        Nutrient::Protein,
        Nutrient::Carbs,
        Nutrient::Fat,
        Nutrient::Fiber,
        Nutrient::Sodium,
        Nutrient::Sugar,
    ];

    /// Chave gravada em `meal_nutrient.nutrient`.
    pub fn as_str(self) -> &'static str {
        match self {
            Nutrient::Kcal => "kcal",
            Nutrient::Protein => "protein",
            Nutrient::Carbs => "carbs",
            Nutrient::Fat => "fat",
            Nutrient::Fiber => "fiber",
            Nutrient::Sodium => "sodium",
            Nutrient::Sugar => "sugar",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|n| n.as_str() == s)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum AmountError {
    #[error("valor numérico inválido")]
    Invalid,
    #[error("o valor não pode ser negativo")]
    Negative,
}

/// Erro de um campo do formulário de refeição.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
#[error("{nutrient:?}: {source}")]
pub struct FieldError {
    pub nutrient: Nutrient,
    pub source: AmountError,
}

/// Nutrientes informados de uma refeição (`meal_nutrient`). Só guarda o que foi
/// informado: ausência de chave é "não informado", distinta de 0.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NutrientAmounts(BTreeMap<Nutrient, f64>);

impl NutrientAmounts {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_pairs(pairs: &[(Nutrient, f64)]) -> Result<Self, AmountError> {
        let mut amounts = Self::new();
        for &(nutrient, amount) in pairs {
            amounts.set(nutrient, amount)?;
        }
        Ok(amounts)
    }

    /// `None` = não informado. `Some(0.0)` = zero digitado.
    pub fn get(&self, nutrient: Nutrient) -> Option<f64> {
        self.0.get(&nutrient).copied()
    }

    /// Informa um nutriente. Rejeita negativo e não finito (`CHECK (amount >= 0)`).
    pub fn set(&mut self, nutrient: Nutrient, amount: f64) -> Result<(), AmountError> {
        if !amount.is_finite() {
            return Err(AmountError::Invalid);
        }
        if amount < 0.0 {
            return Err(AmountError::Negative);
        }
        self.0.insert(nutrient, amount);
        Ok(())
    }

    /// Esvaziar o campo apaga o nutriente. Nunca vira 0.
    pub fn remove(&mut self, nutrient: Nutrient) -> Option<f64> {
        self.0.remove(&nutrient)
    }

    pub fn iter(&self) -> impl Iterator<Item = (Nutrient, f64)> + '_ {
        self.0.iter().map(|(&n, &a)| (n, a))
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }
}

/// Uma refeição (`meal` e seus `meal_nutrient`).
#[derive(Debug, Clone, PartialEq)]
pub struct Meal {
    pub id: MealId,
    pub date: NaiveDate,
    pub time: NaiveTime,
    pub name: String,
    pub nutrients: NutrientAmounts,
}

/// Total de um nutriente no dia, só das refeições que o informaram.
#[derive(Debug, Clone, PartialEq)]
pub struct NutrientDay {
    pub total: f64,
    /// X de "Informadas em X de Y refeições".
    pub meals_with_value: usize,
    /// Y: todas as refeições do dia, inclusive as que não informaram nada.
    pub meals_in_day: usize,
    /// Refeições do dia que ficaram fora do total, por horário.
    pub omitted_meals: Vec<MealId>,
}

/// Dados da nota "Informadas em X de Y refeições".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoverageNote {
    pub informed: usize,
    pub in_day: usize,
}

impl NutrientDay {
    /// Nota de cobertura: só quando `X < Y`. Com `X = Y` não há nota.
    pub fn coverage_note(&self) -> Option<CoverageNote> {
        if self.meals_with_value < self.meals_in_day {
            Some(CoverageNote {
                informed: self.meals_with_value,
                in_day: self.meals_in_day,
            })
        } else {
            None
        }
    }
}

/// Resumo do dia: só entram nutrientes informados em ao menos uma refeição.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct DaySummary {
    pub meals_in_day: usize,
    nutrients: BTreeMap<Nutrient, NutrientDay>,
}

impl DaySummary {
    /// `None` quando nenhuma refeição do dia informou o nutriente (não mostrar).
    pub fn nutrient(&self, nutrient: Nutrient) -> Option<&NutrientDay> {
        self.nutrients.get(&nutrient)
    }

    pub fn total(&self, nutrient: Nutrient) -> Option<f64> {
        self.nutrient(nutrient).map(|n| n.total)
    }

    /// Nutrientes a mostrar, na ordem do catálogo.
    pub fn informed_nutrients(&self) -> impl Iterator<Item = Nutrient> + '_ {
        self.nutrients.keys().copied()
    }
}

/// Totais do dia: soma só das refeições que informaram cada nutriente.
pub fn summarize_day(meals: &[Meal], date: NaiveDate) -> DaySummary {
    let mut day: Vec<&Meal> = meals.iter().filter(|m| m.date == date).collect();
    day.sort_by_key(|m| (m.time, m.id));
    let meals_in_day = day.len();

    let mut nutrients = BTreeMap::new();
    for nutrient in Nutrient::ALL {
        let informed: Vec<f64> = day
            .iter()
            .filter_map(|m| m.nutrients.get(nutrient))
            .collect();
        if informed.is_empty() {
            continue;
        }
        let omitted_meals = day
            .iter()
            .filter(|m| m.nutrients.get(nutrient).is_none())
            .map(|m| m.id)
            .collect();
        nutrients.insert(
            nutrient,
            NutrientDay {
                total: informed.iter().sum(),
                meals_with_value: informed.len(),
                meals_in_day,
                omitted_meals,
            },
        );
    }
    DaySummary {
        meals_in_day,
        nutrients,
    }
}

/// Progresso do hábito de alimentação: kcal do dia. Aqui sim 0 sem kcal
/// informado, porque é progresso e não exibição de nutriente.
pub fn kcal_progress(meals: &[Meal], date: NaiveDate) -> f64 {
    meals
        .iter()
        .filter(|m| m.date == date)
        .filter_map(|m| m.nutrients.get(Nutrient::Kcal))
        .sum()
}

/// Média diária de um nutriente num período, só sobre os dias com valor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PeriodAverage {
    /// `None` quando nenhum dia do período informou o nutriente.
    pub average: Option<f64>,
    /// "registradas em X ..." dias.
    pub days_with_value: usize,
    /// "... de N dias": dias do período até hoje (PROVISÓRIO).
    pub days_in_period: usize,
}

/// Média de `nutrient` entre `from` e `to` (inclusivos). Dia sem o nutriente
/// não entra, nem como zero; dia com zero digitado entra com 0. Dias depois de
/// `today` não contam no denominador.
pub fn period_average(
    meals: &[Meal],
    nutrient: Nutrient,
    from: NaiveDate,
    to: NaiveDate,
    today: NaiveDate,
) -> PeriodAverage {
    let last = to.min(today);
    if from > last {
        return PeriodAverage {
            average: None,
            days_with_value: 0,
            days_in_period: 0,
        };
    }
    let days_in_period = usize::try_from((last - from).num_days() + 1).unwrap_or(0);

    let mut totals: BTreeMap<NaiveDate, f64> = BTreeMap::new();
    for meal in meals.iter().filter(|m| m.date >= from && m.date <= last) {
        if let Some(amount) = meal.nutrients.get(nutrient) {
            *totals.entry(meal.date).or_insert(0.0) += amount;
        }
    }
    let days_with_value = totals.len();
    let average = if days_with_value == 0 {
        None
    } else {
        Some(totals.values().sum::<f64>() / days_with_value as f64)
    };
    PeriodAverage {
        average,
        days_with_value,
        days_in_period,
    }
}

/// Parte de um macro na distribuição.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MacroShare {
    pub grams: f64,
    /// kcal derivadas: P×4, C×4, G×9.
    pub kcal: f64,
    /// Participação de 0 a 1 sobre a soma dos macros informados.
    pub share: f64,
}

/// Distribuição de macros por kcal derivadas (não reconcilia com as kcal digitadas).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MacroDistribution {
    pub protein: Option<MacroShare>,
    pub carbs: Option<MacroShare>,
    pub fat: Option<MacroShare>,
    /// Soma das kcal derivadas dos macros informados.
    pub total_kcal: f64,
}

impl MacroDistribution {
    /// Algum dos três macros não foi informado no dia.
    pub fn is_partial(&self) -> bool {
        self.protein.is_none() || self.carbs.is_none() || self.fat.is_none()
    }
}

/// Distribuição de macros do dia. Macro ausente fica `None` (nunca 0) e os
/// demais dividem a soma dos informados (PROVISÓRIO). `None` se nenhum macro
/// foi informado ou se a soma das kcal derivadas é 0.
pub fn macro_distribution(summary: &DaySummary) -> Option<MacroDistribution> {
    let derive = |nutrient: Nutrient, kcal_per_g: f64| {
        summary
            .total(nutrient)
            .map(|grams| (grams, grams * kcal_per_g))
    };
    let protein = derive(Nutrient::Protein, KCAL_PER_G_PROTEIN);
    let carbs = derive(Nutrient::Carbs, KCAL_PER_G_CARBS);
    let fat = derive(Nutrient::Fat, KCAL_PER_G_FAT);

    let total_kcal: f64 = [protein, carbs, fat]
        .iter()
        .flatten()
        .map(|&(_, kcal)| kcal)
        .sum();
    if total_kcal <= 0.0 {
        return None;
    }
    let share = |part: Option<(f64, f64)>| {
        part.map(|(grams, kcal)| MacroShare {
            grams,
            kcal,
            share: kcal / total_kcal,
        })
    };
    Some(MacroDistribution {
        protein: share(protein),
        carbs: share(carbs),
        fat: share(fat),
        total_kcal,
    })
}

/// Metas diárias (`nutrition_goal`). Fonte única da meta de kcal (decisão D5).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NutritionGoals(BTreeMap<Nutrient, f64>);

impl NutritionGoals {
    /// Ignora metas não positivas ou não finitas.
    pub fn from_pairs(pairs: &[(Nutrient, f64)]) -> Self {
        let goals = pairs
            .iter()
            .filter(|(_, target)| target.is_finite() && *target > 0.0)
            .copied()
            .collect();
        NutritionGoals(goals)
    }

    pub fn target(&self, nutrient: Nutrient) -> Option<f64> {
        self.0.get(&nutrient).copied()
    }

    /// Meta e mínima de kcal. `None` sem meta de kcal cadastrada.
    pub fn kcal_goals(&self) -> Option<KcalGoals> {
        self.target(Nutrient::Kcal).and_then(KcalGoals::from_ideal)
    }
}

/// Meta ideal de kcal e a mínima (80%, decisões D3 e D5).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KcalGoals {
    ideal: f64,
    min: f64,
}

impl KcalGoals {
    /// `None` se a meta não for positiva e finita.
    pub fn from_ideal(ideal: f64) -> Option<Self> {
        if ideal.is_finite() && ideal > 0.0 {
            Some(KcalGoals {
                ideal,
                min: ideal * MIN_KCAL_PERCENT / 100.0,
            })
        } else {
            None
        }
    }

    pub fn ideal(self) -> f64 {
        self.ideal
    }

    pub fn min(self) -> f64 {
        self.min
    }

    pub fn ideal_reached(self, kcal: f64) -> bool {
        kcal >= self.ideal
    }

    pub fn min_reached(self, kcal: f64) -> bool {
        kcal >= self.min
    }
}

/// `total` como porcentagem da meta (pode passar de 100). `None` sem meta.
pub fn percent_of_goal(total: f64, target: f64) -> Option<f64> {
    if target.is_finite() && target > 0.0 {
        Some(total / target * 100.0)
    } else {
        None
    }
}

/// Lê um campo digitado. Vazio é ausência (`Ok(None)`), "0" é `Some(0.0)`,
/// vírgula ou ponto valem como separador decimal, negativo é rejeitado.
pub fn parse_amount(raw: &str) -> Result<Option<f64>, AmountError> {
    let text = raw.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let (negative, digits) = match text.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, text),
    };
    let normalized = digits.replace(',', ".");
    let well_formed = normalized.chars().all(|c| c.is_ascii_digit() || c == '.')
        && normalized.matches('.').count() <= 1
        && normalized.chars().any(|c| c.is_ascii_digit());
    if !well_formed {
        return Err(AmountError::Invalid);
    }
    if negative {
        return Err(AmountError::Negative);
    }
    normalized
        .parse::<f64>()
        .map(Some)
        .map_err(|_| AmountError::Invalid)
}

/// Normaliza os campos do formulário de refeição: campo vazio é ausência
/// (nenhuma linha), zero digitado é valor. Em `kJ`, o campo de energia é
/// convertido para kcal sem arredondar. Serve também à refeição salva.
pub fn normalize_input(
    fields: &[(Nutrient, &str)],
    energy: EnergyUnit,
) -> Result<NutrientAmounts, FieldError> {
    let mut amounts = NutrientAmounts::new();
    for &(nutrient, raw) in fields {
        let parsed = parse_amount(raw).map_err(|source| FieldError { nutrient, source })?;
        match parsed {
            Some(typed) => {
                let amount = match (nutrient, energy) {
                    (Nutrient::Kcal, EnergyUnit::Kj) => units::kj_to_kcal(typed),
                    (Nutrient::Kcal, EnergyUnit::Kcal)
                    | (
                        Nutrient::Protein
                        | Nutrient::Carbs
                        | Nutrient::Fat
                        | Nutrient::Fiber
                        | Nutrient::Sodium
                        | Nutrient::Sugar,
                        EnergyUnit::Kcal | EnergyUnit::Kj,
                    ) => typed,
                };
                amounts
                    .set(nutrient, amount)
                    .map_err(|source| FieldError { nutrient, source })?;
            }
            None => {
                amounts.remove(nutrient);
            }
        }
    }
    Ok(amounts)
}

/// Mudança a gravar em `meal_nutrient`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NutrientChange {
    /// Inserir ou atualizar a linha.
    Upsert { nutrient: Nutrient, amount: f64 },
    /// Apagar a linha. Nunca `UPDATE ... SET amount = 0`.
    Remove { nutrient: Nutrient },
}

/// Diferença entre os nutrientes gravados e os do formulário editado: campo
/// esvaziado apaga a linha, campo novo ou alterado grava, o resto não muda.
pub fn diff_amounts(existing: &NutrientAmounts, updated: &NutrientAmounts) -> Vec<NutrientChange> {
    let mut changes = Vec::new();
    for nutrient in Nutrient::ALL {
        match (existing.get(nutrient), updated.get(nutrient)) {
            (Some(_), None) => changes.push(NutrientChange::Remove { nutrient }),
            (None, Some(amount)) => changes.push(NutrientChange::Upsert { nutrient, amount }),
            (Some(old), Some(amount)) if old != amount => {
                changes.push(NutrientChange::Upsert { nutrient, amount });
            }
            (Some(_), Some(_)) | (None, None) => {}
        }
    }
    changes
}

/// Refeição reutilizável (`saved_meal` e `saved_meal_nutrient`).
#[derive(Debug, Clone, PartialEq)]
pub struct SavedMeal {
    pub id: SavedMealId,
    pub name: String,
    pub nutrients: NutrientAmounts,
}

/// Refeição pronta para gravar, ainda sem id nem data.
#[derive(Debug, Clone, PartialEq)]
pub struct MealDraft {
    pub saved_meal_id: Option<SavedMealId>,
    pub name: String,
    pub time: NaiveTime,
    pub nutrients: NutrientAmounts,
}

impl MealDraft {
    /// Usar uma refeição salva copia nome e nutrientes: ausente continua ausente,
    /// sem vínculo vivo. A hora é a de `now`, como no toque único (PROVISÓRIO).
    pub fn from_saved(saved: &SavedMeal, now: NaiveTime) -> Self {
        MealDraft {
            saved_meal_id: Some(saved.id),
            name: saved.name.clone(),
            time: now,
            nutrients: saved.nutrients.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn t(h: u32, m: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(h, m, 0).unwrap()
    }

    fn today() -> NaiveDate {
        d(2026, 11, 30)
    }

    fn amounts(pairs: &[(Nutrient, f64)]) -> NutrientAmounts {
        NutrientAmounts::from_pairs(pairs).unwrap()
    }

    fn meal(id: i64, date: NaiveDate, time: NaiveTime, pairs: &[(Nutrient, f64)]) -> Meal {
        Meal {
            id: MealId(id),
            date,
            time,
            name: format!("refeição {id}"),
            nutrients: amounts(pairs),
        }
    }

    /// Refeições de hoje do seed (§7). O lanche não tem linha de fibras.
    fn seed_meals() -> Vec<Meal> {
        use Nutrient::{Carbs, Fat, Fiber, Kcal, Protein};
        vec![
            meal(
                1,
                today(),
                t(7, 40),
                &[
                    (Kcal, 420.0),
                    (Protein, 26.0),
                    (Carbs, 38.0),
                    (Fat, 18.0),
                    (Fiber, 5.0),
                ],
            ),
            meal(
                2,
                today(),
                t(12, 30),
                &[
                    (Kcal, 720.0),
                    (Protein, 52.0),
                    (Carbs, 88.0),
                    (Fat, 16.0),
                    (Fiber, 13.0),
                ],
            ),
            meal(
                3,
                today(),
                t(16, 0),
                &[(Kcal, 340.0), (Protein, 20.0), (Carbs, 39.0), (Fat, 10.0)],
            ),
        ]
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    // Totais do dia.

    #[test]
    fn day_totals_sum_only_meals_that_informed_each_nutrient() {
        let summary = summarize_day(&seed_meals(), today());
        assert_eq!(summary.meals_in_day, 3);
        assert_eq!(summary.total(Nutrient::Kcal), Some(1480.0));
        assert_eq!(summary.total(Nutrient::Protein), Some(98.0));
        assert_eq!(summary.total(Nutrient::Carbs), Some(165.0));
        assert_eq!(summary.total(Nutrient::Fat), Some(44.0));
        assert_eq!(summary.total(Nutrient::Fiber), Some(18.0));
    }

    #[test]
    fn fiber_total_is_18_from_two_meals_not_counting_the_snack_as_zero() {
        let summary = summarize_day(&seed_meals(), today());
        let fiber = summary.nutrient(Nutrient::Fiber).unwrap();
        assert_eq!(fiber.total, 18.0);
        assert_eq!(fiber.meals_with_value, 2);
        assert_eq!(fiber.meals_in_day, 3);
    }

    #[test]
    fn coverage_note_says_two_of_three_and_names_the_omitted_meal() {
        let summary = summarize_day(&seed_meals(), today());
        let fiber = summary.nutrient(Nutrient::Fiber).unwrap();
        assert_eq!(
            fiber.coverage_note(),
            Some(CoverageNote {
                informed: 2,
                in_day: 3
            })
        );
        assert_eq!(fiber.omitted_meals, vec![MealId(3)]);
    }

    #[test]
    fn no_coverage_note_when_every_meal_informed_the_nutrient() {
        let summary = summarize_day(&seed_meals(), today());
        for nutrient in [
            Nutrient::Kcal,
            Nutrient::Protein,
            Nutrient::Carbs,
            Nutrient::Fat,
        ] {
            let day = summary.nutrient(nutrient).unwrap();
            assert_eq!(day.coverage_note(), None);
            assert!(day.omitted_meals.is_empty());
        }
    }

    #[test]
    fn nutrient_nobody_informed_is_not_shown() {
        let summary = summarize_day(&seed_meals(), today());
        assert!(summary.nutrient(Nutrient::Sodium).is_none());
        assert_eq!(summary.total(Nutrient::Sugar), None);
        let shown: Vec<Nutrient> = summary.informed_nutrients().collect();
        assert_eq!(
            shown,
            vec![
                Nutrient::Kcal,
                Nutrient::Protein,
                Nutrient::Carbs,
                Nutrient::Fat,
                Nutrient::Fiber
            ]
        );
    }

    #[test]
    fn meals_in_day_counts_meals_that_informed_nothing() {
        let mut meals = seed_meals();
        meals.push(meal(4, today(), t(20, 0), &[]));
        let summary = summarize_day(&meals, today());
        assert_eq!(summary.meals_in_day, 4);
        let kcal = summary.nutrient(Nutrient::Kcal).unwrap();
        assert_eq!(kcal.meals_with_value, 3);
        assert_eq!(kcal.meals_in_day, 4);
        assert_eq!(kcal.omitted_meals, vec![MealId(4)]);
    }

    #[test]
    fn day_summary_ignores_meals_of_other_days() {
        let mut meals = seed_meals();
        meals.push(meal(
            9,
            d(2026, 11, 29),
            t(12, 0),
            &[(Nutrient::Kcal, 900.0)],
        ));
        let summary = summarize_day(&meals, today());
        assert_eq!(summary.meals_in_day, 3);
        assert_eq!(summary.total(Nutrient::Kcal), Some(1480.0));
    }

    #[test]
    fn day_without_meals_has_an_empty_summary() {
        let summary = summarize_day(&[], today());
        assert_eq!(summary.meals_in_day, 0);
        assert_eq!(summary.informed_nutrients().count(), 0);
    }

    #[test]
    fn typed_zero_counts_as_informed_in_the_day_total() {
        let meals = vec![
            meal(1, today(), t(8, 0), &[(Nutrient::Fiber, 0.0)]),
            meal(2, today(), t(12, 0), &[(Nutrient::Fiber, 7.0)]),
        ];
        let fiber = summarize_day(&meals, today());
        let fiber = fiber.nutrient(Nutrient::Fiber).unwrap();
        assert_eq!(fiber.total, 7.0);
        assert_eq!(fiber.meals_with_value, 2);
        assert_eq!(fiber.coverage_note(), None);
    }

    #[test]
    fn omitted_meals_follow_meal_time_order() {
        let meals = vec![
            meal(2, today(), t(19, 0), &[]),
            meal(1, today(), t(8, 0), &[]),
            meal(3, today(), t(12, 0), &[(Nutrient::Kcal, 500.0)]),
        ];
        let summary = summarize_day(&meals, today());
        let kcal = summary.nutrient(Nutrient::Kcal).unwrap();
        assert_eq!(kcal.omitted_meals, vec![MealId(1), MealId(2)]);
    }

    // Progresso do hábito de alimentação.

    #[test]
    fn kcal_progress_is_the_day_total_of_kcal() {
        assert_eq!(kcal_progress(&seed_meals(), today()), 1480.0);
    }

    #[test]
    fn kcal_progress_is_zero_when_no_meal_has_a_kcal_row() {
        let meals = vec![meal(1, today(), t(8, 0), &[(Nutrient::Protein, 20.0)])];
        assert_eq!(kcal_progress(&meals, today()), 0.0);
        assert_eq!(kcal_progress(&[], today()), 0.0);
    }

    // Médias de período.

    fn fiber_days(values: [Option<f64>; 3]) -> Vec<Meal> {
        values
            .iter()
            .enumerate()
            .filter_map(|(i, value)| {
                let day = d(2026, 11, 1 + i as u32);
                value.map(|v| meal(i as i64 + 1, day, t(12, 0), &[(Nutrient::Fiber, v)]))
            })
            .collect()
    }

    #[test]
    fn average_skips_the_day_without_the_nutrient_instead_of_counting_zero() {
        let meals = fiber_days([Some(18.0), None, Some(12.0)]);
        let avg = period_average(
            &meals,
            Nutrient::Fiber,
            d(2026, 11, 1),
            d(2026, 11, 3),
            today(),
        );
        assert_eq!(avg.average, Some(15.0));
        assert_eq!(avg.days_with_value, 2);
        assert_eq!(avg.days_in_period, 3);
    }

    #[test]
    fn average_includes_a_day_informed_as_zero() {
        let meals = fiber_days([Some(18.0), Some(0.0), Some(12.0)]);
        let avg = period_average(
            &meals,
            Nutrient::Fiber,
            d(2026, 11, 1),
            d(2026, 11, 3),
            today(),
        );
        assert_eq!(avg.average, Some(10.0));
        assert_eq!(avg.days_with_value, 3);
    }

    #[test]
    fn average_of_a_day_sums_all_its_meals_before_averaging() {
        let mut meals = fiber_days([Some(18.0), None, Some(12.0)]);
        meals.push(meal(
            10,
            d(2026, 11, 3),
            t(19, 0),
            &[(Nutrient::Fiber, 8.0)],
        ));
        let avg = period_average(
            &meals,
            Nutrient::Fiber,
            d(2026, 11, 1),
            d(2026, 11, 3),
            today(),
        );
        assert_eq!(avg.average, Some(19.0));
        assert_eq!(avg.days_with_value, 2);
    }

    #[test]
    fn fiber_in_november_is_recorded_in_18_of_30_days() {
        let meals: Vec<Meal> = (1..=18)
            .map(|day| {
                meal(
                    day as i64,
                    d(2026, 11, day),
                    t(12, 0),
                    &[(Nutrient::Fiber, 20.0)],
                )
            })
            .collect();
        let avg = period_average(
            &meals,
            Nutrient::Fiber,
            d(2026, 11, 1),
            d(2026, 11, 30),
            today(),
        );
        assert_eq!(avg.days_with_value, 18);
        assert_eq!(avg.days_in_period, 30);
        assert_eq!(avg.average, Some(20.0));
    }

    #[test]
    fn days_after_today_do_not_count_in_the_denominator() {
        let meals = fiber_days([Some(10.0), None, None]);
        let avg = period_average(
            &meals,
            Nutrient::Fiber,
            d(2026, 11, 1),
            d(2026, 12, 31),
            today(),
        );
        assert_eq!(avg.days_in_period, 30);
    }

    #[test]
    fn average_is_none_when_no_day_informed_the_nutrient() {
        let avg = period_average(
            &seed_meals(),
            Nutrient::Sodium,
            d(2026, 11, 1),
            d(2026, 11, 30),
            today(),
        );
        assert_eq!(avg.average, None);
        assert_eq!(avg.days_with_value, 0);
        assert_eq!(avg.days_in_period, 30);
    }

    #[test]
    fn period_entirely_in_the_future_has_no_days() {
        let avg = period_average(&[], Nutrient::Kcal, d(2026, 12, 1), d(2026, 12, 7), today());
        assert_eq!(avg.days_in_period, 0);
        assert_eq!(avg.average, None);
    }

    // Distribuição de macros.

    #[test]
    fn macro_split_uses_derived_kcal_p4_c4_g9() {
        let summary = summarize_day(&seed_meals(), today());
        let dist = macro_distribution(&summary).unwrap();
        let (p, c, g) = (
            dist.protein.unwrap(),
            dist.carbs.unwrap(),
            dist.fat.unwrap(),
        );
        assert_eq!((p.kcal, c.kcal, g.kcal), (392.0, 660.0, 396.0));
        assert_eq!(dist.total_kcal, 1448.0);
        assert!(!dist.is_partial());
    }

    #[test]
    fn macro_shares_are_27_46_27_percent_of_the_derived_total() {
        let summary = summarize_day(&seed_meals(), today());
        let dist = macro_distribution(&summary).unwrap();
        let pct = |s: Option<MacroShare>| s.unwrap().share * 100.0;
        assert!((pct(dist.protein) - 27.07).abs() < 0.01);
        assert!((pct(dist.carbs) - 45.58).abs() < 0.01);
        assert!((pct(dist.fat) - 27.35).abs() < 0.01);
        let sum = dist.protein.unwrap().share + dist.carbs.unwrap().share + dist.fat.unwrap().share;
        assert!(close(sum, 1.0));
    }

    #[test]
    fn missing_macro_stays_absent_and_the_others_share_the_informed_sum() {
        let meals = vec![meal(
            1,
            today(),
            t(12, 0),
            &[(Nutrient::Protein, 50.0), (Nutrient::Carbs, 50.0)],
        )];
        let dist = macro_distribution(&summarize_day(&meals, today())).unwrap();
        assert!(dist.fat.is_none());
        assert!(dist.is_partial());
        assert!(close(dist.protein.unwrap().share, 0.5));
        assert!(close(dist.carbs.unwrap().share, 0.5));
    }

    #[test]
    fn macro_typed_as_zero_is_informed_with_zero_share() {
        let meals = vec![meal(
            1,
            today(),
            t(12, 0),
            &[
                (Nutrient::Protein, 50.0),
                (Nutrient::Carbs, 50.0),
                (Nutrient::Fat, 0.0),
            ],
        )];
        let dist = macro_distribution(&summarize_day(&meals, today())).unwrap();
        let fat = dist.fat.unwrap();
        assert_eq!(fat.grams, 0.0);
        assert_eq!(fat.share, 0.0);
        assert!(!dist.is_partial());
    }

    #[test]
    fn no_distribution_without_macros_or_when_the_derived_sum_is_zero() {
        assert!(macro_distribution(&summarize_day(&[], today())).is_none());
        let only_kcal = vec![meal(1, today(), t(12, 0), &[(Nutrient::Kcal, 500.0)])];
        assert!(macro_distribution(&summarize_day(&only_kcal, today())).is_none());
        let zeros = vec![meal(
            1,
            today(),
            t(12, 0),
            &[
                (Nutrient::Protein, 0.0),
                (Nutrient::Carbs, 0.0),
                (Nutrient::Fat, 0.0),
            ],
        )];
        assert!(macro_distribution(&summarize_day(&zeros, today())).is_none());
    }

    // Metas.

    fn seed_goals() -> NutritionGoals {
        NutritionGoals::from_pairs(&[
            (Nutrient::Kcal, 2400.0),
            (Nutrient::Protein, 160.0),
            (Nutrient::Carbs, 270.0),
            (Nutrient::Fat, 75.0),
            (Nutrient::Fiber, 30.0),
        ])
    }

    #[test]
    fn kcal_goal_comes_from_nutrition_goal_and_minimum_is_80_percent() {
        let goals = seed_goals().kcal_goals().unwrap();
        assert_eq!(goals.ideal(), 2400.0);
        assert_eq!(goals.min(), 1920.0);
    }

    #[test]
    fn no_kcal_goal_means_no_kcal_goals() {
        let goals = NutritionGoals::from_pairs(&[(Nutrient::Protein, 160.0)]);
        assert!(goals.kcal_goals().is_none());
        assert!(NutritionGoals::default().kcal_goals().is_none());
        assert!(KcalGoals::from_ideal(0.0).is_none());
        assert!(KcalGoals::from_ideal(f64::NAN).is_none());
    }

    #[test]
    fn zero_kcal_misses_both_goals() {
        let goals = seed_goals().kcal_goals().unwrap();
        assert!(!goals.min_reached(0.0));
        assert!(!goals.ideal_reached(0.0));
    }

    #[test]
    fn kcal_1480_is_below_the_minimum() {
        let goals = seed_goals().kcal_goals().unwrap();
        assert!(!goals.min_reached(1480.0));
        assert!(!goals.ideal_reached(1480.0));
    }

    #[test]
    fn kcal_1920_reaches_the_minimum_but_not_the_ideal() {
        let goals = seed_goals().kcal_goals().unwrap();
        assert!(goals.min_reached(1920.0));
        assert!(!goals.ideal_reached(1920.0));
    }

    #[test]
    fn kcal_2400_reaches_the_ideal_and_there_is_no_ceiling() {
        let goals = seed_goals().kcal_goals().unwrap();
        assert!(goals.ideal_reached(2400.0));
        assert!(goals.ideal_reached(3500.0));
    }

    #[test]
    fn percent_of_goal_for_the_seed_day() {
        let summary = summarize_day(&seed_meals(), today());
        let goals = seed_goals();
        let pct = |n: Nutrient| {
            percent_of_goal(summary.total(n).unwrap(), goals.target(n).unwrap()).unwrap()
        };
        assert!((pct(Nutrient::Kcal) - 61.666_666).abs() < 1e-4);
        assert!(close(pct(Nutrient::Protein), 61.25));
        assert!(close(pct(Nutrient::Fiber), 60.0));
    }

    #[test]
    fn percent_of_goal_without_a_positive_target_is_none() {
        assert_eq!(percent_of_goal(100.0, 0.0), None);
        assert_eq!(percent_of_goal(100.0, -5.0), None);
        assert_eq!(percent_of_goal(0.0, 50.0), Some(0.0));
    }

    // Entrada.

    #[test]
    fn empty_field_is_absence_not_zero() {
        assert_eq!(parse_amount(""), Ok(None));
        assert_eq!(parse_amount("   "), Ok(None));
    }

    #[test]
    fn typed_zero_is_a_valid_value() {
        assert_eq!(parse_amount("0"), Ok(Some(0.0)));
        assert_eq!(parse_amount("0,0"), Ok(Some(0.0)));
    }

    #[test]
    fn decimal_separator_can_be_comma_or_dot() {
        assert_eq!(parse_amount("1,5"), Ok(Some(1.5)));
        assert_eq!(parse_amount(" 2.25 "), Ok(Some(2.25)));
        assert_eq!(parse_amount("420"), Ok(Some(420.0)));
    }

    #[test]
    fn negative_amounts_are_rejected() {
        assert_eq!(parse_amount("-1"), Err(AmountError::Negative));
        let mut amounts = NutrientAmounts::new();
        assert_eq!(amounts.set(Nutrient::Fat, -0.5), Err(AmountError::Negative));
        assert!(amounts.is_empty());
    }

    #[test]
    fn garbage_and_non_finite_input_is_invalid() {
        for raw in [
            "abc", "1,2,3", "1.2.3", "-", ".", "1e3", "NaN", "inf", "12g",
        ] {
            assert_eq!(
                parse_amount(raw),
                Err(AmountError::Invalid),
                "entrada {raw:?}"
            );
        }
        let mut amounts = NutrientAmounts::new();
        assert_eq!(
            amounts.set(Nutrient::Fat, f64::NAN),
            Err(AmountError::Invalid)
        );
        assert_eq!(
            amounts.set(Nutrient::Fat, f64::INFINITY),
            Err(AmountError::Invalid)
        );
    }

    #[test]
    fn creating_a_meal_with_empty_fields_writes_only_the_informed_ones() {
        let fields = [
            (Nutrient::Kcal, "340"),
            (Nutrient::Protein, "20"),
            (Nutrient::Fiber, ""),
            (Nutrient::Fat, "0"),
        ];
        let result = normalize_input(&fields, EnergyUnit::Kcal).unwrap();
        assert_eq!(result.get(Nutrient::Kcal), Some(340.0));
        assert_eq!(result.get(Nutrient::Protein), Some(20.0));
        assert_eq!(result.get(Nutrient::Fat), Some(0.0));
        assert_eq!(result.get(Nutrient::Fiber), None);
        assert_eq!(result.len(), 3);
    }

    #[test]
    fn invalid_field_reports_which_nutrient_failed() {
        let fields = [(Nutrient::Kcal, "100"), (Nutrient::Carbs, "-3")];
        let err = normalize_input(&fields, EnergyUnit::Kcal).unwrap_err();
        assert_eq!(err.nutrient, Nutrient::Carbs);
        assert_eq!(err.source, AmountError::Negative);
    }

    #[test]
    fn energy_typed_in_kj_is_converted_to_kcal_and_other_nutrients_are_not() {
        let fields = [(Nutrient::Kcal, "10041,6"), (Nutrient::Protein, "26")];
        let result = normalize_input(&fields, EnergyUnit::Kj).unwrap();
        assert!(close(result.get(Nutrient::Kcal).unwrap(), 2400.0));
        assert_eq!(result.get(Nutrient::Protein), Some(26.0));
    }

    #[test]
    fn clearing_an_existing_nutrient_removes_the_row_instead_of_writing_zero() {
        let existing = amounts(&[(Nutrient::Kcal, 340.0), (Nutrient::Fiber, 5.0)]);
        let edited = normalize_input(
            &[(Nutrient::Kcal, "340"), (Nutrient::Fiber, "")],
            EnergyUnit::Kcal,
        )
        .unwrap();
        assert_eq!(
            diff_amounts(&existing, &edited),
            vec![NutrientChange::Remove {
                nutrient: Nutrient::Fiber
            }]
        );
    }

    #[test]
    fn typing_zero_over_an_existing_value_updates_to_zero_not_removes() {
        let existing = amounts(&[(Nutrient::Fiber, 5.0)]);
        let edited = normalize_input(&[(Nutrient::Fiber, "0")], EnergyUnit::Kcal).unwrap();
        assert_eq!(
            diff_amounts(&existing, &edited),
            vec![NutrientChange::Upsert {
                nutrient: Nutrient::Fiber,
                amount: 0.0
            }]
        );
    }

    #[test]
    fn editing_a_meal_writes_new_and_changed_fields_only() {
        let existing = amounts(&[(Nutrient::Kcal, 340.0), (Nutrient::Protein, 20.0)]);
        let edited = amounts(&[
            (Nutrient::Kcal, 340.0),
            (Nutrient::Protein, 22.0),
            (Nutrient::Carbs, 39.0),
        ]);
        assert_eq!(
            diff_amounts(&existing, &edited),
            vec![
                NutrientChange::Upsert {
                    nutrient: Nutrient::Protein,
                    amount: 22.0
                },
                NutrientChange::Upsert {
                    nutrient: Nutrient::Carbs,
                    amount: 39.0
                },
            ]
        );
        assert!(diff_amounts(&edited, &edited).is_empty());
    }

    #[test]
    fn untouched_empty_fields_of_a_new_meal_write_nothing() {
        let edited = normalize_input(
            &[(Nutrient::Fiber, ""), (Nutrient::Sodium, "")],
            EnergyUnit::Kcal,
        )
        .unwrap();
        assert!(edited.is_empty());
        assert!(diff_amounts(&NutrientAmounts::new(), &edited).is_empty());
    }

    // Refeição salva.

    #[test]
    fn using_a_saved_meal_copies_name_and_nutrients_and_keeps_absent_ones_absent() {
        let saved = SavedMeal {
            id: SavedMealId(2),
            name: "Pós-treino".to_string(),
            nutrients: amounts(&[(Nutrient::Kcal, 380.0), (Nutrient::Protein, 35.0)]),
        };
        let draft = MealDraft::from_saved(&saved, t(17, 5));
        assert_eq!(draft.saved_meal_id, Some(SavedMealId(2)));
        assert_eq!(draft.name, "Pós-treino");
        assert_eq!(draft.time, t(17, 5));
        assert_eq!(draft.nutrients, saved.nutrients);
        assert_eq!(draft.nutrients.get(Nutrient::Carbs), None);
    }

    #[test]
    fn editing_the_copy_does_not_change_the_saved_meal() {
        let saved = SavedMeal {
            id: SavedMealId(1),
            name: "Café padrão".to_string(),
            nutrients: amounts(&[(Nutrient::Kcal, 420.0)]),
        };
        let mut draft = MealDraft::from_saved(&saved, t(8, 0));
        draft.nutrients.set(Nutrient::Kcal, 500.0).unwrap();
        draft.nutrients.set(Nutrient::Fat, 10.0).unwrap();
        assert_eq!(saved.nutrients.get(Nutrient::Kcal), Some(420.0));
        assert_eq!(saved.nutrients.get(Nutrient::Fat), None);
    }

    #[test]
    fn nutrient_keys_round_trip() {
        for nutrient in Nutrient::ALL {
            assert_eq!(Nutrient::parse(nutrient.as_str()), Some(nutrient));
        }
        assert_eq!(Nutrient::parse("protein"), Some(Nutrient::Protein));
        assert_eq!(Nutrient::parse("calcium"), None);
    }

    #[test]
    fn energy_totals_display_in_kj_without_changing_stored_kcal() {
        let summary = summarize_day(&seed_meals(), today());
        let kcal = summary.total(Nutrient::Kcal).unwrap();
        assert!((units::kcal_to_kj(kcal) - 6192.32).abs() < 1e-9);
        assert_eq!(kcal, 1480.0);
    }
}
