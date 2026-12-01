//! Sheet Nova refeição (criar ou editar). Spec: docs/telas/sheet-nova-refeicao.md. Sessão S3.
//!
//! Abre por `Nav.open-meal-sheet(id)`: 0 cria, qualquer outro id edita essa refeição (a
//! Alimentação abre pelo toque no cartão). `refresh` zera o formulário a cada abertura. A
//! validação e a prévia são do domínio (`validate_meal_form`, `kcal_preview`); gravar,
//! excluir e salvar como reutilizável são casos de uso (`ritmo_app::usecases::nutrition`).
//! Depois de gravar ou excluir o sheet fecha pelo `Navigator`, que relê a tela de baixo.
//!
//! PROVISÓRIO (decisões sem doc; ver "Divergências / Em aberto" de docs/telas/sheet-nova-refeicao.md):
//! - S1: nome obrigatório, horário `HH:MM` válido, nutriente com vírgula ou ponto e maior ou
//!   igual a zero. Erro vira mensagem curta sob o campo (o do nome só depois de o usuário
//!   mexer nele) e o botão primário fica desabilitado enquanto houver erro.
//! - S2: refeição sem nenhum nutriente é permitida.
//! - S3: criação com nome vazio, horário atual (relógio do app) e data de hoje.
//! - S4: `Salvar como refeição reutilizável` começa desmarcado e, com nome repetido, cria outra.
//! - S5: edição com título `Editar refeição`, botão `Salvar` e `Excluir refeição` (sem
//!   confirmação); a prévia desconta o kcal antigo da refeição editada.
//! - S6: `Outro nutriente` acrescenta o próximo extra do catálogo (sódio, depois açúcar); o ✕
//!   remove; o link some quando não há mais extras.
//! - S7: depois de gravar o sheet fecha e volta para quem abriu.
//! - S8: o conteúdo rola e o rodapé fica fixo (no `.slint`).
//! - S9: o chip copia nome e nutrientes (ausente fica vazio), marca o chip e grava `saved_meal_id`.
//! - S10: a prévia só soma kcal; sem kcal digitado mostra o total atual, sem meta some a barra.
//! - kJ: com `unit.energy` em kJ, calorias são digitadas e mostradas em kJ e gravadas em kcal.

use chrono::{NaiveTime, Timelike};
use ritmo_app::AppError;
use ritmo_app::usecases::nutrition::{self, MealInput, MealSheetData};
use ritmo_domain::habit::HabitKind;
use ritmo_domain::ids::{MealId, SavedMealId};
use ritmo_domain::nutrition::{
    KcalGoals, KcalPreview, MealFieldError, Nutrient, SavedMeal, kcal_preview, next_extra,
    normalize_input, validate_meal_form,
};
use ritmo_domain::units::{EnergyUnit, kcal_to_kj};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};

use crate::ctx::UiCtx;
use crate::format;
use crate::nav::{FormMode, Navigator};
use crate::{SheetNovaRefeicaoState, SheetSavedMeal};

/// Chaves dos campos que não são nutriente (as dos nutrientes são as de `nutrient_def`).
const NAME_KEY: &str = "name";
const TIME_KEY: &str = "time";

pub fn bind(ctx: &UiCtx) {
    let Some(ui) = ctx.ui.upgrade() else {
        return;
    };
    let state = ui.global::<SheetNovaRefeicaoState>();

    let c = ctx.clone();
    state.on_field_edited(move |key, text| {
        c.with_ui(|ui| {
            let state = ui.global::<SheetNovaRefeicaoState>();
            store_text(&state, key.as_str(), text.as_str());
            state.set_error(SharedString::new());
            recompute(&state, Some(key.as_str()));
        });
    });

    let c = ctx.clone();
    state.on_pick_saved(move |id| pick_saved(&c, id));

    let c = ctx.clone();
    state.on_add_extra(move || {
        c.with_ui(|ui| {
            let state = ui.global::<SheetNovaRefeicaoState>();
            if let Some(extra) = next_extra(&visible_extras(&state)) {
                set_extra_visible(&state, extra, true);
            }
            sync_extras(&state);
        });
    });

    let c = ctx.clone();
    state.on_remove_extra(move |key| {
        c.with_ui(|ui| {
            let state = ui.global::<SheetNovaRefeicaoState>();
            if let Some(extra) = Nutrient::parse(key.as_str()).filter(|n| n.is_extra()) {
                set_extra_visible(&state, extra, false);
                set_amount_text(&state, extra, "", EnergyUnit::Kcal);
            }
            sync_extras(&state);
            recompute(&state, None);
        });
    });

    let c = ctx.clone();
    state.on_set_save_reusable(move |value| {
        c.with_ui(|ui| {
            ui.global::<SheetNovaRefeicaoState>()
                .set_save_reusable(value)
        });
    });

    let c = ctx.clone();
    state.on_submit(move || submit(&c));

    let c = ctx.clone();
    state.on_delete_meal(move || delete(&c));
}

