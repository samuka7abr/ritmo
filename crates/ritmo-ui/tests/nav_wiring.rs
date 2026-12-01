//! Guarda de alcance: toda intenção de navegação do `Nav` (ui/nav.slint) tem de ser chamada
//! por algum botão em `ui/screens/` ou `ui/app.slint`. Evita um callback ligado no Rust que
//! nenhuma tela dispara (transição inalcançável).

use std::fs;
use std::path::{Path, PathBuf};

fn ui_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../ui")
}

fn read_sources() -> String {
    let mut files = vec![ui_dir().join("app.slint")];
    for entry in fs::read_dir(ui_dir().join("screens")).expect("pasta ui/screens") {
        let path = entry.expect("entrada").path();
        if path.extension().is_some_and(|ext| ext == "slint") {
            files.push(path);
        }
    }
    files
        .iter()
        .map(|file| fs::read_to_string(file).expect("arquivo .slint"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// Callbacks declarados no `global Nav` de ui/nav.slint.
fn declared_nav_callbacks() -> Vec<String> {
    let nav = fs::read_to_string(ui_dir().join("nav.slint")).expect("ui/nav.slint");
    nav.lines()
        .filter_map(|line| {
            let rest = line.trim().strip_prefix("callback ")?;
            Some(rest.split('(').next()?.trim().to_owned())
        })
        .collect()
}

#[test]
fn every_nav_callback_is_called_by_some_screen() {
    let sources = read_sources();
    let callbacks = declared_nav_callbacks();
    assert!(callbacks.len() >= 18, "callbacks lidos: {callbacks:?}");
    let unused: Vec<&String> = callbacks
        .iter()
        .filter(|name| !sources.contains(&format!("Nav.{name}(")))
        .collect();
    assert!(unused.is_empty(), "callbacks do Nav sem botão: {unused:?}");
}

#[test]
fn screens_use_no_loose_hex_colors() {
    for entry in fs::read_dir(ui_dir().join("screens")).expect("pasta ui/screens") {
        let path = entry.expect("entrada").path();
        let source = fs::read_to_string(&path).expect("arquivo .slint");
        for (number, line) in source.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            let has_hex = code.split('#').skip(1).any(|rest| {
                let digits = rest.chars().take_while(char::is_ascii_hexdigit).count();
                matches!(digits, 3 | 4 | 6 | 8)
            });
            assert!(
                !has_hex,
                "hex solto em {}:{}: {line}",
                path.display(),
                number + 1
            );
        }
    }
}
