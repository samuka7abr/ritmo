//! Capturas de Configurações (com diálogos, seletor e mensagens), Estado vazio e Dia completo,
//! em Light e Dark, sobre um app em memória com dados de exemplo (verificação visual contra
//! `Settings.dc.html`, `EmptyState.dc.html` e `DayComplete.dc.html`).
//!
//! `SCREENS_DIR=/tmp/telas-b cargo run -p ritmo-ui --example screens_estados` abre a janela,
//! grava `<cena>-light.ppm` e `<cena>-dark.ppm` e fecha sozinho. Converta com `magick x.ppm
//! x.png`. Precisa de display. A janela de Configurações é alta (390×1440; o `.dc.html` tem
//! 1320) para mostrar a tela inteira, rodapé incluído, sem rolar.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use ritmo_app::App;
use ritmo_app::ports::SaveResponse;
use ritmo_app::testing::{
    TestEnv, checkbox, date, food_habit, test_env, time, water_habit, workout,
};
use ritmo_app::usecases::checkin::{toggle_checkbox, toggle_subtask};
use ritmo_app::usecases::habits::create_habit;
use ritmo_app::usecases::nutrition::{MealInput, add_meal, set_nutrition_goal};
use ritmo_app::usecases::water::add_water;
use ritmo_domain::nutrition::{Nutrient, NutrientAmounts};
use ritmo_ui::nav::{Navigator, Tab};
use ritmo_ui::{
    AppWindow, Category, ConfiguracoesPicker, ConfiguracoesState, DashboardState, Theme, Ui, UiCtx,
    VazioState, VazioTemplate,
};
use slint::{ComponentHandle, LogicalSize, ModelRc, Timer, TimerMode, VecModel};