/// O sheet abriu (ou a camada de baixo foi relida): o formulário volta ao começo.
pub fn refresh(ctx: &UiCtx, meal: Option<MealId>) {
    ctx.with_ui(|ui| {
        let state = ui.global::<SheetNovaRefeicaoState>();
        let data = match nutrition::meal_sheet_data(&ctx.app, meal) {
            Ok(data) => data,
            // A refeição não existe mais: o sheet abre vazio, como uma nova.
            Err(AppError::NotFound { .. }) if meal.is_some() => {
                match nutrition::meal_sheet_data(&ctx.app, None) {
                    Ok(data) => data,
                    Err(error) => return show_error(&state, &error),
                }
            }
            Err(error) => return show_error(&state, &error),
        };
        apply(&state, &data, ctx.app.clock().now().time());
    });
}

/// Preenche o formulário com a refeição em edição ou, na criação, com nome vazio e a hora
/// atual (S3).
fn apply(state: &SheetNovaRefeicaoState<'_>, data: &MealSheetData, now: NaiveTime) {
    let energy = data.energy_unit;
    let editing = data.meal.as_ref();

    state.set_meal_id(editing.map_or(0, |meal| i32::try_from(meal.id.0).unwrap_or(0)));
    state.set_title(
        if editing.is_some() {
            "Editar refeição"
        } else {
            "Nova refeição"
        }
        .into(),
    );
    state.set_submit_label(
        if editing.is_some() {
            "Salvar"
        } else {
            "Adicionar refeição"
        }
        .into(),
    );
    state.set_saved_meals(ModelRc::new(VecModel::from(
        data.saved_meals
            .iter()
            .map(|saved| SheetSavedMeal {
                id: i32::try_from(saved.id.0).unwrap_or(0),
                name: saved.name.as_str().into(),
            })
            .collect::<Vec<_>>(),
    )));
    state.set_picked_saved_id(0);

    state.set_name_text(editing.map_or("", |meal| meal.name.as_str()).into());
    state.set_time_text(clock_label(editing.map_or(now, |meal| meal.time)).into());
    for nutrient in Nutrient::ALL {
        let value = editing.and_then(|meal| meal.nutrients.get(nutrient));
        set_amount_text(
            state,
            nutrient,
            &value.map_or_else(String::new, |v| amount_text(nutrient, v, energy)),
            energy,
        );
        // Extra com valor na refeição editada já aparece; os outros esperam o link.
        set_extra_visible(state, nutrient, nutrient.is_extra() && value.is_some());
    }
    sync_extras(state);

    state.set_name_error(SharedString::new());
    state.set_labels(ModelRc::new(VecModel::from(
        Nutrient::ALL
            .iter()
            .map(|&nutrient| label_of(data, nutrient))
            .collect::<Vec<SharedString>>(),
    )));
    state.set_units(ModelRc::new(VecModel::from(
        Nutrient::ALL
            .iter()
            .map(|&nutrient| unit_of(data, nutrient))
            .collect::<Vec<SharedString>>(),
    )));

    state.set_energy_kj(energy == EnergyUnit::Kj);
    state.set_kcal_before(data.kcal_before as f32);
    state.set_kcal_goal(data.kcal_goals.map_or(0.0, |goals| goals.ideal() as f32));
    state.set_save_reusable(false);
    state.set_error(SharedString::new());
    recompute(state, None);
}

/// Rótulo do catálogo (`nutrient_def`); sem a linha, a própria chave.
fn label_of(data: &MealSheetData, nutrient: Nutrient) -> SharedString {
    data.defs
        .iter()
        .find(|def| def.nutrient == nutrient)
        .map_or(nutrient.as_str(), |def| def.label.as_str())
        .into()
}

