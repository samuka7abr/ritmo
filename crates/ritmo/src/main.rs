//! Entrada de desktop: `cargo run -p ritmo` abre a janela 390×844.
//!
//! Sem variáveis, usa o seed em memória (hoje = 2026-11-30 10:00). Com
//! `RITMO_DB=<arquivo>`, usa um banco SQLite real e o relógio do sistema.

fn main() -> Result<(), ritmo::RunError> {
    ritmo::run(&ritmo::DataSource::from_env())
}
