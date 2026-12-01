//! Medição do Analytics com histórico grande (docs/arquitetura/performance.md): 50 hábitos com 3
//! anos de registros num SQLite em memória, e quanto `load_analytics` leva na thread da UI.
//!
//! Ignorado por padrão (leva tempo para montar o histórico). Rode em release:
//! `cargo test --release -p ritmo-storage --test analytics_perf -- --ignored --nocapture`.

use std::time::{Duration, Instant};

use chrono::{Days, NaiveDate};
use ritmo_app::testing::{checkbox, counter};
use ritmo_app::usecases::analytics::load_analytics;
use ritmo_app::usecases::checkin::{set_value, toggle_checkbox};
use ritmo_app::usecases::habits::create_habit;
use ritmo_app::{App, FixedClock, NullPlatform};
use ritmo_domain::analytics::PeriodKind;
use ritmo_storage::SqliteStore;

const HABITS: usize = 50;
const YEARS: u64 = 3;

fn timed<T>(label: &str, f: impl FnOnce() -> T) -> (T, Duration) {
    let start = Instant::now();
    let value = f();
    let elapsed = start.elapsed();
    eprintln!("{label}: {:.1} ms", elapsed.as_secs_f64() * 1000.0);
    (value, elapsed)
}

#[test]
#[ignore = "medição: rode em release com --ignored --nocapture"]
fn analytics_with_three_years_of_fifty_habits() {
    let today = NaiveDate::from_ymd_opt(2026, 11, 30).expect("data válida");
    let now = today.and_hms_opt(10, 0, 0).expect("hora válida");
    let store = SqliteStore::open_in_memory().expect("abre o banco");
    let app = App::new(
        Box::new(store),
        Box::new(FixedClock::new(now)),
        Box::new(NullPlatform::new()),
    );
    let start = today
        .checked_sub_days(Days::new(365 * YEARS))
        .expect("data válida");

    let ((), _) = timed("montar o histórico", || {
        for index in 0..HABITS {
            let name = format!("Hábito {index}");
            let checkbox_habit = index % 2 == 0;
            let mut write = if checkbox_habit {
                checkbox(&name)
            } else {
                counter(&name, Some(10.0), 20.0)
            };
            write.config.start_date = start;
            let id = create_habit(&app, write).expect("cria");
            let mut day = start;
            let mut n: u64 = index as u64;
            while day <= today {
                // Padrão determinístico: cerca de 70% dos dias com registro.
                n = n.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
                if (n >> 33) % 10 < 7 {
                    if checkbox_habit {
                        toggle_checkbox(&app, id, day).expect("marca");
                    } else {
                        let value = 5.0 + ((n >> 40) % 20) as f64;
                        set_value(&app, id, day, value).expect("registra");
                    }
                }
                day = day.succ_opt().expect("data válida");
            }
        }
    });

    let mut worst_warm = Duration::ZERO;
    for kind in [PeriodKind::Year, PeriodKind::Month, PeriodKind::Week] {
        let (view, _) = timed(&format!("{kind:?}, primeira vez (cache vazio)"), || {
            load_analytics(&app, kind).expect("carrega")
        });
        assert!(!view.empty);
        let (_, warm) = timed(&format!("{kind:?}, de novo (cache cheio)"), || {
            load_analytics(&app, kind).expect("carrega")
        });
        worst_warm = worst_warm.max(warm);
    }
    eprintln!(
        "pior leitura com cache cheio: {:.1} ms",
        worst_warm.as_secs_f64() * 1000.0
    );
}
