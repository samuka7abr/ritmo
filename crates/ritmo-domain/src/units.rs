//! Conversões de unidade. O banco guarda sempre ml, kcal e kg; oz, kJ e lb
//! existem só na exibição, e a entrada do usuário é convertida na borda.
//! Ver docs/dominio/hidratacao.md e docs/dominio/alimentacao.md.

/// 1 oz (fluido) em ml.
pub const ML_PER_OZ: f64 = 29.5735;
/// 1 kcal em kJ.
pub const KJ_PER_KCAL: f64 = 4.184;
/// 1 lb em kg.
pub const KG_PER_LB: f64 = 0.453_592_37;

/// `unit.water`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum WaterUnit {
    #[default]
    Ml,
    Oz,
}

impl WaterUnit {
    pub const ALL: [WaterUnit; 2] = [WaterUnit::Ml, WaterUnit::Oz];

    /// Valor gravado em `setting`.
    pub fn as_str(self) -> &'static str {
        match self {
            WaterUnit::Ml => "ml",
            WaterUnit::Oz => "oz",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|u| u.as_str() == s)
    }
}

/// `unit.energy`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum EnergyUnit {
    #[default]
    Kcal,
    Kj,
}

impl EnergyUnit {
    pub const ALL: [EnergyUnit; 2] = [EnergyUnit::Kcal, EnergyUnit::Kj];

    /// Valor gravado em `setting` ("kcal" ou "kJ").
    pub fn as_str(self) -> &'static str {
        match self {
            EnergyUnit::Kcal => "kcal",
            EnergyUnit::Kj => "kJ",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|u| u.as_str() == s)
    }
}

/// `unit.weight`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum WeightUnit {
    #[default]
    Kg,
    Lb,
}

impl WeightUnit {
    pub const ALL: [WeightUnit; 2] = [WeightUnit::Kg, WeightUnit::Lb];

    pub fn as_str(self) -> &'static str {
        match self {
            WeightUnit::Kg => "kg",
            WeightUnit::Lb => "lb",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|u| u.as_str() == s)
    }
}

/// ml para oz, só para exibir.
pub fn ml_to_oz(ml: f64) -> f64 {
    ml / ML_PER_OZ
}

/// Oz digitado para ml inteiro, arredondado ao mais próximo (8 oz = 237 ml).
/// Valor não finito vira 0, que a validação de água rejeita.
pub fn oz_to_ml(oz: f64) -> i64 {
    (oz * ML_PER_OZ).round() as i64
}

/// kcal para kJ, só para exibir.
pub fn kcal_to_kj(kcal: f64) -> f64 {
    kcal * KJ_PER_KCAL
}

/// kJ digitado para kcal, sem arredondar (preserva a ida e volta com a exibição).
pub fn kj_to_kcal(kj: f64) -> f64 {
    kj / KJ_PER_KCAL
}

/// kg para lb, só para exibir.
pub fn kg_to_lb(kg: f64) -> f64 {
    kg / KG_PER_LB
}

/// lb digitado para kg.
pub fn lb_to_kg(lb: f64) -> f64 {
    lb * KG_PER_LB
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64, eps: f64) -> bool {
        (a - b).abs() <= eps
    }

    #[test]
    fn water_250_ml_shows_as_8_45_oz() {
        assert!(close(ml_to_oz(250.0), 8.45, 0.005));
    }

    #[test]
    fn water_3000_ml_shows_as_101_44_oz() {
        assert!(close(ml_to_oz(3000.0), 101.44, 0.005));
    }

    #[test]
    fn oz_input_rounds_to_nearest_whole_ml() {
        assert_eq!(oz_to_ml(8.0), 237);
        assert_eq!(oz_to_ml(1.0), 30);
    }

    #[test]
    fn oz_input_of_zero_or_nan_is_zero_ml() {
        assert_eq!(oz_to_ml(0.0), 0);
        assert_eq!(oz_to_ml(f64::NAN), 0);
    }

    #[test]
    fn oz_round_trip_through_ml_stays_within_rounding() {
        let ml = oz_to_ml(ml_to_oz(250.0));
        assert_eq!(ml, 250);
    }

    #[test]
    fn energy_2400_kcal_is_10041_6_kj() {
        assert!(close(kcal_to_kj(2400.0), 10_041.6, 1e-9));
    }

    #[test]
    fn energy_1480_kcal_is_6192_3_kj() {
        assert!(close(kcal_to_kj(1480.0), 6192.32, 1e-9));
    }

    #[test]
    fn kj_input_converts_back_to_kcal_without_rounding() {
        let kcal = kj_to_kcal(kcal_to_kj(1480.0));
        assert!(close(kcal, 1480.0, 1e-9));
        assert!(close(kj_to_kcal(1000.0), 239.005_736, 1e-5));
    }

    #[test]
    fn weight_one_lb_is_0_45359237_kg() {
        assert!(close(lb_to_kg(1.0), 0.453_592_37, 1e-12));
    }

    #[test]
    fn weight_80_kg_is_about_176_37_lb() {
        assert!(close(kg_to_lb(80.0), 176.369, 0.001));
        assert!(close(lb_to_kg(kg_to_lb(80.0)), 80.0, 1e-9));
    }

    #[test]
    fn water_unit_parses_and_prints_stored_values() {
        for unit in WaterUnit::ALL {
            assert_eq!(WaterUnit::parse(unit.as_str()), Some(unit));
        }
        assert_eq!(WaterUnit::parse("ml"), Some(WaterUnit::Ml));
        assert_eq!(WaterUnit::parse("oz"), Some(WaterUnit::Oz));
        assert_eq!(WaterUnit::parse("L"), None);
        assert_eq!(WaterUnit::default(), WaterUnit::Ml);
    }

    #[test]
    fn energy_unit_keeps_kj_capitalization() {
        assert_eq!(EnergyUnit::Kj.as_str(), "kJ");
        assert_eq!(EnergyUnit::parse("kJ"), Some(EnergyUnit::Kj));
        assert_eq!(EnergyUnit::parse("kcal"), Some(EnergyUnit::Kcal));
        assert_eq!(EnergyUnit::parse("kj"), None);
        assert_eq!(EnergyUnit::default(), EnergyUnit::Kcal);
    }

    #[test]
    fn weight_unit_parses_and_prints_stored_values() {
        for unit in WeightUnit::ALL {
            assert_eq!(WeightUnit::parse(unit.as_str()), Some(unit));
        }
        assert_eq!(WeightUnit::parse("kg"), Some(WeightUnit::Kg));
        assert_eq!(WeightUnit::parse("lb"), Some(WeightUnit::Lb));
        assert_eq!(WeightUnit::parse("g"), None);
        assert_eq!(WeightUnit::default(), WeightUnit::Kg);
    }
}
