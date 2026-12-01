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

// --- Tela Alimentação ---

/// Dias da barra "Últimos 7 dias", terminando hoje.
pub const WEEK_DAYS: u64 = 7;
/// Dias anteriores a hoje que o Histórico olha.
pub const HISTORY_DAYS: u64 = 7;
/// Quantos nutrientes o resumo de uma linha do Histórico mostra, no máximo.
pub const HISTORY_HIGHLIGHT_COUNT: usize = 2;
/// Ordem de prioridade dos nutrientes do resumo do Histórico (PROVISÓRIO, A8).
pub const HISTORY_HIGHLIGHT_PRIORITY: [Nutrient; 4] = [
    Nutrient::Protein,
    Nutrient::Carbs,
    Nutrient::Fat,
    Nutrient::Fiber,
];
/// A escala do gráfico semanal é a meta de kcal vezes esta folga (2.400 vira 2.800, como no
/// `.dc.html`) ou o maior dia, o que for maior.
const CHART_HEADROOM: f64 = 7.0 / 6.0;

/// Anel de calorias do dia.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KcalRing {
    /// Preenchimento de 0 a 1. Sem kcal informada ou sem meta o anel fica vazio (A4);
    /// na meta ou acima dela, cheio (A6).
    pub fraction: f64,
    /// kcal que faltam para a meta. `None` sem kcal informada ou sem meta (A4); 0 na meta
    /// ou acima dela (A6). Zero digitado é kcal informada: falta a meta inteira.
    pub remaining: Option<f64>,
}

/// Anel de calorias e o que resta, a partir do total do dia (`None` = nenhuma refeição
/// informou kcal, ausência e não zero) e da meta de kcal.
pub fn kcal_ring(total: Option<f64>, goal: Option<KcalGoals>) -> KcalRing {
    match (total, goal) {
        (Some(total), Some(goal)) => KcalRing {
            fraction: (total / goal.ideal()).clamp(0.0, 1.0),
            remaining: Some((goal.ideal() - total).max(0.0)),
        },
        (Some(_), None) | (None, Some(_)) | (None, None) => KcalRing {
            fraction: 0.0,
            remaining: None,
        },
    }
}

/// Texto da nota de cobertura: `Informadas em 2 de 3 refeições. Fora deste total: Lanche.`
/// `omitted` traz os nomes das refeições que ficaram de fora, na ordem de horário; com
/// várias, `Lanche e Jantar` e `Lanche, Ceia e Jantar` (PROVISÓRIO, A3). Sem nomes, só a
/// primeira frase.
pub fn coverage_note_text(note: CoverageNote, omitted: &[&str]) -> String {
    let mut text = format!(
        "Informadas em {} de {} refeições.",
        note.informed, note.in_day
    );
    let names = match omitted {
        [] => None,
        [only] => Some((*only).to_owned()),
        [head @ .., last] => Some(format!("{} e {}", head.join(", "), last)),
    };
    if let Some(names) = names {
        text.push_str(" Fora deste total: ");
        text.push_str(&names);
        text.push('.');
    }
    text
}

/// O que o cartão de refeição salva mostra no subtítulo (PROVISÓRIO, A10).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SavedMealSummary {
    /// kcal da refeição salva; `None` se não foi informada.
    pub kcal: Option<f64>,
    /// Nutrientes informados além de kcal (zero digitado conta).
    pub other_nutrients: usize,
}

pub fn saved_meal_summary(nutrients: &NutrientAmounts) -> SavedMealSummary {
    let kcal = nutrients.get(Nutrient::Kcal);
    SavedMealSummary {
        kcal,
        other_nutrients: nutrients.len().saturating_sub(usize::from(kcal.is_some())),
    }
}

/// Um dia da barra "Últimos 7 dias".
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KcalDay {
    pub date: NaiveDate,
    /// `None` = nenhuma refeição do dia informou kcal: sem barra, e fora da média.
    pub kcal: Option<f64>,
    /// Altura da barra em relação ao topo da escala, de 0 a 1 (0 sem kcal).
    pub fraction: f64,
    /// Total acima da meta de kcal.
    pub above_goal: bool,
    /// Hoje: o dia em andamento.
    pub is_today: bool,
}

/// Os 7 dias terminando hoje, com a média dos dias fechados.
#[derive(Debug, Clone, PartialEq)]
pub struct KcalWeek {
    /// Do mais antigo (há 6 dias) até hoje.
    pub days: Vec<KcalDay>,
    /// Média das kcal dos dias fechados (sem hoje) que informaram kcal; `None` se nenhum
    /// (PROVISÓRIO, A11).
    pub average: Option<f64>,
    /// Posição da linha de meta em relação ao topo da escala, de 0 a 1 (0 sem meta).
    pub goal_fraction: f64,
}