type Scenario = (&'static str, f32, fn(&AppWindow, &UiCtx));

const SCENARIOS: &[Scenario] = &[
    ("configuracoes", 1440.0, |_, ctx| {
        ctx.navigate(Navigator::open_settings);
    }),
    ("configuracoes-importar", 844.0, |window, ctx| {
        ctx.navigate(Navigator::open_settings);
        window.global::<ConfiguracoesState>().invoke_ask_import();
    }),
    ("configuracoes-apagar-1", 844.0, |window, ctx| {
        ctx.navigate(Navigator::open_settings);
        window.global::<ConfiguracoesState>().invoke_ask_wipe();
    }),
    ("configuracoes-apagar-2", 844.0, |window, ctx| {
        ctx.navigate(Navigator::open_settings);
        let state = window.global::<ConfiguracoesState>();
        state.invoke_ask_wipe();
        state.invoke_confirm_wipe();
    }),
    ("configuracoes-seletor", 844.0, |window, ctx| {
        ctx.navigate(Navigator::open_settings);
        window
            .global::<ConfiguracoesState>()
            .invoke_open_picker(ConfiguracoesPicker::HomeScreen);
    }),
    ("configuracoes-resultado", 1440.0, |window, ctx| {
        ctx.navigate(Navigator::open_settings);
        window.global::<ConfiguracoesState>().invoke_export_backup();
    }),
    ("vazio", 844.0, |window, ctx| {
        window.global::<DashboardState>().set_empty(true);
        ctx.navigate(|n| n.select_tab(Tab::Dashboard));
        // O banco ainda não traz templates embutidos: mostra os três do design só na captura.
        window
            .global::<VazioState>()
            .set_templates(ModelRc::new(VecModel::from(design_templates())));
    }),
    ("dia-completo", 844.0, |_, ctx| {
        ctx.navigate(Navigator::show_day_complete);
    }),
];

fn design_templates() -> Vec<VazioTemplate> {
    let row = |id, name: &str, description: &str, category, icon: &str| VazioTemplate {
        id,
        name: name.into(),
        description: description.into(),
        category,
        icon: icon.into(),
    };
    vec![
        row(
            1,
            "Rotina matinal",
            "Água ao acordar, meditação e leitura",
            Category::Generic,
            "cat-generic",
        ),
        row(
            2,
            "Treino ABC",
            "3 treinos com exercícios como subtarefas",
            Category::Workout,
            "cat-workout",
        ),
        row(
            3,
            "Beber 3 L de água",
            "Lembretes a cada 2 horas",
            Category::Water,
            "cat-water",
        ),
    ]
}

/// Hábitos concluídos hoje e uma semana de histórico: Meditar de 14 a 26 e de 28 a 30 de
/// novembro (falha em 27), os demais desde hoje.
fn seed_demo(app: &App) {
    let today = app.today();
    let mut meditate = checkbox("Meditar");
    meditate.config.start_date = date(2026, 11, 1);
    let meditate = create_habit(app, meditate).expect("cria");
    for day in (14..=26).chain(28..=30) {
        toggle_checkbox(app, meditate, date(2026, 11, day)).expect("marca");
    }

    let mut train = workout(
        "Treino",
        &["Supino", "Remada", "Agachamento", "Rosca", "Prancha"],
    );
    train.config.start_date = today;
    let train = create_habit(app, train).expect("cria");
    for subtask in ritmo_app::ports::HabitRepo::subtasks(app.store(), train).expect("lê") {
        toggle_subtask(app, subtask.id, today).expect("marca");
    }

    let mut water = water_habit();
    water.config.start_date = today;
    create_habit(app, water).expect("cria");
    add_water(app, 3000).expect("água");

    let mut food = food_habit();
    food.config.start_date = today;
    create_habit(app, food).expect("cria");
    set_nutrition_goal(app, Nutrient::Kcal, Some(2400.0)).expect("meta");
    let kcal = NutrientAmounts::from_pairs(&[(Nutrient::Kcal, 2380.0)]).expect("valores");
    add_meal(app, today, MealInput::new("Almoço", time(12, 30), kcal)).expect("refeição");
}

fn save_ppm(ui: &AppWindow, path: &Path) {
    match ui.window().take_snapshot() {
        Ok(buffer) => {
            let mut data =
                format!("P6\n{} {}\n255\n", buffer.width(), buffer.height()).into_bytes();
            for pixel in buffer.as_bytes().chunks_exact(4) {
                data.extend_from_slice(&pixel[..3]);
            }
            match std::fs::write(path, data) {
                Ok(()) => println!("captura: {}", path.display()),
                Err(error) => println!("falha ao gravar {}: {error}", path.display()),
            }
        }
        Err(error) => println!("falha ao capturar {}: {error}", path.display()),
    }
}

fn main() -> Result<(), slint::PlatformError> {
    let dir = PathBuf::from(std::env::var("SCREENS_DIR").unwrap_or_else(|_| "telas".to_owned()));
    if let Err(error) = std::fs::create_dir_all(&dir) {
        println!("falha ao criar {}: {error}", dir.display());
    }

    // App em memória, relógio fixo (segunda, 2026-11-30, 10:00), com dados de exemplo.
    let TestEnv {
        app,
        platform,
        clock: _,
    } = test_env();
    seed_demo(&app);
    // O seletor de arquivos "salva": a captura mostra o resultado de sucesso.
    platform.set_save_response(SaveResponse::Save);
    let ui = Ui::new(Rc::new(app))?;
    let window = ui.window();
    window.window().set_size(LogicalSize::new(390.0, 844.0));
    window.show()?;

    let weak = window.as_weak();
    let ctx = ui.ctx().clone();
    let tick = Rc::new(Cell::new(0_usize));
    let total = 2 * SCENARIOS.len() * 2;
    let timer = Timer::default();
    timer.start(TimerMode::Repeated, Duration::from_millis(500), move || {
        let Some(window) = weak.upgrade() else {
            return;
        };
        let step = tick.get();
        tick.set(step + 1);
        if step >= total {
            let _ = slint::quit_event_loop();
            return;
        }
        let capture = step % 2 == 1;
        let index = step / 2;
        let dark = index / SCENARIOS.len() == 1;
        let (name, height, scenario) = SCENARIOS[index % SCENARIOS.len()];
        if capture {
            let theme = if dark { "dark" } else { "light" };
            save_ppm(&window, &dir.join(format!("{name}-{theme}.ppm")));
        } else {
            window.window().set_size(LogicalSize::new(390.0, height));
            window.global::<Theme>().set_dark(dark);
            window.global::<DashboardState>().set_empty(false);
            ctx.navigate(|n| n.select_tab(Tab::Dashboard));
            scenario(&window, &ctx);
        }
    });
    slint::run_event_loop()?;
    drop(timer);
    Ok(())
}
