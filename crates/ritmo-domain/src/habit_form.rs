//! Formulário de hábito (criar e editar): regras puras do rascunho. Spec em
//! docs/telas/formulario-de-habito.md.
//!
//! O formulário guarda o que o usuário digita como texto (`FormFields`). Aqui
//! ficam o pré-preenchimento por tipo, as trocas de mecanismo e de recorrência,
//! a leitura de `HH:MM`, `dd/mm/aaaa` e números, e a validação que devolve
//! todos os erros de uma vez (cada um aponta o campo, para a UI desenhar a borda
//! e o texto de erro). Sem UI, sem relógio ("hoje" entra como parâmetro).
//!
//! PROVISÓRIO (plano da onda 2, P-F1 a P-F16): as decisões marcadas abaixo não
//! vêm do design; ver "Divergências / Em aberto" na spec do formulário.

use chrono::{Datelike, NaiveDate, NaiveTime, Timelike};
use thiserror::Error;

use crate::habit::{Category, Frequency, Habit, HabitKind, Tracking, Weekdays};
use crate::ids::SubtaskId;
use crate::lifecycle::{HabitSnapshot, is_singleton_kind};

/// Quantidade de cores do seletor (`habit-color-picker`): o índice vai para
/// `habit.color_index`.
pub const COLOR_COUNT: u8 = 8;

/// Os seis ícones do seletor, na ordem do design: Halter, Chama, Coração, Alvo,
/// Raio, Cronômetro. `habit.icon` guarda o nome do arquivo em `assets/icons`,
/// sem `.svg`.
///
/// PROVISÓRIO (P-F16): Halter e Alvo reaproveitam `cat-workout` e `cat-generic`
/// (mesmos traços do design); Coração, Raio e Cronômetro são arquivos novos
/// (`heart`, `zap`, `timer`), com os traços do `HabitForm.dc.html`.
pub const ICON_CHOICES: [&str; 6] = [
    "cat-workout",
    "flame",
    "heart",
    "cat-generic",
    "zap",
    "timer",
];

/// Posição do ícone no seletor, se ele for um dos seis.
pub fn icon_choice_index(icon: &str) -> Option<usize> {
    ICON_CHOICES.iter().position(|choice| *choice == icon)
}

/// Campo do formulário a que um erro se refere.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum FormField {
    Name,
    Subtasks,
    Step,
    Unit,
    GoalMin,
    GoalIdeal,
    Weekdays,
    MonthDays,
    Time,
    StartDate,
    EndDate,
}

/// Regra violada no formulário. A mensagem é o texto mostrado sob o campo
/// (sugestões da spec e plano P-F9).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum FormError {
    #[error("Dê um nome ao hábito.")]
    EmptyName,
    #[error("Adicione ao menos um exercício.")]
    NoSubtasks,
    #[error("Informe um valor maior que zero.")]
    StepNotPositive,
    #[error("Informe a unidade.")]
    MissingUnit,
    #[error("Informe a meta ideal.")]
    MissingGoalIdeal,
    #[error("Informe um valor maior que zero.")]
    GoalMinNotPositive,
    #[error("A meta mínima não pode passar da ideal.")]
    MinAboveIdeal,
    #[error("Escolha ao menos um dia da semana.")]
    NoWeekdays,
    #[error("Escolha ao menos um dia do mês.")]
    NoMonthDays,
    #[error("Informe um dia de 1 a 31.")]
    InvalidMonthDay,
    #[error("Use o formato HH:MM.")]
    InvalidTime,
    #[error("Informe a data de início.")]
    MissingStart,
    #[error("Use o formato dd/mm/aaaa.")]
    InvalidStart,
    #[error("Use o formato dd/mm/aaaa.")]
    InvalidEnd,
    #[error("O término não pode ser antes do início.")]
    EndBeforeStart,
}

impl FormError {
    /// Campo que recebe a borda e a mensagem.
    pub fn field(self) -> FormField {
        match self {
            FormError::EmptyName => FormField::Name,
            FormError::NoSubtasks => FormField::Subtasks,
            FormError::StepNotPositive => FormField::Step,
            FormError::MissingUnit => FormField::Unit,
            FormError::MissingGoalIdeal => FormField::GoalIdeal,
            FormError::GoalMinNotPositive | FormError::MinAboveIdeal => FormField::GoalMin,
            FormError::NoWeekdays => FormField::Weekdays,
            FormError::NoMonthDays | FormError::InvalidMonthDay => FormField::MonthDays,
            FormError::InvalidTime => FormField::Time,
            FormError::MissingStart | FormError::InvalidStart => FormField::StartDate,
            FormError::InvalidEnd | FormError::EndBeforeStart => FormField::EndDate,
        }
    }
}

// ---------------------------------------------------------------- leitura

/// Lê `HH:MM` (hora com 1 ou 2 dígitos, minuto com 2).
pub fn parse_time(text: &str) -> Option<NaiveTime> {
    let (hour, minute) = text.trim().split_once(':')?;
    let digits = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
    if !(1..=2).contains(&hour.len()) || minute.len() != 2 || !digits(hour) || !digits(minute) {
        return None;
    }
    NaiveTime::from_hms_opt(hour.parse().ok()?, minute.parse().ok()?, 0)
}

/// `HH:MM`.
pub fn format_time(time: NaiveTime) -> String {
    format!("{:02}:{:02}", time.hour(), time.minute())
}

/// Lê `dd/mm/aaaa` (dia e mês com 1 ou 2 dígitos, ano com 4).
pub fn parse_date(text: &str) -> Option<NaiveDate> {
    let mut parts = text.trim().split('/');
    let (day, month, year) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() {
        return None;
    }
    let digits = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
    if !(1..=2).contains(&day.len())
        || !(1..=2).contains(&month.len())
        || year.len() != 4
        || !digits(day)
        || !digits(month)
        || !digits(year)
    {
        return None;
    }
    NaiveDate::from_ymd_opt(year.parse().ok()?, month.parse().ok()?, day.parse().ok()?)
}

/// `dd/mm/aaaa`.
pub fn format_date(date: NaiveDate) -> String {
    format!("{:02}/{:02}/{:04}", date.day(), date.month(), date.year())
}

/// Grupos de milhar com ponto (`3.000`, `1.250.000`): primeiro grupo de 1 a 3
/// dígitos sem zero à esquerda, os demais com exatamente 3.
fn is_thousands_grouped(text: &str) -> bool {
    let mut groups = text.split('.');
    let Some(first) = groups.next() else {
        return false;
    };
    let digits = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
    if !(1..=3).contains(&first.len()) || first.starts_with('0') || !digits(first) {
        return false;
    }
    let rest: Vec<&str> = groups.collect();
    !rest.is_empty() && rest.iter().all(|g| g.len() == 3 && digits(g))
}

/// Lê um número digitado: vírgula ou ponto como separador decimal, nunca
/// negativo. PROVISÓRIO: ponto em grupos de três dígitos (`3.000`) vale como
/// separador de milhar, porque a interface exibe `3.000 ml`; `2.5` e `0.125`
/// continuam decimais.
pub fn parse_decimal(text: &str) -> Option<f64> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let normalized = if is_thousands_grouped(text) {
        text.replace('.', "")
    } else {
        text.replace(',', ".")
    };
    let well_formed = normalized.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        && normalized.matches('.').count() <= 1
        && normalized.bytes().any(|b| b.is_ascii_digit());
    if !well_formed {
        return None;
    }
    normalized.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Número para o campo de texto: inteiro sem casas, decimal com vírgula.
