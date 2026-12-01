//! Tema: aplica `Theme.dark` a partir da preferência do usuário (`setting.theme`) e do tema
//! do sistema. O `.slint` nunca decide o tema sozinho (docs/convencoes/slint.md).
//!
//! Arquivo COMPARTILHADO (docs/convencoes/telas-paralelas.md).

use slint::ComponentHandle;

use crate::{AppWindow, Theme};

/// `setting.theme`: `light`, `dark` ou `system` (padrão).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemePreference {
    Light,
    Dark,
    #[default]
    System,
}

impl ThemePreference {
    /// Valor gravado em `setting.theme`.
    pub fn as_str(self) -> &'static str {
        match self {
            ThemePreference::Light => "light",
            ThemePreference::Dark => "dark",
            ThemePreference::System => "system",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "light" => Some(ThemePreference::Light),
            "dark" => Some(ThemePreference::Dark),
            "system" => Some(ThemePreference::System),
            _ => None,
        }
    }

    /// Posição no segmentado de Configurações (Claro, Escuro, Sistema). Fora da faixa
    /// cai em `System`.
    pub fn from_index(index: i32) -> Self {
        match index {
            0 => ThemePreference::Light,
            1 => ThemePreference::Dark,
            _ => ThemePreference::System,
        }
    }

    pub fn index(self) -> i32 {
        match self {
            ThemePreference::Light => 0,
            ThemePreference::Dark => 1,
            ThemePreference::System => 2,
        }
    }

    /// O app deve desenhar em Dark? `System` segue o tema do sistema.
    pub fn is_dark(self, system_dark: bool) -> bool {
        match self {
            ThemePreference::Light => false,
            ThemePreference::Dark => true,
            ThemePreference::System => system_dark,
        }
    }
}

/// Aplica a preferência em `Theme.dark`.
pub fn apply(ui: &AppWindow, preference: ThemePreference, system_dark: bool) {
    ui.global::<Theme>()
        .set_dark(preference.is_dark(system_dark));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_preference_ignores_the_system() {
        assert!(!ThemePreference::Light.is_dark(true));
        assert!(!ThemePreference::Light.is_dark(false));
        assert!(ThemePreference::Dark.is_dark(true));
        assert!(ThemePreference::Dark.is_dark(false));
    }

    #[test]
    fn system_preference_follows_the_system() {
        assert!(ThemePreference::System.is_dark(true));
        assert!(!ThemePreference::System.is_dark(false));
    }

    #[test]
    fn default_is_system() {
        assert_eq!(ThemePreference::default(), ThemePreference::System);
    }

    #[test]
    fn parses_stored_values() {
        for preference in [
            ThemePreference::Light,
            ThemePreference::Dark,
            ThemePreference::System,
        ] {
            assert_eq!(
                ThemePreference::parse(preference.as_str()),
                Some(preference)
            );
        }
        assert_eq!(ThemePreference::parse("auto"), None);
        assert_eq!(ThemePreference::parse(""), None);
    }

    #[test]
    fn index_matches_the_segmented_order() {
        for preference in [
            ThemePreference::Light,
            ThemePreference::Dark,
            ThemePreference::System,
        ] {
            assert_eq!(ThemePreference::from_index(preference.index()), preference);
        }
        assert_eq!(ThemePreference::from_index(-1), ThemePreference::System);
        assert_eq!(ThemePreference::from_index(9), ThemePreference::System);
    }
}