/// Últimos 7 dias a partir dos totais diários de kcal (`kcal_totals_between`: só dias com
/// kcal informada). Dia fora da janela é ignorado.
pub fn kcal_week(
    totals: &[(NaiveDate, f64)],
    today: NaiveDate,
    goal: Option<KcalGoals>,
) -> KcalWeek {
    let goal_kcal = goal.map(KcalGoals::ideal);
    let kcal_of = |date: NaiveDate| {
        totals
            .iter()
            .find(|(day, _)| *day == date)
            .map(|(_, kcal)| *kcal)
    };
    let dated: Vec<(NaiveDate, Option<f64>)> = (0..WEEK_DAYS)
        .rev()
        .filter_map(|back| today.checked_sub_days(chrono::Days::new(back)))
        .map(|date| (date, kcal_of(date)))
        .collect();

    let tallest = dated
        .iter()
        .filter_map(|(_, kcal)| *kcal)
        .fold(0.0_f64, f64::max);
    let chart_max = goal_kcal.map_or(tallest, |goal| (goal * CHART_HEADROOM).max(tallest));
    let share = |kcal: f64| {
        if chart_max > 0.0 {
            (kcal / chart_max).clamp(0.0, 1.0)
        } else {
            0.0
        }
    };

    let closed: Vec<f64> = dated
        .iter()
        .filter(|(date, _)| *date < today)
        .filter_map(|(_, kcal)| *kcal)
        .collect();
    let average = if closed.is_empty() {
        None
    } else {
        Some(closed.iter().sum::<f64>() / closed.len() as f64)
    };

    KcalWeek {
        days: dated
            .into_iter()
            .map(|(date, kcal)| KcalDay {
                date,
                kcal,
                fraction: kcal.map_or(0.0, share),
                above_goal: matches!((kcal, goal_kcal), (Some(kcal), Some(goal)) if kcal > goal),
                is_today: date == today,
            })
            .collect(),
        average,
        goal_fraction: goal_kcal.map_or(0.0, share),
    }
}

/// Uma linha do Histórico: um dia anterior a hoje com refeição.
#[derive(Debug, Clone, PartialEq)]
pub struct HistoryDay {
    pub date: NaiveDate,
    /// Refeições do dia, inclusive as que não informaram nada.
    pub meals: usize,
    /// Até dois nutrientes informados no dia, por prioridade P, C, G, F, com o total.
    pub highlights: Vec<(Nutrient, f64)>,
    /// Total de kcal do dia; `None` se nenhuma refeição informou kcal.
    pub kcal: Option<f64>,
}

/// Histórico (PROVISÓRIO, A8): os dias dos `HISTORY_DAYS` anteriores a hoje que têm
/// refeição, do mais recente para o mais antigo. Hoje não entra.
pub fn meal_history(meals: &[Meal], today: NaiveDate) -> Vec<HistoryDay> {
    let Some(first) = today.checked_sub_days(chrono::Days::new(HISTORY_DAYS)) else {
        return Vec::new();
    };
    let mut dates: Vec<NaiveDate> = meals
        .iter()
        .map(|meal| meal.date)
        .filter(|date| *date >= first && *date < today)
        .collect();
    dates.sort_unstable_by(|a, b| b.cmp(a));
    dates.dedup();

    dates
        .into_iter()
        .map(|date| {
            let summary = summarize_day(meals, date);
            let highlights = HISTORY_HIGHLIGHT_PRIORITY
                .into_iter()
                .filter_map(|nutrient| summary.total(nutrient).map(|total| (nutrient, total)))
                .take(HISTORY_HIGHLIGHT_COUNT)
                .collect();
            HistoryDay {
                date,
                meals: summary.meals_in_day,
                highlights,
                kcal: summary.total(Nutrient::Kcal),
            }
        })
        .collect()
}

// --- Sheet Nova refeição ---

/// Erro de um campo do formulário de refeição. A UI mostra uma mensagem curta sob o
/// campo: `Informe o nome`, `Horário inválido`, `Valor inválido` (PROVISÓRIO, S1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum MealFieldError {
    #[error("informe o nome")]
    EmptyName,
    #[error("horário inválido")]
    InvalidTime,
    #[error("valor inválido")]
    InvalidAmount,
}

/// Nome da refeição: obrigatório, sem espaços nas pontas (PROVISÓRIO, S1).
pub fn parse_meal_name(raw: &str) -> Result<String, MealFieldError> {
    let name = raw.trim();
    if name.is_empty() {
        Err(MealFieldError::EmptyName)
    } else {
        Ok(name.to_string())
    }
}

/// Horário `HH:MM` (ou `H:MM`), de 00:00 a 23:59 (PROVISÓRIO, S1).
pub fn parse_meal_time(raw: &str) -> Result<NaiveTime, MealFieldError> {
    let (hour, minute) = raw
        .trim()
        .split_once(':')
        .ok_or(MealFieldError::InvalidTime)?;
    let only_digits = |part: &str, lengths: std::ops::RangeInclusive<usize>| {
        lengths.contains(&part.len()) && part.chars().all(|c| c.is_ascii_digit())
    };
    if !only_digits(hour, 1..=2) || !only_digits(minute, 2..=2) {
        return Err(MealFieldError::InvalidTime);
    }
    let (Ok(hour), Ok(minute)) = (hour.parse::<u32>(), minute.parse::<u32>()) else {
        return Err(MealFieldError::InvalidTime);
    };
    NaiveTime::from_hms_opt(hour, minute, 0).ok_or(MealFieldError::InvalidTime)
}