/// Unidade do catálogo. Calorias seguem `unit.energy` (kcal ou kJ).
fn unit_of(data: &MealSheetData, nutrient: Nutrient) -> SharedString {
    if nutrient == Nutrient::Kcal {
        return data.energy_unit.as_str().into();
    }
    data.defs
        .iter()
        .find(|def| def.nutrient == nutrient)
        .map_or("", |def| def.unit.as_str())
        .into()
}

fn show_error(state: &SheetNovaRefeicaoState<'_>, error: &AppError) {
    state.set_error(error.to_string().into());
    state.set_can_submit(false);
}

// ---------- Leitura e escrita dos campos ----------

fn energy_of(state: &SheetNovaRefeicaoState<'_>) -> EnergyUnit {
    if state.get_energy_kj() {
        EnergyUnit::Kj
    } else {
        EnergyUnit::Kcal
    }
}

fn amount_text_of(state: &SheetNovaRefeicaoState<'_>, nutrient: Nutrient) -> SharedString {
    match nutrient {
        Nutrient::Kcal => state.get_kcal_text(),
        Nutrient::Protein => state.get_protein_text(),
        Nutrient::Carbs => state.get_carbs_text(),
        Nutrient::Fat => state.get_fat_text(),
        Nutrient::Fiber => state.get_fiber_text(),
        Nutrient::Sodium => state.get_sodium_text(),
        Nutrient::Sugar => state.get_sugar_text(),
    }
}

/// Escreve o texto de um campo de nutriente. `energy` só importa para não converter de novo:
/// o texto já vem na unidade mostrada.
fn set_amount_text(
    state: &SheetNovaRefeicaoState<'_>,
    nutrient: Nutrient,
    text: &str,
    _energy: EnergyUnit,
) {
    let text: SharedString = text.into();
    match nutrient {
        Nutrient::Kcal => state.set_kcal_text(text),
        Nutrient::Protein => state.set_protein_text(text),
        Nutrient::Carbs => state.set_carbs_text(text),
        Nutrient::Fat => state.set_fat_text(text),
        Nutrient::Fiber => state.set_fiber_text(text),
        Nutrient::Sodium => state.set_sodium_text(text),
        Nutrient::Sugar => state.set_sugar_text(text),
    }
}

/// Guarda o texto que o usuário digitou no campo `key`.
fn store_text(state: &SheetNovaRefeicaoState<'_>, key: &str, text: &str) {
    match key {
        NAME_KEY => state.set_name_text(text.into()),
        TIME_KEY => state.set_time_text(text.into()),
        _ => {
            if let Some(nutrient) = Nutrient::parse(key) {
                set_amount_text(state, nutrient, text, EnergyUnit::Kcal);
            }
        }
    }
}

fn extra_visible(state: &SheetNovaRefeicaoState<'_>, nutrient: Nutrient) -> bool {
    match nutrient {
        Nutrient::Sodium => state.get_sodium_visible(),
        Nutrient::Sugar => state.get_sugar_visible(),
        Nutrient::Kcal | Nutrient::Protein | Nutrient::Carbs | Nutrient::Fat | Nutrient::Fiber => {
            false
        }
    }
}

fn set_extra_visible(state: &SheetNovaRefeicaoState<'_>, nutrient: Nutrient, visible: bool) {
    match nutrient {
        Nutrient::Sodium => state.set_sodium_visible(visible),
        Nutrient::Sugar => state.set_sugar_visible(visible),
        Nutrient::Kcal | Nutrient::Protein | Nutrient::Carbs | Nutrient::Fat | Nutrient::Fiber => {}
    }
}

/// Extras já acrescentados ao formulário.
fn visible_extras(state: &SheetNovaRefeicaoState<'_>) -> Vec<Nutrient> {
    Nutrient::EXTRAS
        .into_iter()
        .filter(|&extra| extra_visible(state, extra))
        .collect()
}

/// O link `Outro nutriente` só existe enquanto houver um extra para acrescentar.
fn sync_extras(state: &SheetNovaRefeicaoState<'_>) {
    state.set_can_add_extra(next_extra(&visible_extras(state)).is_some());
}

/// Os campos que valem: os cinco fixos e os extras que estão na tela.
fn field_texts(state: &SheetNovaRefeicaoState<'_>) -> Vec<(Nutrient, SharedString)> {
    Nutrient::ALL
        .into_iter()
        .filter(|&nutrient| !nutrient.is_extra() || extra_visible(state, nutrient))
        .map(|nutrient| (nutrient, amount_text_of(state, nutrient)))
        .collect()
}