pub fn format_number(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e15 {
        format!("{}", value as i64)
    } else {
        format!("{value}").replace('.', ",")
    }
}

/// Dia do mês digitado em `+ dia` (1 a 31).
pub fn parse_month_day(text: &str) -> Result<u8, FormError> {
    let text = text.trim();
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(FormError::InvalidMonthDay);
    }
    match text.parse::<u8>() {
        Ok(day) if (1..=31).contains(&day) => Ok(day),
        Ok(_) | Err(_) => Err(FormError::InvalidMonthDay),
    }
}

// ------------------------------------------------------ tipo e mecanismo

/// Pré-preenchimento de um tipo (tabela "Pré-preenchimento por tipo" da spec).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KindDefaults {
    pub category: Category,
    pub tracking: Tracking,
    pub unit: &'static str,
    pub step: &'static str,
    pub goal_min: &'static str,
    pub goal_ideal: &'static str,
    /// `habit.icon`: `cat-<categoria>`, como no seed.
    pub icon: &'static str,
    /// Cor da categoria no seletor, como no seed (índice de `habit-color-picker`).
    pub color_index: u8,
}

/// PROVISÓRIO: só a hidratação traz meta (3000 ml, §5.8 e D4) e passo (250 ml,
/// P-F8). Metas dos outros tipos são exemplos do design, não padrões: começam
/// vazias. Ícone e cor iniciais seguem o seed (`cat-<tipo>` e a cor da categoria).
pub fn kind_defaults(kind: HabitKind) -> KindDefaults {
    let base = KindDefaults {
        category: kind,
        tracking: Tracking::Checkbox,
        unit: "",
        step: "",
        goal_min: "",
        goal_ideal: "",
        icon: "cat-generic",
        color_index: 2,
    };
    match kind {
        HabitKind::Generic => base,
        HabitKind::Workout => KindDefaults {
            tracking: Tracking::Subtasks,
            icon: "cat-workout",
            color_index: 0,
            ..base
        },
        HabitKind::Food => KindDefaults {
            tracking: Tracking::Quantity,
            unit: "kcal",
            icon: "cat-food",
            color_index: 1,
            ..base
        },
        HabitKind::Water => KindDefaults {
            tracking: Tracking::Counter,
            unit: "ml",
            step: "250",
            goal_ideal: "3000",
            icon: "cat-water",
            color_index: 3,
            ..base
        },
        HabitKind::Reading => KindDefaults {
            tracking: Tracking::Quantity,
            unit: "páginas",
            icon: "cat-reading",
            color_index: 5,
            ..base
        },
        HabitKind::Study => KindDefaults {
            tracking: Tracking::Duration,
            unit: "min",
            icon: "cat-study",
            color_index: 4,
            ..base
        },
        HabitKind::Sleep => KindDefaults {
            tracking: Tracking::Duration,
            unit: "h",
            icon: "cat-sleep",
            color_index: 7,
            ..base
        },
    }
}

/// Unidade e passo sugeridos ao trocar de mecanismo (os exemplos do design:
/// contador `1 vez`, duração `min`). PROVISÓRIO.
fn mechanism_suggestion(tracking: Tracking) -> (&'static str, &'static str) {
    match tracking {
        Tracking::Counter => ("vez", "1"),
        Tracking::Duration => ("min", ""),
        Tracking::Checkbox | Tracking::Subtasks | Tracking::Quantity => ("", ""),
    }
}

/// O mecanismo tem `Valor por registro` e `Unidade`? Alimentação não: o
/// progresso vem das refeições (P-F7).
pub fn has_value_fields(kind: HabitKind, tracking: Tracking) -> bool {
    match tracking {
        Tracking::Counter | Tracking::Duration | Tracking::Quantity => kind != HabitKind::Food,
        Tracking::Checkbox | Tracking::Subtasks => false,
    }
}

/// Água e alimentação têm mecanismo e unidade fixos (os registros de água e
/// refeição dependem deles). PROVISÓRIO.
pub fn tracking_locked(kind: HabitKind) -> bool {
    is_singleton_kind(kind)
}

/// Como os cartões `Meta mínima` e `Meta ideal` aparecem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoalsMode {
    /// Checkbox: os dois mostram `Concluído`.
    Done,
    /// Subtarefas: `N de M`.
    SubtaskCount,
    /// Contador, duração e quantidade: valor e unidade.
    Numeric,
    /// Alimentação: só leitura, vem de `nutrition_goal` (D5, P-F7).
    Nutrition,
}

pub fn goals_mode(kind: HabitKind, tracking: Tracking) -> GoalsMode {
    if kind == HabitKind::Food {
        return GoalsMode::Nutrition;
    }
    match tracking {
        Tracking::Checkbox => GoalsMode::Done,
        Tracking::Subtasks => GoalsMode::SubtaskCount,
        Tracking::Counter | Tracking::Duration | Tracking::Quantity => GoalsMode::Numeric,
    }
}

// --------------------------------------------------------------- rascunho

/// Linha de subtarefa do formulário. `id` presente mantém a subtarefa (e os
/// registros dela) ao editar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubtaskDraft {
    pub id: Option<SubtaskId>,
    pub name: String,
    pub detail: String,
}

impl SubtaskDraft {
    pub fn blank() -> Self {
        SubtaskDraft {
            id: None,
            name: String::new(),
            detail: String::new(),
        }
    }
}

/// O que o usuário digitou e escolheu. Texto fica texto até validar.
#[derive(Debug, Clone, PartialEq)]
pub struct FormFields {
    pub name: String,
    pub description: String,
    /// Fixo pelo cartão do sheet (P-F15): o chip de categoria não o muda.
    pub kind: HabitKind,
    pub category: Category,
    pub icon: String,
    pub color_index: u8,
    pub tracking: Tracking,
    pub subtasks: Vec<SubtaskDraft>,
    pub auto_complete: bool,
    pub step: String,
    pub unit: String,
    pub goal_min: String,
    pub goal_ideal: String,
    pub frequency: Frequency,
    pub weekdays: Weekdays,
    pub month_days: Vec<u8>,
    pub time: String,
    pub start_date: String,
    pub end_date: String,
}

fn text_of(value: Option<f64>) -> String {
    value.map(format_number).unwrap_or_default()
}

/// Diária com dias desmarcados faz a mesma conta que Semanal (programacao.md):
/// vira Semanal para o rótulo não mentir (P-F2).
fn normalized_frequency(frequency: Frequency, weekdays: Weekdays) -> Frequency {
    match frequency {
        Frequency::Daily if weekdays.0 & Weekdays::ALL.0 != Weekdays::ALL.0 => Frequency::Weekly,
        Frequency::Daily | Frequency::Weekly | Frequency::Monthly => frequency,
    }
}