/// Refeição validada, pronta para gravar. Campo vazio não está em `nutrients`.
#[derive(Debug, Clone, PartialEq)]
pub struct MealFormValues {
    pub name: String,
    pub time: NaiveTime,
    pub nutrients: NutrientAmounts,
}

/// Campos inválidos do formulário, todos de uma vez (a UI marca cada um).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MealFormErrors {
    pub name: Option<MealFieldError>,
    pub time: Option<MealFieldError>,
    /// Nutrientes com texto inválido (não numérico ou negativo), na ordem recebida.
    pub amounts: Vec<Nutrient>,
}

impl MealFormErrors {
    pub fn is_empty(&self) -> bool {
        self.name.is_none() && self.time.is_none() && self.amounts.is_empty()
    }

    pub fn has_amount_error(&self, nutrient: Nutrient) -> bool {
        self.amounts.contains(&nutrient)
    }
}

/// Valida o formulário do sheet. Campo de nutriente vazio é ausência (sem linha),
/// zero digitado é valor, vírgula ou ponto valem como decimal e negativo é rejeitado.
/// Em kJ, a energia digitada é convertida para kcal (PROVISÓRIO, S1; regra central em
/// `normalize_input`). Refeição sem nenhum nutriente é válida (PROVISÓRIO, S2).
pub fn validate_meal_form(
    name: &str,
    time: &str,
    fields: &[(Nutrient, &str)],
    energy: EnergyUnit,
) -> Result<MealFormValues, MealFormErrors> {
    let name = parse_meal_name(name);
    let time = parse_meal_time(time);
    let mut errors = MealFormErrors {
        name: name.as_ref().err().copied(),
        time: time.as_ref().err().copied(),
        amounts: Vec::new(),
    };
    let mut nutrients = NutrientAmounts::new();
    for &(nutrient, raw) in fields {
        let amount = normalize_input(&[(nutrient, raw)], energy)
            .ok()
            .map(|parsed| parsed.get(nutrient));
        match amount {
            Some(Some(value)) => {
                if nutrients.set(nutrient, value).is_err() {
                    errors.amounts.push(nutrient);
                }
            }
            Some(None) => {}
            None => errors.amounts.push(nutrient),
        }
    }
    match (name, time) {
        (Ok(name), Ok(time)) if errors.amounts.is_empty() => Ok(MealFormValues {
            name,
            time,
            nutrients,
        }),
        _ => Err(errors),
    }
}

impl Nutrient {
    /// Nutrientes extras: fora dos cinco campos fixos do sheet (`nutrient_def.builtin = 0`),
    /// na ordem do catálogo. "Outro nutriente" acrescenta o próximo (PROVISÓRIO, S6).
    pub const EXTRAS: [Nutrient; 2] = [Nutrient::Sodium, Nutrient::Sugar];

    pub fn is_extra(self) -> bool {
        match self {
            Nutrient::Sodium | Nutrient::Sugar => true,
            Nutrient::Kcal
            | Nutrient::Protein
            | Nutrient::Carbs
            | Nutrient::Fat
            | Nutrient::Fiber => false,
        }
    }
}

/// Próximo nutriente extra ainda não adicionado, na ordem do catálogo. `None` quando
/// todos já estão no formulário (o link "Outro nutriente" some).
pub fn next_extra(added: &[Nutrient]) -> Option<Nutrient> {
    Nutrient::EXTRAS
        .into_iter()
        .find(|extra| !added.contains(extra))
}

/// Total de kcal do dia sem a refeição em edição: desconta o kcal antigo dela para não
/// contar em dobro (PROVISÓRIO, S5). Nunca negativo. `None` = ninguém informou.
pub fn kcal_without_meal(day_total: Option<f64>, replaced: Option<f64>) -> f64 {
    (day_total.unwrap_or(0.0) - replaced.unwrap_or(0.0)).max(0.0)
}

/// Prévia "Depois de adicionar": só soma calorias (PROVISÓRIO, S10).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KcalPreview {
    /// Total do dia sem esta refeição (a camada sólida da barra).
    pub before: f64,
    /// Total do dia com esta refeição. Sem kcal digitado, igual a `before`.
    pub after: f64,
    /// Meta de kcal; `None` sem meta (a barra some).
    pub goal: Option<f64>,
}

impl KcalPreview {
    /// 0 a 1 sobre a meta; `None` sem meta.
    pub fn before_fraction(&self) -> Option<f64> {
        self.fraction_of(self.before)
    }

    pub fn after_fraction(&self) -> Option<f64> {
        self.fraction_of(self.after)
    }