// ---------- Validação e prévia ----------

/// Mensagem curta sob o campo (S1).
fn error_text(error: MealFieldError) -> &'static str {
    match error {
        MealFieldError::EmptyName => "Informe o nome",
        MealFieldError::InvalidTime => "Horário inválido",
        MealFieldError::InvalidAmount => "Valor inválido",
    }
}

/// Revalida o formulário inteiro, atualiza as mensagens, o botão primário e a prévia.
/// `edited` é a chave do campo que mudou: o erro do nome só aparece depois de o usuário
/// mexer nele (ou de tentar gravar) e continua aparecendo até ele ser corrigido.
fn recompute(state: &SheetNovaRefeicaoState<'_>, edited: Option<&str>) {
    let energy = energy_of(state);
    let texts = field_texts(state);
    let fields: Vec<(Nutrient, &str)> = texts
        .iter()
        .map(|(nutrient, text)| (*nutrient, text.as_str()))
        .collect();
    let name = state.get_name_text();
    let time = state.get_time_text();
    let result = validate_meal_form(name.as_str(), time.as_str(), &fields, energy);
    let errors = result.as_ref().err().cloned().unwrap_or_default();

    let show_name_error = edited == Some(NAME_KEY) || !state.get_name_error().is_empty();
    state.set_name_error(
        errors
            .name
            .filter(|_| show_name_error)
            .map_or("", error_text)
            .into(),
    );
    state.set_time_error(errors.time.map_or("", error_text).into());
    state.set_amount_errors(ModelRc::new(VecModel::from(
        Nutrient::ALL
            .iter()
            .map(|&nutrient| -> SharedString {
                if errors.has_amount_error(nutrient) {
                    error_text(MealFieldError::InvalidAmount).into()
                } else {
                    SharedString::new()
                }
            })
            .collect::<Vec<_>>(),
    )));
    state.set_can_submit(result.is_ok());

    // A prévia só olha as calorias: vazio ou inválido não soma nada (S10).
    let kcal_text = state.get_kcal_text();
    let typed = normalize_input(&[(Nutrient::Kcal, kcal_text.as_str())], energy)
        .ok()
        .and_then(|amounts| amounts.get(Nutrient::Kcal));
    let goal = KcalGoals::from_ideal(f64::from(state.get_kcal_goal()));
    let preview = kcal_preview(f64::from(state.get_kcal_before()), typed, goal);
    state.set_preview_label(preview_label(&preview, energy).into());
    state.set_preview_has_goal(preview.goal.is_some());
    state.set_preview_before(preview.before_fraction().unwrap_or(0.0) as f32);
    state.set_preview_after(preview.after_fraction().unwrap_or(0.0) as f32);
}

/// `2.090 / 2.400 kcal`, ou `2.090 kcal` sem meta. Em kJ, os mesmos totais convertidos.
fn preview_label(preview: &KcalPreview, energy: EnergyUnit) -> String {
    let shown = |kcal: f64| {
        let value = match energy {
            EnergyUnit::Kcal => kcal,
            EnergyUnit::Kj => kcal_to_kj(kcal),
        };
        format::thousands(value.round() as i64)
    };
    let unit = energy.as_str();
    match preview.goal {
        Some(goal) => format!("{} / {} {unit}", shown(preview.after), shown(goal)),
        None => format!("{} {unit}", shown(preview.after)),
    }
}

// ---------- Ações ----------

/// Chip de refeição salva: copia nome e nutrientes para os campos e marca o chip (S9).
fn pick_saved(ctx: &UiCtx, id: i32) {
    let Some(saved) = nutrition::saved_meals(&ctx.app)
        .ok()
        .and_then(|all| all.into_iter().find(|saved| saved.id.0 == i64::from(id)))
    else {
        return;
    };
    ctx.with_ui(|ui| {
        let state = ui.global::<SheetNovaRefeicaoState>();
        copy_saved(&state, &saved);
        state.set_picked_saved_id(id);
        state.set_error(SharedString::new());
        recompute(&state, Some(NAME_KEY));
    });
}

