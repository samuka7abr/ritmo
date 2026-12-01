//! Capturas de todas as telas, em Light e Dark (verificação visual das sessões de tela).
//!
//! `SCREENS_DIR=/tmp/telas cargo run -p ritmo-ui --example screens` abre a janela 390×844,
//! percorre as 16 telas pelo `Navigator` (como o app faz), grava `<tela>-light.ppm` e
//! `<tela>-dark.ppm` na pasta e fecha sozinho. Converta com `magick x.ppm x.png`.
//! Precisa de display.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::Duration;

use ritmo_domain::ids::{HabitId, MealId};
use ritmo_ui::nav::{FormMode, Navigator, Tab};
use ritmo_ui::{AppWindow, DashboardState, Theme, Ui};
use slint::{ComponentHandle, LogicalSize, Timer, TimerMode};

type Scenario = (&'static str, fn(&mut Navigator));

const SCENARIOS: &[Scenario] = &[
    ("dashboard", |n| n.select_tab(Tab::Dashboard)),
    ("vazio", |n| n.select_tab(Tab::Dashboard)),
    ("calendario", |n| n.select_tab(Tab::Calendar)),
    ("habitos", |n| n.select_tab(Tab::Habits)),
    ("analytics", |n| n.select_tab(Tab::Analytics)),
    ("detalhe-do-habito", |n| n.open_habit(HabitId(1))),
    ("configuracoes", |n| n.open_settings()),
    ("formulario-de-habito", |n| {
        n.open_form(FormMode::Create("workout".to_owned()));
    }),
    ("treino", |n| n.open_workout(HabitId(2))),
    ("alimentacao", |n| n.open_nutrition()),
    ("hidratacao", |n| n.open_hydration()),
    ("dia-completo", |n| n.show_day_complete()),
    ("sheet-novo-habito", |n| {
        n.select_tab(Tab::Habits);
        n.open_create_sheet();
    }),
    ("sheet-nova-refeicao", |n| {
        n.open_nutrition();
        n.open_meal_sheet(Some(MealId(1)));
    }),
    ("menu-do-habito", |n| {
        n.select_tab(Tab::Habits);
        n.open_habit_menu(HabitId(2));
    }),
    ("confirmar-exclusao", |n| {
        n.open_habit(HabitId(1));
        n.confirm_delete(HabitId(1));
    }),
];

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

    // App em memória com relógio fixo (segunda, 2026-11-30, 10:00): capturas reproduzíveis.
    let ui = Ui::new(Rc::new(ritmo_app::testing::test_env().app))?;
    let app = ui.window();
    app.window().set_size(LogicalSize::new(390.0, 844.0));
    app.show()?;

    let weak = app.as_weak();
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
        let (name, scenario) = SCENARIOS[index % SCENARIOS.len()];
        if capture {
            let theme = if dark { "dark" } else { "light" };
            save_ppm(&window, &dir.join(format!("{name}-{theme}.ppm")));
        } else {
            window.global::<Theme>().set_dark(dark);
            window.global::<DashboardState>().set_empty(name == "vazio");
            ctx.navigate(|n| {
                n.select_tab(Tab::Dashboard);
                scenario(n);
            });
        }
    });
    slint::run_event_loop()?;
    drop(timer);
    Ok(())
}
