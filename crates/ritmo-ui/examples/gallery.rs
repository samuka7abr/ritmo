//! Galeria de componentes (spike da onda 1).
//!
//! `cargo run -p ritmo-ui --example gallery` abre a janela 390×844. O tema (Light/Dark) e a
//! redução de animação são controlados daqui, como no app: o `.slint` só pede (callback) e
//! o Rust decide (`Theme.dark`, `Theme.reduce-motion`).
//!
//! Modo de verificação (sem interação): com `GALLERY_CHECK_DIR=<pasta>` imprime as sondas do
//! spike (pesos da fonte, `animate` com duração por expressão), grava capturas `*.ppm` de
//! cada seção em Light e Dark e fecha sozinho.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use ritmo_ui::{Gallery, HeatCell, HeatKind, Theme};
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, ModelRc, Timer, TimerMode, VecModel};

const WEEKS: usize = 16;
const DAYS: usize = 7;

/// Dados de exemplo do heatmap: 16 semanas, últimos dias futuros, um "hoje" e um dia neutro.
fn heat_cells() -> ModelRc<HeatCell> {
    let total = WEEKS * DAYS;
    let today = total - 4;
    let cells: Vec<HeatCell> = (0..total)
        .map(|index| {
            if index == today {
                HeatCell {
                    kind: HeatKind::Level,
                    level: 3,
                    today: true,
                }
            } else if index > today {
                HeatCell {
                    kind: HeatKind::Future,
                    level: 0,
                    today: false,
                }
            } else if index % 23 == 5 {
                HeatCell {
                    kind: HeatKind::Neutral,
                    level: 0,
                    today: false,
                }
            } else {
                let level = (index * 7 + index / DAYS * 3) % 5;
                HeatCell {
                    kind: HeatKind::Level,
                    level: i32::try_from(level).unwrap_or(0),
                    today: false,
                }
            }
        })
        .collect();
    ModelRc::new(VecModel::from(cells))
}