/// Nome e nutrientes da salva vão para os campos; o que ela não tem fica vazio. A hora não
/// muda (a salva não tem hora).
fn copy_saved(state: &SheetNovaRefeicaoState<'_>, saved: &SavedMeal) {
    let energy = energy_of(state);
    state.set_name_text(saved.name.as_str().into());
    for nutrient in Nutrient::ALL {
        let value = saved.nutrients.get(nutrient);
        let text = value.map_or_else(String::new, |v| amount_text(nutrient, v, energy));
        set_amount_text(state, nutrient, &text, energy);
        set_extra_visible(state, nutrient, nutrient.is_extra() && value.is_some());
    }
    sync_extras(state);
}

/// `Adicionar refeição` / `Salvar`: valida de novo, grava e fecha o sheet (S7).
fn submit(ctx: &UiCtx) {
    ctx.with_ui(|ui| {
        let state = ui.global::<SheetNovaRefeicaoState>();
        let energy = energy_of(&state);
        let texts = field_texts(&state);
        let fields: Vec<(Nutrient, &str)> = texts
            .iter()
            .map(|(nutrient, text)| (*nutrient, text.as_str()))
            .collect();
        let name = state.get_name_text();
        let time = state.get_time_text();
        let Ok(values) = validate_meal_form(name.as_str(), time.as_str(), &fields, energy) else {
            // O botão desabilitado já impede, mas Enter ou um toque tardio chegam aqui.
            recompute(&state, Some(NAME_KEY));
            return;
        };
        let saved_id = (state.get_picked_saved_id() > 0)
            .then(|| SavedMealId(i64::from(state.get_picked_saved_id())));
        let input = MealInput {
            name: values.name,
            time: values.time,
            nutrients: values.nutrients,
            saved_meal_id: saved_id,
        };
        let editing = meal_of(state.get_meal_id());
        match nutrition::submit_meal(&ctx.app, editing, input, state.get_save_reusable()) {
            Ok(_) => ctx.navigate(Navigator::close_sheet),
            // Sem o hábito de alimentação (D4) o sheet leva à criação dele.
            Err(AppError::MissingHabit(HabitKind::Food)) => {
                ctx.navigate(|n| n.open_form(FormMode::Create("food".to_owned())));
            }
            Err(error) => state.set_error(error.to_string().into()),
        }
    });
}

/// `Excluir refeição` (só na edição, sem confirmação extra, S5).
fn delete(ctx: &UiCtx) {
    ctx.with_ui(|ui| {
        let state = ui.global::<SheetNovaRefeicaoState>();
        let Some(id) = meal_of(state.get_meal_id()) else {
            return;
        };
        match nutrition::delete_meal(&ctx.app, id) {
            // Refeição que já não existe: o resultado é o mesmo que o usuário pediu.
            Ok(_) | Err(AppError::NotFound { .. }) => ctx.navigate(Navigator::close_sheet),
            Err(error) => state.set_error(error.to_string().into()),
        }
    });
}

/// Id de refeição do Slint; 0 = nova.
fn meal_of(id: i32) -> Option<MealId> {
    (id > 0).then(|| MealId(i64::from(id)))
}

// ---------- Formatação ----------

fn clock_label(time: NaiveTime) -> String {
    format!("{:02}:{:02}", time.hour(), time.minute())
}

/// Valor de um campo como o usuário o digitaria: sem separador de milhar, vírgula decimal e sem
/// zeros à direita (`420`, `12,5`). O valor gravado vem com todas as casas (`3,456`), para
/// salvar uma edição sem mexer no campo não mudar o número. Em kJ, as calorias são convertidas
/// e ficam com até 2 casas (a conversão já não é exata).
fn amount_text(nutrient: Nutrient, kcal_or_amount: f64, energy: EnergyUnit) -> String {
    let value = match (nutrient, energy) {
        (Nutrient::Kcal, EnergyUnit::Kj) => {
            let text = format!("{:.2}", kcal_to_kj(kcal_or_amount));
            return text
                .trim_end_matches('0')
                .trim_end_matches('.')
                .replace('.', ",");
        }
        (Nutrient::Kcal, EnergyUnit::Kcal)
        | (
            Nutrient::Protein
            | Nutrient::Carbs
            | Nutrient::Fat
            | Nutrient::Fiber
            | Nutrient::Sodium
            | Nutrient::Sugar,
            EnergyUnit::Kcal | EnergyUnit::Kj,
        ) => kcal_or_amount,
    };
    shortest_exact(value).replace('.', ",")
}