impl FormFields {
    /// Criação, pré-preenchida pelo tipo. Nome e descrição vazios (P-F3),
    /// início hoje (P-F11), diária.
    pub fn for_kind(kind: HabitKind, today: NaiveDate) -> Self {
        let defaults = kind_defaults(kind);
        FormFields {
            name: String::new(),
            description: String::new(),
            kind,
            category: defaults.category,
            icon: defaults.icon.to_string(),
            color_index: defaults.color_index,
            tracking: defaults.tracking,
            subtasks: Vec::new(),
            auto_complete: true,
            step: defaults.step.to_string(),
            unit: defaults.unit.to_string(),
            goal_min: defaults.goal_min.to_string(),
            goal_ideal: defaults.goal_ideal.to_string(),
            frequency: Frequency::Daily,
            weekdays: Weekdays::ALL,
            month_days: Vec::new(),
            time: String::new(),
            start_date: format_date(today),
            end_date: String::new(),
        }
    }

    /// Edição: os valores do hábito e as subtarefas dele.
    pub fn from_habit(habit: &Habit, subtasks: Vec<SubtaskDraft>) -> Self {
        FormFields {
            name: habit.name.clone(),
            description: habit.description.clone().unwrap_or_default(),
            kind: habit.kind,
            category: habit.category,
            icon: habit.icon.clone(),
            color_index: habit.color_index,
            tracking: habit.tracking,
            subtasks,
            auto_complete: habit.auto_complete,
            step: text_of(habit.step_value),
            unit: habit.unit.clone().unwrap_or_default(),
            goal_min: text_of(habit.goal_min),
            goal_ideal: text_of(habit.goal_ideal),
            frequency: normalized_frequency(habit.frequency, habit.weekdays),
            weekdays: habit.weekdays,
            month_days: habit.month_days.clone(),
            time: habit.time_of_day.map(format_time).unwrap_or_default(),
            start_date: format_date(habit.start_date),
            end_date: habit.end_date.map(format_date).unwrap_or_default(),
        }
    }

    /// Criação a partir de um template: a configuração do snapshot, início hoje.
    pub fn from_snapshot(snapshot: &HabitSnapshot, today: NaiveDate) -> Self {
        FormFields {
            name: snapshot.name.clone(),
            description: snapshot.description.clone().unwrap_or_default(),
            kind: snapshot.kind,
            category: snapshot.category,
            icon: snapshot.icon.clone(),
            color_index: snapshot.color_index,
            tracking: snapshot.tracking,
            subtasks: snapshot
                .subtasks
                .iter()
                .map(|s| SubtaskDraft {
                    id: None,
                    name: s.name.clone(),
                    detail: s.detail.clone().unwrap_or_default(),
                })
                .collect(),
            auto_complete: snapshot.auto_complete,
            step: text_of(snapshot.step_value),
            unit: snapshot.unit.clone().unwrap_or_default(),
            goal_min: text_of(snapshot.goal_min),
            goal_ideal: text_of(snapshot.goal_ideal),
            frequency: normalized_frequency(snapshot.frequency, snapshot.weekdays),
            weekdays: snapshot.weekdays,
            month_days: snapshot.month_days.clone(),
            time: snapshot.time_of_day.map(format_time).unwrap_or_default(),
            start_date: format_date(today),
            end_date: String::new(),
        }
    }

    /// Troca o mecanismo. Unidade e passo vazios (ou ainda os sugeridos pelo
    /// mecanismo anterior) recebem a sugestão do novo; o que o usuário digitou
    /// fica. As metas ficam como estão (PROVISÓRIO, P-F12: histórico intocado).
    pub fn set_tracking(&mut self, tracking: Tracking) {
        if self.tracking == tracking {
            return;
        }
        if has_value_fields(self.kind, tracking) {
            let (old_unit, old_step) = mechanism_suggestion(self.tracking);
            let (new_unit, new_step) = mechanism_suggestion(tracking);
            if self.unit.trim().is_empty() || self.unit == old_unit {
                self.unit = new_unit.to_string();
            }
            if self.step.trim().is_empty() || self.step == old_step {
                self.step = new_step.to_string();
            }
        }
        self.tracking = tracking;
    }

    /// Troca a frequência. Diária marca os sete dias (P-F2).
    pub fn set_frequency(&mut self, frequency: Frequency) {
        if frequency == Frequency::Daily {
            self.weekdays = Weekdays::ALL;
        }
        self.frequency = frequency;
    }

    /// Marca ou desmarca o dia (0 = domingo ... 6 = sábado). Em Diária, tocar
    /// num dia troca para Semanal (P-F2). Em Mensal não há dias da semana.
    pub fn toggle_weekday(&mut self, index: usize) {
        if index > 6 {
            return;
        }
        match self.frequency {
            Frequency::Monthly => {}
            Frequency::Daily | Frequency::Weekly => {
                self.weekdays = Weekdays(self.weekdays.0 ^ (1 << index));
                self.frequency = Frequency::Weekly;
            }
        }
    }

    /// Os sete dias (domingo primeiro) como marcados ou não.
    pub fn weekday_flags(&self) -> [bool; 7] {
        std::array::from_fn(|index| self.weekdays.0 & (1 << index) != 0)
    }

    /// `+ dia`: acrescenta o dia do mês (1 a 31), sem repetir, em ordem.
    pub fn add_month_day(&mut self, text: &str) -> Result<(), FormError> {
        let day = parse_month_day(text)?;
        if let Err(position) = self.month_days.binary_search(&day) {
            self.month_days.insert(position, day);
        }
        Ok(())
    }

    pub fn remove_month_day(&mut self, index: usize) {
        if index < self.month_days.len() {
            self.month_days.remove(index);
        }
    }

    pub fn add_subtask(&mut self) {
        self.subtasks.push(SubtaskDraft::blank());
    }

    pub fn remove_subtask(&mut self, index: usize) {
        if index < self.subtasks.len() {
            self.subtasks.remove(index);
        }
    }

    /// Subtarefas com nome (linhas em branco não contam).
    pub fn named_subtasks(&self) -> Vec<&SubtaskDraft> {
        self.subtasks
            .iter()
            .filter(|s| !s.name.trim().is_empty())
            .collect()
    }