    fn fraction_of(&self, kcal: f64) -> Option<f64> {
        self.goal.map(|goal| (kcal / goal).clamp(0.0, 1.0))
    }
}

/// `before` é o total do dia sem esta refeição; `typed` é o kcal digitado já em kcal
/// (`None` = campo vazio ou inválido: vazio não conta, não vira zero).
pub fn kcal_preview(before: f64, typed: Option<f64>, goal: Option<KcalGoals>) -> KcalPreview {
    KcalPreview {
        before,
        after: before + typed.unwrap_or(0.0),
        goal: goal.map(KcalGoals::ideal),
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

    // --- Tela Alimentação ---

    fn kcal_goal() -> Option<KcalGoals> {
        KcalGoals::from_ideal(2400.0)
    }

    // Anel de calorias (A4, A6).

    #[test]
    fn ring_shows_the_progress_and_what_remains() {
        let ring = kcal_ring(Some(1480.0), kcal_goal());
        assert!(close(ring.fraction, 1480.0 / 2400.0));
        assert_eq!(ring.remaining, Some(920.0));
    }

    #[test]
    fn ring_is_full_and_nothing_remains_above_the_goal() {
        let ring = kcal_ring(Some(2620.0), kcal_goal());
        assert_eq!(ring.fraction, 1.0);
        assert_eq!(ring.remaining, Some(0.0));
    }

    #[test]
    fn ring_is_full_at_exactly_the_goal() {
        let ring = kcal_ring(Some(2400.0), kcal_goal());
        assert_eq!(ring.fraction, 1.0);
        assert_eq!(ring.remaining, Some(0.0));
    }

    #[test]
    fn ring_is_empty_and_remaining_unknown_when_no_meal_informed_kcal() {
        let ring = kcal_ring(None, kcal_goal());
        assert_eq!(ring.fraction, 0.0);
        assert_eq!(ring.remaining, None);
    }

    #[test]
    fn typed_zero_kcal_is_informed_so_the_whole_goal_remains() {
        let ring = kcal_ring(Some(0.0), kcal_goal());
        assert_eq!(ring.fraction, 0.0);
        assert_eq!(ring.remaining, Some(2400.0));
    }

    #[test]
    fn ring_has_no_reference_without_a_kcal_goal() {
        let ring = kcal_ring(Some(1480.0), None);
        assert_eq!(ring.fraction, 0.0);
        assert_eq!(ring.remaining, None);
    }

    // Nota de cobertura com o nome das refeições de fora (A3).

    fn note(informed: usize, in_day: usize) -> CoverageNote {
        CoverageNote { informed, in_day }
    }

    #[test]
    fn coverage_text_names_the_single_meal_left_out() {
        assert_eq!(
            coverage_note_text(note(2, 3), &["Lanche"]),
            "Informadas em 2 de 3 refeições. Fora deste total: Lanche."
        );
    }

    #[test]
    fn coverage_text_joins_two_names_with_e() {
        assert_eq!(
            coverage_note_text(note(2, 4), &["Lanche", "Jantar"]),
            "Informadas em 2 de 4 refeições. Fora deste total: Lanche e Jantar."
        );
    }

    #[test]
    fn coverage_text_joins_three_names_with_commas_and_a_final_e() {
        assert_eq!(
            coverage_note_text(note(1, 4), &["Lanche", "Ceia", "Jantar"]),
            "Informadas em 1 de 4 refeições. Fora deste total: Lanche, Ceia e Jantar."
        );
    }

    #[test]
    fn coverage_text_keeps_the_given_order_and_repeated_names() {
        assert_eq!(
            coverage_note_text(note(1, 3), &["Lanche", "Lanche"]),
            "Informadas em 1 de 3 refeições. Fora deste total: Lanche e Lanche."
        );
    }

    #[test]
    fn coverage_text_without_names_keeps_only_the_first_sentence() {
        assert_eq!(
            coverage_note_text(note(2, 3), &[]),
            "Informadas em 2 de 3 refeições."
        );
    }

    // Subtítulo da refeição salva (A10).

    #[test]
    fn saved_meal_counts_nutrients_beyond_kcal() {
        let summary = saved_meal_summary(&amounts(&[
            (Nutrient::Kcal, 420.0),
            (Nutrient::Protein, 26.0),
            (Nutrient::Carbs, 38.0),
            (Nutrient::Fat, 18.0),
            (Nutrient::Fiber, 5.0),
        ]));
        assert_eq!(summary.kcal, Some(420.0));
        assert_eq!(summary.other_nutrients, 4);
    }

    #[test]
    fn saved_meal_with_kcal_and_one_nutrient() {
        let summary = saved_meal_summary(&amounts(&[
            (Nutrient::Kcal, 380.0),
            (Nutrient::Protein, 35.0),
        ]));
        assert_eq!(summary.kcal, Some(380.0));
        assert_eq!(summary.other_nutrients, 1);
    }

    #[test]
    fn saved_meal_without_kcal_has_no_kcal_and_counts_the_rest() {
        let summary = saved_meal_summary(&amounts(&[
            (Nutrient::Protein, 35.0),
            (Nutrient::Fiber, 0.0),
        ]));
        assert_eq!(summary.kcal, None);
        assert_eq!(summary.other_nutrients, 2, "zero digitado é informado");
    }

    #[test]
    fn saved_meal_with_typed_zero_kcal_still_has_kcal() {
        let summary = saved_meal_summary(&amounts(&[(Nutrient::Kcal, 0.0)]));
        assert_eq!(summary.kcal, Some(0.0));
        assert_eq!(summary.other_nutrients, 0);
    }

    #[test]
    fn empty_saved_meal_has_nothing_to_show() {
        let summary = saved_meal_summary(&NutrientAmounts::new());
        assert_eq!(summary.kcal, None);
        assert_eq!(summary.other_nutrients, 0);
    }

    // Últimos 7 dias (A11).

    fn seed_week_totals() -> Vec<(NaiveDate, f64)> {
        vec![
            (d(2026, 11, 24), 2310.0),
            (d(2026, 11, 25), 2180.0),
            (d(2026, 11, 26), 2450.0),
            (d(2026, 11, 27), 2290.0),
            (d(2026, 11, 28), 2620.0),
            (d(2026, 11, 29), 2110.0),
            (today(), 1480.0),
        ]
    }

    #[test]
    fn week_has_seven_days_ending_today_oldest_first() {
        let week = kcal_week(&seed_week_totals(), today(), kcal_goal());
        let dates: Vec<NaiveDate> = week.days.iter().map(|day| day.date).collect();
        let expected: Vec<NaiveDate> = (24..=30).map(|day| d(2026, 11, day)).collect();
        assert_eq!(dates, expected);
        let flags: Vec<bool> = week.days.iter().map(|day| day.is_today).collect();
        assert_eq!(flags, [false, false, false, false, false, false, true]);
    }

    #[test]
    fn week_marks_only_days_above_the_goal() {
        let week = kcal_week(&seed_week_totals(), today(), kcal_goal());
        let above: Vec<bool> = week.days.iter().map(|day| day.above_goal).collect();
        assert_eq!(above, [false, false, true, false, true, false, false]);
    }

    #[test]
    fn week_average_uses_only_closed_days_with_kcal() {
        let week = kcal_week(&seed_week_totals(), today(), kcal_goal());
        let closed = (2310.0 + 2180.0 + 2450.0 + 2290.0 + 2620.0 + 2110.0) / 6.0;
        assert!(close(week.average.unwrap(), closed), "hoje fica de fora");
    }

    #[test]
    fn week_average_is_unknown_when_only_today_has_kcal() {
        let week = kcal_week(&[(today(), 1480.0)], today(), kcal_goal());
        assert_eq!(week.average, None);
    }

    #[test]
    fn week_average_is_unknown_without_any_kcal() {
        let week = kcal_week(&[], today(), kcal_goal());
        assert_eq!(week.average, None);
        assert!(week.days.iter().all(|day| day.kcal.is_none()));
    }

    #[test]
    fn week_day_without_kcal_has_no_bar_and_stays_out_of_the_average() {
        let totals = [(d(2026, 11, 27), 2000.0), (d(2026, 11, 29), 2200.0)];
        let week = kcal_week(&totals, today(), kcal_goal());
        assert_eq!(week.days[0].kcal, None);
        assert_eq!(week.days[0].fraction, 0.0);
        assert!(!week.days[0].above_goal);
        assert!(close(week.average.unwrap(), 2100.0));
    }

    #[test]
    fn week_average_counts_a_closed_day_with_typed_zero() {
        let totals = [(d(2026, 11, 28), 0.0), (d(2026, 11, 29), 2000.0)];
        let week = kcal_week(&totals, today(), kcal_goal());
        assert_eq!(week.days[4].kcal, Some(0.0));
        assert!(close(week.average.unwrap(), 1000.0));
    }

    #[test]
    fn week_ignores_totals_outside_the_window() {
        let totals = [(d(2026, 11, 23), 5000.0), (d(2026, 12, 1), 5000.0)];
        let week = kcal_week(&totals, today(), kcal_goal());
        assert!(week.days.iter().all(|day| day.kcal.is_none()));
        assert_eq!(week.average, None);
    }

    #[test]
    fn week_scale_leaves_headroom_above_the_goal() {
        let week = kcal_week(&seed_week_totals(), today(), kcal_goal());
        // Escala 2400 × 7/6 = 2800.
        assert!(close(week.days[4].fraction, 2620.0 / 2800.0));
        assert!(close(week.goal_fraction, 2400.0 / 2800.0));
    }

    #[test]
    fn week_scale_follows_the_tallest_day_above_the_headroom() {
        let week = kcal_week(&[(d(2026, 11, 28), 3500.0)], today(), kcal_goal());
        assert_eq!(week.days[4].fraction, 1.0);
        assert!(close(week.goal_fraction, 2400.0 / 3500.0));
    }

    #[test]
    fn week_without_goal_has_no_goal_line_and_no_day_above_it() {
        let week = kcal_week(&seed_week_totals(), today(), None);
        assert_eq!(week.goal_fraction, 0.0);
        assert!(week.days.iter().all(|day| !day.above_goal));
        assert_eq!(week.days[4].fraction, 1.0, "o maior dia define a escala");
    }

    // Histórico (A8).

    fn history_meal(id: i64, day: u32, pairs: &[(Nutrient, f64)]) -> Meal {
        meal(id, d(2026, 11, day), t(12, 0), pairs)
    }

    #[test]
    fn history_lists_previous_days_with_meals_newest_first() {
        let meals = vec![
            history_meal(1, 27, &[(Nutrient::Kcal, 2290.0)]),
            history_meal(2, 29, &[(Nutrient::Kcal, 2110.0)]),
            meal(3, today(), t(8, 0), &[(Nutrient::Kcal, 420.0)]),
            history_meal(4, 29, &[(Nutrient::Kcal, 500.0)]),
        ];
        let history = meal_history(&meals, today());
        let dates: Vec<NaiveDate> = history.iter().map(|day| day.date).collect();
        assert_eq!(
            dates,
            [d(2026, 11, 29), d(2026, 11, 27)],
            "hoje fica de fora"
        );
        assert_eq!(history[0].meals, 2);
        assert_eq!(history[0].kcal, Some(2610.0));
        assert_eq!(history[1].meals, 1);
    }

    #[test]
    fn history_covers_the_seven_days_before_today_only() {
        let meals = vec![
            history_meal(1, 22, &[(Nutrient::Kcal, 1000.0)]),
            history_meal(2, 23, &[(Nutrient::Kcal, 2000.0)]),
        ];
        let history = meal_history(&meals, today());
        let dates: Vec<NaiveDate> = history.iter().map(|day| day.date).collect();
        assert_eq!(dates, [d(2026, 11, 23)], "dia 22 é o oitavo antes de hoje");
    }

    #[test]
    fn history_is_empty_without_previous_meals() {
        let meals = vec![meal(1, today(), t(8, 0), &[(Nutrient::Kcal, 420.0)])];
        assert!(meal_history(&meals, today()).is_empty());
        assert!(meal_history(&[], today()).is_empty());
    }

    #[test]
    fn history_highlights_the_first_two_informed_of_p_c_g_f() {
        use Nutrient::{Carbs, Fat, Fiber, Kcal, Protein};
        let meals = vec![
            history_meal(
                1,
                29,
                &[
                    (Kcal, 2110.0),
                    (Protein, 138.0),
                    (Carbs, 240.0),
                    (Fat, 60.0),
                ],
            ),
            history_meal(
                2,
                28,
                &[(Kcal, 2620.0), (Protein, 151.0), (Fat, 92.0), (Fiber, 12.0)],
            ),
            history_meal(3, 27, &[(Kcal, 2290.0), (Carbs, 262.0), (Fiber, 9.0)]),
            history_meal(4, 26, &[(Kcal, 1900.0), (Fiber, 9.0)]),
        ];
        let history = meal_history(&meals, today());
        assert_eq!(history[0].highlights, [(Protein, 138.0), (Carbs, 240.0)]);
        assert_eq!(history[1].highlights, [(Protein, 151.0), (Fat, 92.0)]);
        assert_eq!(history[2].highlights, [(Carbs, 262.0), (Fiber, 9.0)]);
        assert_eq!(history[3].highlights, [(Fiber, 9.0)]);
    }

    #[test]
    fn history_highlights_sum_meals_and_ignore_extras_and_absent_macros() {
        use Nutrient::{Carbs, Kcal, Protein, Sodium, Sugar};
        let meals = vec![
            history_meal(1, 29, &[(Kcal, 700.0), (Protein, 30.0), (Sodium, 800.0)]),
            history_meal(2, 29, &[(Kcal, 600.0), (Protein, 20.0), (Sugar, 12.0)]),
            history_meal(3, 28, &[(Kcal, 500.0), (Sodium, 700.0), (Sugar, 10.0)]),
        ];
        let history = meal_history(&meals, today());
        assert_eq!(history[0].highlights, [(Protein, 50.0)]);
        assert!(history[1].highlights.is_empty());
        assert!(
            history
                .iter()
                .all(|day| day.highlights.iter().all(|(n, _)| *n != Carbs))
        );
    }

    #[test]
    fn history_total_kcal_is_absent_unless_a_meal_informed_it() {
        let meals = vec![
            history_meal(1, 29, &[(Nutrient::Protein, 30.0)]),
            history_meal(2, 28, &[(Nutrient::Kcal, 0.0)]),
            history_meal(3, 27, &[]),
        ];
        let history = meal_history(&meals, today());
        assert_eq!(history[0].kcal, None);
        assert_eq!(history[1].kcal, Some(0.0), "zero digitado é informado");
        assert_eq!(history[2].kcal, None);
        assert_eq!(history[2].meals, 1, "refeição sem nada ainda conta");
    }

    // --- Sheet Nova refeição ---

    fn form_fields<'a>(pairs: &[(Nutrient, &'a str)]) -> Vec<(Nutrient, &'a str)> {
        pairs.to_vec()
    }

    // Nome (S1).

    #[test]
    fn meal_name_is_required_and_trimmed() {
        assert_eq!(parse_meal_name("  Almoço  "), Ok("Almoço".to_string()));
        assert_eq!(parse_meal_name(""), Err(MealFieldError::EmptyName));
        assert_eq!(parse_meal_name("   \t"), Err(MealFieldError::EmptyName));
    }

    // Horário (S1).

    #[test]
    fn meal_time_accepts_every_minute_of_the_day() {
        assert_eq!(parse_meal_time("00:00"), Ok(t(0, 0)));
        assert_eq!(parse_meal_time("20:05"), Ok(t(20, 5)));
        assert_eq!(parse_meal_time("23:59"), Ok(t(23, 59)));
        assert_eq!(parse_meal_time(" 07:30 "), Ok(t(7, 30)));
    }

    #[test]
    fn meal_time_accepts_a_single_digit_hour() {
        assert_eq!(parse_meal_time("7:30"), Ok(t(7, 30)));
    }

    #[test]
    fn meal_time_rejects_what_is_not_a_clock_time() {
        for raw in [
            "", "24:00", "23:60", "12", "12:5", "12:345", "ab:cd", "1:2:3", "12h30", "-1:30",
            "+1:30", "12:30pm", ":30", "12:",
        ] {
            assert_eq!(
                parse_meal_time(raw),
                Err(MealFieldError::InvalidTime),
                "entrada {raw:?}"
            );
        }
    }

    // Formulário inteiro (S1, S2).

    #[test]
    fn form_with_only_name_and_time_is_valid_and_has_no_nutrients() {
        let fields = form_fields(&[
            (Nutrient::Kcal, ""),
            (Nutrient::Protein, "  "),
            (Nutrient::Fiber, ""),
        ]);
        let values = validate_meal_form("Lanche", "16:00", &fields, EnergyUnit::Kcal).unwrap();
        assert_eq!(values.name, "Lanche");
        assert_eq!(values.time, t(16, 0));
        assert!(values.nutrients.is_empty(), "vazio é ausência, não 0");
        assert_eq!(values.nutrients.get(Nutrient::Kcal), None);
    }

    #[test]
    fn form_keeps_typed_zero_and_comma_decimals() {
        let fields = form_fields(&[
            (Nutrient::Kcal, "610"),
            (Nutrient::Protein, "0"),
            (Nutrient::Fat, "22,5"),
            (Nutrient::Fiber, ""),
        ]);
        let values = validate_meal_form("Jantar", "20:00", &fields, EnergyUnit::Kcal).unwrap();
        assert_eq!(values.nutrients.get(Nutrient::Kcal), Some(610.0));
        assert_eq!(values.nutrients.get(Nutrient::Protein), Some(0.0));
        assert_eq!(values.nutrients.get(Nutrient::Fat), Some(22.5));
        assert_eq!(values.nutrients.get(Nutrient::Fiber), None);
        assert_eq!(values.nutrients.len(), 3);
    }

    #[test]
    fn form_trims_the_name() {
        let values = validate_meal_form("  Jantar ", "20:00", &[], EnergyUnit::Kcal).unwrap();
        assert_eq!(values.name, "Jantar");
    }

    #[test]
    fn form_reports_every_invalid_field_at_once() {
        let fields = form_fields(&[
            (Nutrient::Kcal, "abc"),
            (Nutrient::Protein, "20"),
            (Nutrient::Carbs, "-3"),
            (Nutrient::Sodium, "1,2,3"),
        ]);
        let errors = validate_meal_form("", "25:00", &fields, EnergyUnit::Kcal).unwrap_err();
        assert_eq!(errors.name, Some(MealFieldError::EmptyName));
        assert_eq!(errors.time, Some(MealFieldError::InvalidTime));
        assert_eq!(
            errors.amounts,
            [Nutrient::Kcal, Nutrient::Carbs, Nutrient::Sodium]
        );
        assert!(!errors.is_empty());
        assert!(errors.has_amount_error(Nutrient::Carbs));
        assert!(!errors.has_amount_error(Nutrient::Protein));
    }

    #[test]
    fn form_rejects_a_negative_amount_but_not_the_rest() {
        let fields = form_fields(&[(Nutrient::Fat, "-0,5")]);
        let errors = validate_meal_form("Ovo", "08:00", &fields, EnergyUnit::Kcal).unwrap_err();
        assert_eq!(errors.name, None);
        assert_eq!(errors.time, None);
        assert_eq!(errors.amounts, [Nutrient::Fat]);
    }

    #[test]
    fn form_converts_kcal_typed_in_kj_and_leaves_other_nutrients_alone() {
        let fields = form_fields(&[(Nutrient::Kcal, "10041,6"), (Nutrient::Protein, "26")]);
        let values = validate_meal_form("Almoço", "12:30", &fields, EnergyUnit::Kj).unwrap();
        assert!(close(values.nutrients.get(Nutrient::Kcal).unwrap(), 2400.0));
        assert_eq!(values.nutrients.get(Nutrient::Protein), Some(26.0));
    }

    #[test]
    fn valid_form_has_no_errors_to_report() {
        assert!(MealFormErrors::default().is_empty());
    }

    // Outro nutriente (S6).

    #[test]
    fn extras_are_the_catalog_nutrients_outside_the_five_fixed_fields() {
        assert_eq!(Nutrient::EXTRAS, [Nutrient::Sodium, Nutrient::Sugar]);
        for nutrient in Nutrient::EXTRAS {
            assert!(nutrient.is_extra());
        }
        for nutrient in [
            Nutrient::Kcal,
            Nutrient::Protein,
            Nutrient::Carbs,
            Nutrient::Fat,
            Nutrient::Fiber,
        ] {
            assert!(!nutrient.is_extra());
        }
    }

    #[test]
    fn next_extra_follows_the_catalog_order() {
        assert_eq!(next_extra(&[]), Some(Nutrient::Sodium));
        assert_eq!(next_extra(&[Nutrient::Sodium]), Some(Nutrient::Sugar));
        assert_eq!(
            next_extra(&[Nutrient::Sodium, Nutrient::Sugar]),
            None,
            "sem mais extras o link some"
        );
    }

    #[test]
    fn next_extra_fills_the_gap_left_by_a_removed_one() {
        assert_eq!(next_extra(&[Nutrient::Sugar]), Some(Nutrient::Sodium));
    }

    #[test]
    fn next_extra_ignores_the_fixed_nutrients() {
        assert_eq!(
            next_extra(&[Nutrient::Kcal, Nutrient::Protein]),
            Some(Nutrient::Sodium)
        );
    }

    // Prévia "Depois de adicionar" (S5, S10).

    #[test]
    fn day_total_without_the_edited_meal_discounts_its_old_kcal() {
        assert_eq!(kcal_without_meal(Some(2090.0), Some(610.0)), 1480.0);
        assert_eq!(kcal_without_meal(Some(2090.0), None), 2090.0);
        assert_eq!(kcal_without_meal(None, None), 0.0);
    }

    #[test]
    fn day_total_without_the_edited_meal_never_goes_negative() {
        assert_eq!(kcal_without_meal(Some(100.0), Some(610.0)), 0.0);
        assert_eq!(kcal_without_meal(None, Some(610.0)), 0.0);
    }

    fn sheet_goal() -> Option<KcalGoals> {
        KcalGoals::from_ideal(2400.0)
    }

    #[test]
    fn preview_matches_the_design_example() {
        let preview = kcal_preview(1480.0, Some(610.0), sheet_goal());
        assert_eq!(preview.before, 1480.0);
        assert_eq!(preview.after, 2090.0);
        assert_eq!(preview.goal, Some(2400.0));
        assert!(close(preview.before_fraction().unwrap(), 1480.0 / 2400.0));
        assert!(close(preview.after_fraction().unwrap(), 2090.0 / 2400.0));
    }

    #[test]
    fn preview_without_kcal_shows_the_current_total_without_addition() {
        let preview = kcal_preview(1480.0, None, sheet_goal());
        assert_eq!(preview.after, 1480.0);
        assert_eq!(preview.after, preview.before);
    }

    #[test]
    fn preview_with_typed_zero_adds_nothing() {
        let preview = kcal_preview(1480.0, Some(0.0), sheet_goal());
        assert_eq!(preview.after, 1480.0);
    }

    #[test]
    fn preview_without_a_kcal_goal_has_totals_and_no_bar() {
        let preview = kcal_preview(1480.0, Some(610.0), None);
        assert_eq!(preview.after, 2090.0);
        assert_eq!(preview.goal, None);
        assert_eq!(preview.before_fraction(), None);
        assert_eq!(preview.after_fraction(), None);
    }

    #[test]
    fn preview_bar_stops_at_full_when_the_goal_is_passed() {
        let preview = kcal_preview(2300.0, Some(500.0), sheet_goal());
        assert_eq!(preview.after, 2800.0);
        assert_eq!(preview.after_fraction(), Some(1.0));
        assert!(close(preview.before_fraction().unwrap(), 2300.0 / 2400.0));
    }

    #[test]
    fn preview_of_an_empty_day_starts_at_zero() {
        let preview = kcal_preview(0.0, Some(300.0), sheet_goal());
        assert_eq!(preview.before_fraction(), Some(0.0));
        assert!(close(preview.after_fraction().unwrap(), 300.0 / 2400.0));
    }
}