/// O menor número de casas (até 6) cuja leitura volta ao mesmo `f64`. Se nenhum voltar, a
/// escrita completa do `Display` (que sempre volta), para salvar sem mexer não mudar o valor.
fn shortest_exact(value: f64) -> String {
    (0..=6)
        .map(|places| format!("{value:.places$}"))
        .find(|text| text.parse::<f64>().ok() == Some(value))
        .unwrap_or_else(|| value.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amounts_read_like_a_typed_value() {
        assert_eq!(
            amount_text(Nutrient::Protein, 420.0, EnergyUnit::Kcal),
            "420"
        );
        assert_eq!(amount_text(Nutrient::Fat, 12.5, EnergyUnit::Kcal), "12,5");
        assert_eq!(amount_text(Nutrient::Fiber, 0.0, EnergyUnit::Kcal), "0");
        assert_eq!(
            amount_text(Nutrient::Kcal, 1480.0, EnergyUnit::Kcal),
            "1480"
        );
        assert_eq!(
            amount_text(Nutrient::Sodium, 100.0, EnergyUnit::Kcal),
            "100"
        );
        assert_eq!(
            amount_text(Nutrient::Fat, 3.456, EnergyUnit::Kcal),
            "3,456",
            "a edição não arredonda o que foi gravado"
        );
    }

    #[test]
    fn amounts_use_the_fewest_places_that_read_back_exactly() {
        assert_eq!(
            amount_text(Nutrient::Kcal, 419.88, EnergyUnit::Kcal),
            "419,88"
        );
        assert_eq!(amount_text(Nutrient::Fat, 0.125, EnergyUnit::Kcal), "0,125");
        assert_eq!(
            amount_text(Nutrient::Fat, 1.000001, EnergyUnit::Kcal),
            "1,000001",
            "até 6 casas"
        );
        // Sem escrita exata em 6 casas (ex.: kcal vinda de kJ): o valor inteiro, que volta igual.
        let from_kj = 1757.0 / 4.184;
        let text = amount_text(Nutrient::Kcal, from_kj, EnergyUnit::Kcal);
        let back = ritmo_domain::nutrition::parse_amount(&text)
            .expect("lê")
            .expect("tem valor");
        assert_eq!(back, from_kj, "texto {text:?}");
    }

    #[test]
    fn only_calories_are_converted_to_kj() {
        assert_eq!(
            amount_text(Nutrient::Kcal, 420.0, EnergyUnit::Kj),
            "1757,28"
        );
        assert_eq!(amount_text(Nutrient::Protein, 26.0, EnergyUnit::Kj), "26");
    }

    #[test]
    fn typed_amounts_read_back_as_the_same_value() {
        for value in [0.0, 5.0, 12.5, 1480.0, 0.25, 3.456, 0.1 + 0.2, 1234567.891] {
            let text = amount_text(Nutrient::Protein, value, EnergyUnit::Kcal);
            let back = ritmo_domain::nutrition::parse_amount(&text)
                .expect("lê")
                .expect("tem valor");
            assert_eq!(back, value, "texto {text:?}");
        }
    }

    #[test]
    fn preview_reads_like_the_design() {
        let preview = kcal_preview(1480.0, Some(610.0), KcalGoals::from_ideal(2400.0));
        assert_eq!(
            preview_label(&preview, EnergyUnit::Kcal),
            "2.090 / 2.400 kcal"
        );
        let no_goal = kcal_preview(1480.0, None, None);
        assert_eq!(preview_label(&no_goal, EnergyUnit::Kcal), "1.480 kcal");
    }

    #[test]
    fn preview_in_kj_converts_both_totals() {
        let preview = kcal_preview(1480.0, None, KcalGoals::from_ideal(2400.0));
        assert_eq!(preview_label(&preview, EnergyUnit::Kj), "6.192 / 10.042 kJ");
    }

    #[test]
    fn clock_labels_pad_with_zeros() {
        let time = NaiveTime::from_hms_opt(7, 5, 0).expect("hora válida");
        assert_eq!(clock_label(time), "07:05");
    }

    #[test]
    fn slint_ids_map_to_meals() {
        assert_eq!(meal_of(0), None);
        assert_eq!(meal_of(4), Some(MealId(4)));
    }

    #[test]
    fn every_message_is_short_and_in_portuguese() {
        assert_eq!(error_text(MealFieldError::EmptyName), "Informe o nome");
        assert_eq!(error_text(MealFieldError::InvalidTime), "Horário inválido");
        assert_eq!(error_text(MealFieldError::InvalidAmount), "Valor inválido");
    }
}