    /// Valida o rascunho. Devolve todos os erros, na ordem da tela, ou os
    /// valores já convertidos. Nada grava aqui.
    pub fn validate(&self) -> Result<ValidForm, Vec<FormError>> {
        let mut errors = Vec::new();

        let name = self.name.trim().to_string();
        if name.is_empty() {
            errors.push(FormError::EmptyName);
        }
        let description = Some(self.description.trim().to_string()).filter(|d| !d.is_empty());

        // Fora do mecanismo de subtarefas, só as que já existem (com id) seguem
        // gravadas: os registros delas não se perdem ao trocar de mecanismo
        // (P-F12) e as linhas digitadas e abandonadas não viram configuração.
        let subtasks_tracked = self.tracking == Tracking::Subtasks;
        let subtasks: Vec<ValidSubtask> = self
            .named_subtasks()
            .into_iter()
            .filter(|s| subtasks_tracked || s.id.is_some())
            .map(|s| ValidSubtask {
                id: s.id,
                name: s.name.trim().to_string(),
                detail: Some(s.detail.trim().to_string()).filter(|d| !d.is_empty()),
            })
            .collect();

        let mut unit = None;
        let mut step_value = None;
        let mut goal_min = None;
        let mut goal_ideal = None;
        match self.tracking {
            Tracking::Checkbox => {}
            Tracking::Subtasks => {
                if subtasks.is_empty() {
                    errors.push(FormError::NoSubtasks);
                }
                // Mínima vazia vale todas as subtarefas (D3).
                goal_min = self.read_goal_min(&mut errors, Some(subtasks.len() as f64));
            }
            Tracking::Counter | Tracking::Duration | Tracking::Quantity => {
                if self.kind == HabitKind::Food {
                    // D5: a meta fica em `nutrition_goal`; o hábito guarda só a unidade.
                    unit = Some(self.unit.trim().to_string()).filter(|u| !u.is_empty());
                } else {
                    let unit_text = self.unit.trim();
                    if unit_text.is_empty() {
                        errors.push(FormError::MissingUnit);
                    } else {
                        unit = Some(unit_text.to_string());
                    }
                    step_value = self.read_step(&mut errors);
                    match parse_decimal(&self.goal_ideal) {
                        Some(ideal) if ideal > 0.0 => goal_ideal = Some(ideal),
                        Some(_) | None => errors.push(FormError::MissingGoalIdeal),
                    }
                    goal_min = self.read_goal_min(&mut errors, goal_ideal);
                }
            }
        }

        let (weekdays, month_days) = self.read_recurrence(&mut errors);

        let time_of_day = match self.time.trim() {
            "" => None,
            text => {
                let parsed = parse_time(text);
                if parsed.is_none() {
                    errors.push(FormError::InvalidTime);
                }
                parsed
            }
        };

        let start_date = match self.start_date.trim() {
            "" => {
                errors.push(FormError::MissingStart);
                None
            }
            text => {
                let parsed = parse_date(text);
                if parsed.is_none() {
                    errors.push(FormError::InvalidStart);
                }
                parsed
            }
        };
        let end_date = match self.end_date.trim() {
            "" => None,
            text => {
                let parsed = parse_date(text);
                match (parsed, start_date) {
                    (None, _) => errors.push(FormError::InvalidEnd),
                    (Some(end), Some(start)) if end < start => {
                        errors.push(FormError::EndBeforeStart);
                    }
                    (Some(_), Some(_) | None) => {}
                }
                parsed
            }
        };

        match (start_date, errors.is_empty()) {
            (Some(start_date), true) => Ok(ValidForm {
                name,
                description,
                kind: self.kind,
                category: self.category,
                icon: self.icon.clone(),
                color_index: self.color_index,
                tracking: self.tracking,
                subtasks,
                auto_complete: self.auto_complete,
                unit,
                step_value,
                goal_min,
                goal_ideal,
                frequency: self.frequency,
                weekdays,
                month_days,
                time_of_day,
                start_date,
                end_date,
            }),
            (Some(_) | None, _) => Err(errors),
        }
    }

    /// `Valor por registro`: vazio é ausência (o passo padrão vale); preenchido
    /// precisa ser maior que zero (P-F9).
    fn read_step(&self, errors: &mut Vec<FormError>) -> Option<f64> {
        match self.step.trim() {
            "" => None,
            text => match parse_decimal(text) {
                Some(step) if step > 0.0 => Some(step),
                Some(_) | None => {
                    errors.push(FormError::StepNotPositive);
                    None
                }
            },
        }
    }

    /// `Meta mínima`: vazia vale a ideal (D3); preenchida, maior que zero e até
    /// `ceiling` (a ideal, ou o número de subtarefas).
    fn read_goal_min(&self, errors: &mut Vec<FormError>, ceiling: Option<f64>) -> Option<f64> {
        let text = self.goal_min.trim();
        if text.is_empty() {
            return None;
        }
        match parse_decimal(text) {
            Some(min) if min > 0.0 => {
                if ceiling.is_some_and(|ceiling| ceiling > 0.0 && min > ceiling) {
                    errors.push(FormError::MinAboveIdeal);
                    None
                } else {
                    Some(min)
                }
            }
            Some(_) | None => {
                errors.push(FormError::GoalMinNotPositive);
                None
            }
        }
    }

    /// Dias da semana e do mês gravados. Diária grava os sete dias; Semanal
    /// exige um; Mensal exige um dia do mês e ignora os dias da semana.
    fn read_recurrence(&self, errors: &mut Vec<FormError>) -> (Weekdays, Vec<u8>) {
        let mask = Weekdays(self.weekdays.0 & Weekdays::ALL.0);
        match self.frequency {
            Frequency::Daily => (Weekdays::ALL, Vec::new()),
            Frequency::Weekly => {
                if mask.0 == 0 {
                    errors.push(FormError::NoWeekdays);
                }
                (mask, Vec::new())
            }
            Frequency::Monthly => {
                let mut days: Vec<u8> = self
                    .month_days
                    .iter()
                    .copied()
                    .filter(|day| (1..=31).contains(day))
                    .collect();
                days.sort_unstable();
                days.dedup();
                if days.is_empty() {
                    errors.push(FormError::NoMonthDays);
                }
                let weekdays = if mask.0 == 0 { Weekdays::ALL } else { mask };
                (weekdays, days)
            }
        }
    }
}

/// Subtarefa validada.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidSubtask {
    pub id: Option<SubtaskId>,
    pub name: String,
    pub detail: Option<String>,
}

/// O formulário já convertido. Metas nulas onde não valem: checkbox e
/// alimentação sem metas, subtarefas só com a mínima.
#[derive(Debug, Clone, PartialEq)]
pub struct ValidForm {
    pub name: String,
    pub description: Option<String>,
    pub kind: HabitKind,
    pub category: Category,
    pub icon: String,
    pub color_index: u8,
    pub tracking: Tracking,
    pub subtasks: Vec<ValidSubtask>,
    pub auto_complete: bool,
    pub unit: Option<String>,
    pub step_value: Option<f64>,
    pub goal_min: Option<f64>,
    pub goal_ideal: Option<f64>,
    pub frequency: Frequency,
    pub weekdays: Weekdays,
    pub month_days: Vec<u8>,
    pub time_of_day: Option<NaiveTime>,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::habit::HabitStatus;
    use crate::ids::HabitId;
    use crate::lifecycle::SubtaskSnapshot;