/// Passo do modo de verificação, executado a cada tick do timer.
enum Step {
    Widths,
    ProbeStart,
    ProbeRead(&'static str),
    ProbeReduceMotion,
    ProbeReduceMotionRestart,
    ReduceMotion(bool),
    FabTouch,
    FabTouchResult,
    SetDark(bool),
    SetScroll(f32),
    Overlays { sheet: bool, dialog: bool },
    Shot(String),
    Quit,
}

fn plan(ui: &Gallery, dir: &str) -> Vec<Step> {
    let mut steps = vec![
        Step::Widths,
        Step::ProbeStart,
        Step::ProbeRead("meio da animação (150 ms de 300)"),
        Step::ProbeRead("fim da animação (>= 300 ms)"),
        Step::ProbeRead("fim da animação (>= 300 ms)"),
        Step::ProbeReduceMotion,
        Step::ProbeReduceMotionRestart,
        Step::ReduceMotion(false),
        Step::FabTouch,
        Step::FabTouchResult,
        Step::Overlays {
            sheet: false,
            dialog: false,
        },
    ];
    let page = 640.0_f32;
    let pages = (ui.get_content_height() / page).ceil().max(1.0) as usize;
    for (dark, name) in [(false, "light"), (true, "dark")] {
        steps.push(Step::SetDark(dark));
        for index in 0..pages {
            steps.push(Step::SetScroll(-(index as f32) * page));
            steps.push(Step::Shot(format!("{dir}/gallery-{name}-{index}.ppm")));
        }
        steps.push(Step::SetScroll(0.0));
        steps.push(Step::Overlays {
            sheet: true,
            dialog: false,
        });
        steps.push(Step::Shot(format!("{dir}/gallery-{name}-sheet.ppm")));
        steps.push(Step::Overlays {
            sheet: false,
            dialog: true,
        });
        steps.push(Step::Shot(format!("{dir}/gallery-{name}-dialog.ppm")));
        steps.push(Step::Overlays {
            sheet: false,
            dialog: false,
        });
    }
    steps.push(Step::Quit);
    steps
}

fn save_ppm(ui: &Gallery, path: &str) {
    match ui.window().take_snapshot() {
        Ok(buffer) => {
            let mut data =
                format!("P6\n{} {}\n255\n", buffer.width(), buffer.height()).into_bytes();
            for pixel in buffer.as_bytes().chunks_exact(4) {
                data.extend_from_slice(&pixel[..3]);
            }
            match std::fs::write(path, data) {
                Ok(()) => println!("captura: {path} ({}x{})", buffer.width(), buffer.height()),
                Err(error) => println!("falha ao gravar {path}: {error}"),
            }
        }
        Err(error) => println!("falha ao capturar {path}: {error}"),
    }
}

fn run_step(ui: &Gallery, step: &Step) {
    match step {
        Step::Widths => println!(
            "larguras da mesma frase (px): inter400={:.1} inter600={:.1} inter700={:.1} | grotesk400={:.1} grotesk700={:.1}",
            ui.get_w_inter_400(),
            ui.get_w_inter_600(),
            ui.get_w_inter_700(),
            ui.get_w_grotesk_400(),
            ui.get_w_grotesk_700(),
        ),
        Step::ProbeStart => {
            ui.set_probe_on(true);
            println!(
                "sonda animate (duração por expressão): x imediato após o pedido = {:.1}",
                ui.get_probe_x()
            );
        }
        Step::ProbeRead(label) => println!("sonda animate: x no {label} = {:.1}", ui.get_probe_x()),
        Step::ProbeReduceMotion => {
            ui.global::<Theme>().set_reduce_motion(true);
            ui.set_probe_on(false);
            println!(
                "sonda animate com reduce-motion: x imediato após voltar = {:.1} (esperado 0)",
                ui.get_probe_x()
            );
        }
        Step::ProbeReduceMotionRestart => {
            ui.set_probe_on(true);
            println!(
                "sonda animate com reduce-motion: x imediato após ir = {:.1} (esperado 200)",
                ui.get_probe_x()
            );
        }
        Step::ReduceMotion(value) => {
            ui.global::<Theme>().set_reduce_motion(*value);
            ui.set_reduce_motion_mode(*value);
        }
        Step::FabTouch => {
            // O FAB sobe 30 px acima da barra (fora dos limites do NavBar): toque no
            // trecho de cima, a 20 px acima da barra de 88 px, no centro da janela.
            let position = LogicalPosition::new(195.0, 844.0 - 88.0 - 20.0);
            ui.set_sheet_open(false);
            ui.window().dispatch_event(WindowEvent::PointerPressed {
                position,
                button: PointerEventButton::Left,
            });
            ui.window().dispatch_event(WindowEvent::PointerReleased {
                position,
                button: PointerEventButton::Left,
            });
        }
        Step::FabTouchResult => println!(
            "toque no FAB acima da barra (fora do NavBar): create() disparou = {}",
            ui.get_sheet_open()
        ),
        Step::SetDark(value) => {
            ui.global::<Theme>().set_dark(*value);
            ui.set_dark_mode(*value);
        }
        Step::SetScroll(value) => ui.set_scroll_y(*value),
        Step::Overlays { sheet, dialog } => {
            ui.set_sheet_open(*sheet);
            ui.set_dialog_open(*dialog);
        }
        Step::Shot(path) => save_ppm(ui, path),
        Step::Quit => {
            if let Err(error) = slint::quit_event_loop() {
                println!("falha ao encerrar: {error}");
            }
        }
    }
}

fn run_checks(ui: &Gallery, dir: String) -> Result<(), slint::PlatformError> {
    ui.window().set_size(slint::LogicalSize::new(390.0, 844.0));
    ui.show()?;
    let queue: Rc<RefCell<Option<Vec<Step>>>> = Rc::new(RefCell::new(None));
    let cursor = Rc::new(RefCell::new(0_usize));
    let weak = ui.as_weak();
    let timer = Timer::default();
    timer.start(TimerMode::Repeated, Duration::from_millis(150), move || {
        let Some(ui) = weak.upgrade() else {
            return;
        };
        let mut queue = queue.borrow_mut();
        let steps = queue.get_or_insert_with(|| plan(&ui, &dir));
        let mut cursor = cursor.borrow_mut();
        if let Some(step) = steps.get(*cursor) {
            run_step(&ui, step);
        }
        *cursor += 1;
    });
    slint::run_event_loop()?;
    drop(timer);
    Ok(())
}

fn main() -> Result<(), slint::PlatformError> {
    let ui = Gallery::new()?;
    ui.set_heat_cells(heat_cells());

    // Tema e redução de animação: dono único é o Rust (Theme.dark / Theme.reduce-motion).
    let weak = ui.as_weak();
    ui.on_dark_toggled(move |dark| {
        if let Some(ui) = weak.upgrade() {
            ui.global::<Theme>().set_dark(dark);
            ui.set_dark_mode(dark);
        }
    });
    let weak = ui.as_weak();
    ui.on_reduce_motion_toggled(move |reduce| {
        if let Some(ui) = weak.upgrade() {
            ui.global::<Theme>().set_reduce_motion(reduce);
            ui.set_reduce_motion_mode(reduce);
        }
    });

    match std::env::var("GALLERY_CHECK_DIR") {
        Ok(dir) => run_checks(&ui, dir),
        Err(_) => ui.run(),
    }
}