    fn d(y: i32, m: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    fn t(h: u32, m: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(h, m, 0).unwrap()
    }

    fn today() -> NaiveDate {
        d(2026, 11, 30)
    }

    fn named(name: &str, kind: HabitKind) -> FormFields {
        let mut fields = FormFields::for_kind(kind, today());
        fields.name = name.to_string();
        fields
    }

    fn sub(name: &str, detail: &str) -> SubtaskDraft {
        SubtaskDraft {
            id: None,
            name: name.to_string(),
            detail: detail.to_string(),
        }
    }

    fn errors_of(fields: &FormFields) -> Vec<FormError> {
        fields.validate().expect_err("devia rejeitar")
    }

    // ---------------------------------------------------------- leitura

    #[test]
    fn time_reads_one_or_two_digit_hours_and_two_digit_minutes() {
        assert_eq!(parse_time("18:30"), Some(t(18, 30)));
        assert_eq!(parse_time(" 7:05 "), Some(t(7, 5)));
        assert_eq!(parse_time("00:00"), Some(t(0, 0)));
        assert_eq!(parse_time("24:00"), None);
        assert_eq!(parse_time("12:60"), None);
        assert_eq!(parse_time("12:5"), None);
        assert_eq!(parse_time("1230"), None);
        assert_eq!(parse_time("+1:30"), None);
        assert_eq!(parse_time(""), None);
        assert_eq!(format_time(t(7, 5)), "07:05");
    }

    #[test]
    fn date_reads_dd_mm_yyyy() {
        assert_eq!(parse_date("30/11/2026"), Some(d(2026, 11, 30)));
        assert_eq!(parse_date(" 1/2/2027 "), Some(d(2027, 2, 1)));
        assert_eq!(parse_date("29/02/2028"), Some(d(2028, 2, 29)));
        assert_eq!(parse_date("29/02/2027"), None);
        assert_eq!(parse_date("31/04/2026"), None);
        assert_eq!(parse_date("30/11/26"), None);
        assert_eq!(parse_date("30-11-2026"), None);
        assert_eq!(parse_date("30/11/2026/1"), None);
        assert_eq!(parse_date("2026-11-30"), None);
        assert_eq!(parse_date(""), None);
        assert_eq!(format_date(d(2026, 3, 5)), "05/03/2026");
    }

    #[test]
    fn decimal_accepts_comma_or_dot_and_thousands_dots() {
        assert_eq!(parse_decimal("20"), Some(20.0));
        assert_eq!(parse_decimal("2,5"), Some(2.5));
        assert_eq!(parse_decimal("2.5"), Some(2.5));
        assert_eq!(parse_decimal("0.125"), Some(0.125));
        assert_eq!(parse_decimal("3.000"), Some(3000.0));
        assert_eq!(parse_decimal("1.250.000"), Some(1_250_000.0));
        assert_eq!(parse_decimal("3.000,5"), None, "mistura não vale");
        assert_eq!(parse_decimal("-1"), None);
        assert_eq!(parse_decimal("abc"), None);
        assert_eq!(parse_decimal("1,2,3"), None);
        assert_eq!(parse_decimal("."), None);
        assert_eq!(parse_decimal(""), None);
        assert_eq!(parse_decimal("0"), Some(0.0));
    }

    #[test]
    fn numbers_go_back_to_the_field_without_noise() {
        assert_eq!(format_number(3000.0), "3000");
        assert_eq!(format_number(2.5), "2,5");
        assert_eq!(format_number(0.0), "0");
        assert_eq!(parse_decimal(&format_number(7.5)), Some(7.5));
    }

    #[test]
    fn month_day_is_one_to_thirty_one() {
        assert_eq!(parse_month_day("15"), Ok(15));
        assert_eq!(parse_month_day(" 1 "), Ok(1));
        assert_eq!(parse_month_day("31"), Ok(31));
        for bad in ["", "0", "32", "-1", "1,5", "abc", "300"] {
            assert_eq!(
                parse_month_day(bad),
                Err(FormError::InvalidMonthDay),
                "{bad}"
            );
        }
    }

    // ------------------------------------------------ pré-preenchimento

    #[test]
    fn each_kind_prefills_the_spec_table() {
        let expected = [
            (HabitKind::Generic, Tracking::Checkbox, "", ""),
            (HabitKind::Workout, Tracking::Subtasks, "", ""),
            (HabitKind::Food, Tracking::Quantity, "kcal", ""),
            (HabitKind::Water, Tracking::Counter, "ml", "3000"),
            (HabitKind::Reading, Tracking::Quantity, "páginas", ""),
            (HabitKind::Study, Tracking::Duration, "min", ""),
            (HabitKind::Sleep, Tracking::Duration, "h", ""),
        ];
        for (kind, tracking, unit, ideal) in expected {
            let fields = FormFields::for_kind(kind, today());
            assert_eq!(fields.kind, kind);
            assert_eq!(fields.category, kind, "categoria igual ao tipo ({kind:?})");
            assert_eq!(fields.tracking, tracking, "{kind:?}");
            assert_eq!(fields.unit, unit, "{kind:?}");
            assert_eq!(fields.goal_ideal, ideal, "{kind:?}");
            assert_eq!(fields.goal_min, "", "mínima vazia vale a ideal (D3)");
        }
    }

    #[test]
    fn water_starts_with_step_250_and_ideal_3000() {
        let fields = FormFields::for_kind(HabitKind::Water, today());
        assert_eq!(fields.step, "250");
        assert_eq!(fields.goal_ideal, "3000");
        assert_eq!(fields.goal_min, "");
    }

    #[test]
    fn creation_starts_with_empty_text_today_and_daily() {
        let fields = FormFields::for_kind(HabitKind::Workout, today());
        assert_eq!(fields.name, "");
        assert_eq!(fields.description, "");
        assert_eq!(fields.start_date, "30/11/2026");
        assert_eq!(fields.end_date, "");
        assert_eq!(fields.frequency, Frequency::Daily);
        assert_eq!(fields.weekdays, Weekdays::ALL);
        assert!(fields.auto_complete);
        assert!(fields.subtasks.is_empty());
    }

    #[test]
    fn icon_and_color_follow_the_seed_per_kind() {
        let workout = FormFields::for_kind(HabitKind::Workout, today());
        assert_eq!(
            (workout.icon.as_str(), workout.color_index),
            ("cat-workout", 0)
        );
        assert_eq!(icon_choice_index(&workout.icon), Some(0), "Halter");
        let sleep = FormFields::for_kind(HabitKind::Sleep, today());
        assert_eq!((sleep.icon.as_str(), sleep.color_index), ("cat-sleep", 7));
        assert_eq!(icon_choice_index(&sleep.icon), None, "fora dos seis");
        for kind in HabitKind::ALL {
            assert!(kind_defaults(kind).color_index < COLOR_COUNT);
        }
    }

    // ------------------------------------------------ mecanismo e dias

    #[test]
    fn switching_the_mechanism_suggests_unit_and_step_only_when_untouched() {
        let mut fields = named("Beber", HabitKind::Generic);
        fields.set_tracking(Tracking::Counter);
        assert_eq!((fields.unit.as_str(), fields.step.as_str()), ("vez", "1"));
        fields.set_tracking(Tracking::Duration);
        assert_eq!((fields.unit.as_str(), fields.step.as_str()), ("min", ""));
        fields.unit = "horas".to_string();
        fields.set_tracking(Tracking::Quantity);
        assert_eq!(fields.unit, "horas", "o que o usuário digitou fica");
        fields.set_tracking(Tracking::Checkbox);
        fields.set_tracking(Tracking::Counter);
        assert_eq!(fields.unit, "horas");
    }

    #[test]
    fn the_prefilled_unit_of_a_kind_survives_a_mechanism_change() {
        let mut fields = named("Ler", HabitKind::Reading);
        fields.set_tracking(Tracking::Duration);
        assert_eq!(fields.unit, "páginas");
    }

    #[test]
    fn goals_are_kept_when_the_mechanism_changes() {
        let mut fields = named("Ler", HabitKind::Reading);
        fields.goal_min = "10".to_string();
        fields.goal_ideal = "20".to_string();
        fields.set_tracking(Tracking::Checkbox);
        fields.set_tracking(Tracking::Quantity);
        assert_eq!(
            (fields.goal_min.as_str(), fields.goal_ideal.as_str()),
            ("10", "20")
        );
    }

    #[test]
    fn daily_shows_all_seven_days_and_tapping_one_turns_it_weekly() {
        let mut fields = named("Ler", HabitKind::Generic);
        assert_eq!(fields.weekday_flags(), [true; 7]);
        fields.toggle_weekday(0);
        assert_eq!(fields.frequency, Frequency::Weekly);
        assert_eq!(
            fields.weekday_flags(),
            [false, true, true, true, true, true, true],
            "o dia tocado sai, os outros ficam"
        );
        fields.toggle_weekday(0);
        assert_eq!(fields.weekday_flags(), [true; 7]);
        assert_eq!(fields.frequency, Frequency::Weekly);
    }

    #[test]
    fn weekday_toggle_uses_the_sunday_first_bits_and_ignores_bad_indexes() {
        let mut fields = named("Ler", HabitKind::Generic);
        fields.set_frequency(Frequency::Weekly);
        fields.weekdays = Weekdays(0);
        fields.toggle_weekday(1);
        fields.toggle_weekday(6);
        assert_eq!(fields.weekdays, Weekdays(2 | 64));
        fields.toggle_weekday(7);
        assert_eq!(fields.weekdays, Weekdays(2 | 64));
    }

    #[test]
    fn daily_selection_resets_the_seven_days() {
        let mut fields = named("Ler", HabitKind::Generic);
        fields.set_frequency(Frequency::Weekly);
        fields.weekdays = Weekdays(2);
        fields.set_frequency(Frequency::Daily);
        assert_eq!(fields.weekdays, Weekdays::ALL);
        fields.set_frequency(Frequency::Monthly);
        fields.toggle_weekday(2);
        assert_eq!(
            fields.weekdays,
            Weekdays::ALL,
            "mensal ignora dias da semana"
        );
        assert_eq!(fields.frequency, Frequency::Monthly);
    }

    #[test]
    fn month_days_stay_sorted_without_repeats() {
        let mut fields = named("Pagar", HabitKind::Generic);
        fields.set_frequency(Frequency::Monthly);
        fields.add_month_day("15").unwrap();
        fields.add_month_day("1").unwrap();
        fields.add_month_day("15").unwrap();
        assert_eq!(fields.month_days, vec![1, 15]);
        assert_eq!(fields.add_month_day("32"), Err(FormError::InvalidMonthDay));
        assert_eq!(fields.month_days, vec![1, 15]);
        fields.remove_month_day(0);
        assert_eq!(fields.month_days, vec![15]);
        fields.remove_month_day(9);
        assert_eq!(fields.month_days, vec![15]);
    }

    #[test]
    fn locked_mechanisms_are_water_and_food_only() {
        assert!(tracking_locked(HabitKind::Water));
        assert!(tracking_locked(HabitKind::Food));
        assert!(!tracking_locked(HabitKind::Generic));
        assert!(!tracking_locked(HabitKind::Sleep));
    }

    #[test]
    fn goals_mode_follows_the_mechanism_and_food_reads_nutrition_goal() {
        assert_eq!(
            goals_mode(HabitKind::Generic, Tracking::Checkbox),
            GoalsMode::Done
        );
        assert_eq!(
            goals_mode(HabitKind::Workout, Tracking::Subtasks),
            GoalsMode::SubtaskCount
        );
        assert_eq!(
            goals_mode(HabitKind::Water, Tracking::Counter),
            GoalsMode::Numeric
        );
        assert_eq!(
            goals_mode(HabitKind::Sleep, Tracking::Duration),
            GoalsMode::Numeric
        );
        assert_eq!(
            goals_mode(HabitKind::Food, Tracking::Quantity),
            GoalsMode::Nutrition
        );
        assert!(has_value_fields(HabitKind::Generic, Tracking::Counter));
        assert!(!has_value_fields(HabitKind::Food, Tracking::Quantity));
        assert!(!has_value_fields(HabitKind::Generic, Tracking::Checkbox));
        assert!(!has_value_fields(HabitKind::Workout, Tracking::Subtasks));
    }

    // ------------------------------------------------------- validação

    #[test]
    fn a_checkbox_habit_is_valid_with_just_a_name_and_has_no_goals() {
        let valid = named("  Meditação  ", HabitKind::Generic)
            .validate()
            .unwrap();
        assert_eq!(valid.name, "Meditação");
        assert_eq!(valid.tracking, Tracking::Checkbox);
        assert_eq!(
            (
                valid.unit,
                valid.step_value,
                valid.goal_min,
                valid.goal_ideal
            ),
            (None, None, None, None)
        );
        assert_eq!(valid.frequency, Frequency::Daily);
        assert_eq!(valid.weekdays, Weekdays::ALL);
        assert_eq!(valid.start_date, today());
        assert_eq!(valid.end_date, None);
        assert_eq!(valid.time_of_day, None);
        assert_eq!(valid.description, None);
        assert!(valid.auto_complete);
    }

    #[test]
    fn name_is_required() {
        for blank in ["", "   "] {
            assert_eq!(
                errors_of(&named(blank, HabitKind::Generic)),
                vec![FormError::EmptyName]
            );
        }
        assert_eq!(FormError::EmptyName.field(), FormField::Name);
        assert_eq!(FormError::EmptyName.to_string(), "Dê um nome ao hábito.");
    }

    #[test]
    fn a_subtasks_habit_needs_a_named_subtask_and_blank_rows_are_dropped() {
        let mut fields = named("Upper", HabitKind::Workout);
        assert_eq!(errors_of(&fields), vec![FormError::NoSubtasks]);
        fields.subtasks = vec![sub("   ", "4 × 10")];
        assert_eq!(
            errors_of(&fields),
            vec![FormError::NoSubtasks],
            "linha sem nome não conta"
        );
        fields.subtasks = vec![
            sub("Supino", " 4 × 10 · 60 kg "),
            SubtaskDraft::blank(),
            sub("Remada", ""),
        ];
        let valid = fields.validate().unwrap();
        assert_eq!(
            valid.subtasks,
            vec![
                ValidSubtask {
                    id: None,
                    name: "Supino".to_string(),
                    detail: Some("4 × 10 · 60 kg".to_string())
                },
                ValidSubtask {
                    id: None,
                    name: "Remada".to_string(),
                    detail: None
                },
            ],
            "ordem de inclusão, em branco fora, detalhe vazio vira nulo"
        );
        assert_eq!((valid.goal_min, valid.goal_ideal), (None, None));
    }

    #[test]
    fn leaving_the_subtasks_mechanism_keeps_only_the_existing_subtasks() {
        let mut fields = named("Upper", HabitKind::Workout);
        fields.subtasks = vec![
            SubtaskDraft {
                id: Some(SubtaskId(7)),
                name: "Supino".to_string(),
                detail: String::new(),
            },
            sub("Nova", ""),
        ];
        fields.set_tracking(Tracking::Checkbox);
        let valid = fields.validate().unwrap();
        assert_eq!(valid.subtasks.len(), 1);
        assert_eq!(valid.subtasks[0].id, Some(SubtaskId(7)));
        assert_eq!(
            (valid.goal_min, valid.goal_ideal),
            (None, None),
            "checkbox sem metas"
        );
    }

    #[test]
    fn the_subtasks_minimum_is_optional_and_capped_by_the_count() {
        let mut fields = named("Upper", HabitKind::Workout);
        fields.subtasks = vec![sub("A", ""), sub("B", ""), sub("C", "")];
        fields.goal_min = "2".to_string();
        assert_eq!(fields.validate().unwrap().goal_min, Some(2.0));
        fields.goal_min = "3".to_string();
        assert_eq!(fields.validate().unwrap().goal_min, Some(3.0));
        fields.goal_min = "4".to_string();
        assert_eq!(errors_of(&fields), vec![FormError::MinAboveIdeal]);
        fields.goal_min = "0".to_string();
        assert_eq!(errors_of(&fields), vec![FormError::GoalMinNotPositive]);
        fields.goal_min = "x".to_string();
        assert_eq!(errors_of(&fields), vec![FormError::GoalMinNotPositive]);
        fields.goal_min = String::new();
        assert_eq!(fields.validate().unwrap().goal_min, None);
    }

    #[test]
    fn a_counter_habit_needs_unit_and_ideal_goal() {
        let mut fields = named("Copos", HabitKind::Generic);
        fields.set_tracking(Tracking::Counter);
        fields.unit = String::new();
        assert_eq!(
            errors_of(&fields),
            vec![FormError::MissingUnit, FormError::MissingGoalIdeal]
        );
        fields.unit = "copos".to_string();
        fields.goal_ideal = "8".to_string();
        let valid = fields.validate().unwrap();
        assert_eq!(valid.unit.as_deref(), Some("copos"));
        assert_eq!(valid.step_value, Some(1.0));
        assert_eq!(valid.goal_ideal, Some(8.0));
        assert_eq!(valid.goal_min, None);
    }

    #[test]
    fn duration_and_quantity_habits_validate_like_the_counter() {
        let mut duration = named("Estudar", HabitKind::Study);
        duration.goal_ideal = "45".to_string();
        let valid = duration.validate().unwrap();
        assert_eq!(
            (valid.tracking, valid.unit.as_deref()),
            (Tracking::Duration, Some("min"))
        );
        assert_eq!(
            valid.step_value, None,
            "valor por registro vazio é ausência"
        );
        assert_eq!(valid.goal_ideal, Some(45.0));

        let mut quantity = named("Ler", HabitKind::Reading);
        quantity.goal_min = "10".to_string();
        quantity.goal_ideal = "20".to_string();
        let valid = quantity.validate().unwrap();
        assert_eq!((valid.goal_min, valid.goal_ideal), (Some(10.0), Some(20.0)));
    }

    #[test]
    fn step_must_be_positive_when_filled() {
        let mut fields = named("Ler", HabitKind::Reading);
        fields.goal_ideal = "20".to_string();
        for bad in ["0", "-2", "abc"] {
            fields.step = bad.to_string();
            assert_eq!(
                errors_of(&fields),
                vec![FormError::StepNotPositive],
                "{bad}"
            );
        }
        fields.step = "2,5".to_string();
        assert_eq!(fields.validate().unwrap().step_value, Some(2.5));
        assert_eq!(FormError::StepNotPositive.field(), FormField::Step);
    }

    #[test]
    fn ideal_goal_must_be_filled_and_positive() {
        let mut fields = named("Ler", HabitKind::Reading);
        for bad in ["", "0", "abc"] {
            fields.goal_ideal = bad.to_string();
            assert_eq!(
                errors_of(&fields),
                vec![FormError::MissingGoalIdeal],
                "{bad:?}"
            );
        }
        assert_eq!(
            FormError::MissingGoalIdeal.to_string(),
            "Informe a meta ideal."
        );
    }

    #[test]
    fn minimum_cannot_pass_the_ideal() {
        let mut fields = named("Ler", HabitKind::Reading);
        fields.goal_min = "30".to_string();
        fields.goal_ideal = "20".to_string();
        assert_eq!(errors_of(&fields), vec![FormError::MinAboveIdeal]);
        fields.goal_min = "20".to_string();
        assert_eq!(
            fields.validate().unwrap().goal_min,
            Some(20.0),
            "igual vale"
        );
        assert_eq!(FormError::MinAboveIdeal.field(), FormField::GoalMin);
    }

    #[test]
    fn water_validates_with_the_prefilled_goal_and_keeps_the_step() {
        let valid = named("Hidratação", HabitKind::Water).validate().unwrap();
        assert_eq!(valid.kind, HabitKind::Water);
        assert_eq!(valid.unit.as_deref(), Some("ml"));
        assert_eq!(valid.step_value, Some(250.0));
        assert_eq!(valid.goal_ideal, Some(3000.0));
        assert_eq!(valid.goal_min, None, "mínima vazia vale a ideal (D3)");
    }

    #[test]
    fn food_has_no_goals_no_step_and_no_unit_checks() {
        let mut fields = named("Alimentação", HabitKind::Food);
        fields.goal_min = "1920".to_string();
        fields.goal_ideal = "2400".to_string();
        fields.step = "100".to_string();
        let valid = fields.validate().unwrap();
        assert_eq!(valid.unit.as_deref(), Some("kcal"));
        assert_eq!(
            (valid.step_value, valid.goal_min, valid.goal_ideal),
            (None, None, None),
            "D5: a meta fica em nutrition_goal"
        );
    }

    #[test]
    fn a_weekly_habit_needs_a_weekday() {
        let mut fields = named("Ler", HabitKind::Generic);
        fields.set_frequency(Frequency::Weekly);
        fields.weekdays = Weekdays(0);
        assert_eq!(errors_of(&fields), vec![FormError::NoWeekdays]);
        fields.toggle_weekday(2);
        let valid = fields.validate().unwrap();
        assert_eq!(
            (valid.frequency, valid.weekdays),
            (Frequency::Weekly, Weekdays(4))
        );
        assert!(valid.month_days.is_empty());
        assert_eq!(FormError::NoWeekdays.field(), FormField::Weekdays);
    }

    #[test]
    fn a_monthly_habit_needs_a_month_day() {
        let mut fields = named("Pagar", HabitKind::Generic);
        fields.set_frequency(Frequency::Monthly);
        assert_eq!(errors_of(&fields), vec![FormError::NoMonthDays]);
        fields.add_month_day("15").unwrap();
        fields.add_month_day("1").unwrap();
        let valid = fields.validate().unwrap();
        assert_eq!(valid.frequency, Frequency::Monthly);
        assert_eq!(valid.month_days, vec![1, 15]);
        assert_eq!(valid.weekdays, Weekdays::ALL, "ignorado em mensal");
        assert_eq!(FormError::NoMonthDays.field(), FormField::MonthDays);
    }

    #[test]
    fn daily_saves_all_seven_days_and_no_month_days() {
        let mut fields = named("Ler", HabitKind::Generic);
        fields.month_days = vec![3];
        let valid = fields.validate().unwrap();
        assert_eq!(valid.weekdays, Weekdays::ALL);
        assert!(valid.month_days.is_empty());
    }

    #[test]
    fn time_is_optional_but_must_read_as_hh_mm() {
        let mut fields = named("Ler", HabitKind::Generic);
        fields.time = "18:30".to_string();
        assert_eq!(fields.validate().unwrap().time_of_day, Some(t(18, 30)));
        fields.time = "  ".to_string();
        assert_eq!(fields.validate().unwrap().time_of_day, None);
        fields.time = "25:00".to_string();
        assert_eq!(errors_of(&fields), vec![FormError::InvalidTime]);
        assert_eq!(FormError::InvalidTime.to_string(), "Use o formato HH:MM.");
    }

    #[test]
    fn start_is_required_and_dates_must_read_as_dd_mm_yyyy() {
        let mut fields = named("Ler", HabitKind::Generic);
        fields.start_date = String::new();
        assert_eq!(errors_of(&fields), vec![FormError::MissingStart]);
        fields.start_date = "2026-11-30".to_string();
        assert_eq!(errors_of(&fields), vec![FormError::InvalidStart]);
        fields.start_date = "01/12/2026".to_string();
        fields.end_date = "amanhã".to_string();
        assert_eq!(errors_of(&fields), vec![FormError::InvalidEnd]);
        assert_eq!(
            FormError::InvalidEnd.to_string(),
            "Use o formato dd/mm/aaaa."
        );
        assert_eq!(FormError::InvalidStart.field(), FormField::StartDate);
        assert_eq!(FormError::InvalidEnd.field(), FormField::EndDate);
    }

    #[test]
    fn the_end_cannot_be_before_the_start_but_can_equal_it() {
        let mut fields = named("Ler", HabitKind::Generic);
        fields.start_date = "10/12/2026".to_string();
        fields.end_date = "09/12/2026".to_string();
        assert_eq!(errors_of(&fields), vec![FormError::EndBeforeStart]);
        fields.end_date = "10/12/2026".to_string();
        assert_eq!(fields.validate().unwrap().end_date, Some(d(2026, 12, 10)));
        assert_eq!(
            FormError::EndBeforeStart.to_string(),
            "O término não pode ser antes do início."
        );
    }

    #[test]
    fn every_error_is_reported_at_once_in_screen_order() {
        let mut fields = named("", HabitKind::Reading);
        fields.unit = String::new();
        fields.goal_ideal = String::new();
        fields.time = "99:99".to_string();
        fields.start_date = String::new();
        let errors = errors_of(&fields);
        assert_eq!(
            errors,
            vec![
                FormError::EmptyName,
                FormError::MissingUnit,
                FormError::MissingGoalIdeal,
                FormError::InvalidTime,
                FormError::MissingStart,
            ]
        );
    }

    #[test]
    fn description_is_trimmed_and_empty_becomes_none() {
        let mut fields = named("Ler", HabitKind::Generic);
        fields.description = "  Peito e costas.  ".to_string();
        assert_eq!(
            fields.validate().unwrap().description.as_deref(),
            Some("Peito e costas.")
        );
        fields.description = "   ".to_string();
        assert_eq!(fields.validate().unwrap().description, None);
    }

    #[test]
    fn category_change_does_not_change_the_kind() {
        let mut fields = named("Ler", HabitKind::Generic);
        fields.category = HabitKind::Food;
        let valid = fields.validate().unwrap();
        assert_eq!(
            (valid.kind, valid.category),
            (HabitKind::Generic, HabitKind::Food)
        );
    }

    // ----------------------------------------------------- carregar

    fn habit(frequency: Frequency, weekdays: u8) -> Habit {
        Habit {
            id: HabitId(5),
            name: "Upper Body".to_string(),
            description: Some("Peito e costas".to_string()),
            kind: HabitKind::Workout,
            category: HabitKind::Workout,
            icon: "cat-workout".to_string(),
            color_index: 0,
            tracking: Tracking::Subtasks,
            unit: None,
            step_value: None,
            goal_min: Some(4.0),
            goal_ideal: None,
            frequency,
            weekdays: Weekdays(weekdays),
            month_days: Vec::new(),
            time_of_day: Some(t(18, 30)),
            start_date: d(2026, 8, 16),
            end_date: Some(d(2027, 1, 31)),
            auto_complete: false,
            status: HabitStatus::Active,
            sort_order: 4,
        }
    }

    #[test]
    fn editing_loads_the_habit_as_text_and_validates_back_to_the_same_values() {
        let subtasks = vec![
            sub("Supino", "4 × 10"),
            sub("Remada", ""),
            sub("Rosca", ""),
            sub("Tríceps", ""),
            sub("Ombro", ""),
        ];
        let fields = FormFields::from_habit(&habit(Frequency::Weekly, 2), subtasks);
        assert_eq!(fields.name, "Upper Body");
        assert_eq!(fields.goal_min, "4");
        assert_eq!(fields.goal_ideal, "");
        assert_eq!(fields.time, "18:30");
        assert_eq!(fields.start_date, "16/08/2026");
        assert_eq!(fields.end_date, "31/01/2027");
        assert!(!fields.auto_complete);

        let valid = fields.validate().unwrap();
        assert_eq!(valid.goal_min, Some(4.0));
        assert_eq!(valid.time_of_day, Some(t(18, 30)));
        assert_eq!(valid.end_date, Some(d(2027, 1, 31)));
        assert_eq!(
            (valid.frequency, valid.weekdays),
            (Frequency::Weekly, Weekdays(2))
        );
        assert!(!valid.auto_complete);
    }

    #[test]
    fn daily_with_unchecked_days_loads_as_weekly() {
        let partial = FormFields::from_habit(&habit(Frequency::Daily, 62), Vec::new());
        assert_eq!(partial.frequency, Frequency::Weekly);
        assert_eq!(partial.weekdays, Weekdays(62));
        let all = FormFields::from_habit(&habit(Frequency::Daily, 127), Vec::new());
        assert_eq!(all.frequency, Frequency::Daily);
    }

    #[test]
    fn a_template_loads_as_a_creation_starting_today() {
        let snapshot = HabitSnapshot {
            name: "Treino A".to_string(),
            description: None,
            kind: HabitKind::Workout,
            category: HabitKind::Workout,
            icon: "cat-workout".to_string(),
            color_index: 0,
            tracking: Tracking::Subtasks,
            unit: None,
            step_value: None,
            goal_min: Some(1.0),
            goal_ideal: None,
            frequency: Frequency::Daily,
            weekdays: Weekdays::ALL,
            month_days: Vec::new(),
            time_of_day: None,
            auto_complete: true,
            subtasks: vec![SubtaskSnapshot {
                name: "Supino".to_string(),
                detail: Some("4 × 10".to_string()),
            }],
        };
        let fields = FormFields::from_snapshot(&snapshot, today());
        assert_eq!(fields.name, "Treino A");
        assert_eq!(fields.start_date, "30/11/2026");
        assert_eq!(fields.subtasks, vec![sub("Supino", "4 × 10")]);
        assert!(fields.validate().is_ok());
    }

    #[test]
    fn the_six_icons_are_distinct_files() {
        let mut files = ICON_CHOICES.to_vec();
        files.sort_unstable();
        files.dedup();
        assert_eq!(files.len(), 6);
        assert_eq!(icon_choice_index("flame"), Some(1));
        assert_eq!(icon_choice_index("timer"), Some(5));
        assert_eq!(icon_choice_index("cat-food"), None);
    }
}
