//! Utilidades de formatação pt-BR compartilhadas pelas telas: número com separador de
//! milhar, decimal com vírgula, data por extenso e saudação por período.
//!
//! Só exibição. Valores continuam em unidade canônica (ml, kcal) fora daqui.
//! Arquivo COMPARTILHADO (docs/convencoes/telas-paralelas.md): função nova = aditiva.

use chrono::{Datelike, NaiveDate, Weekday};

/// Inteiro com ponto de milhar: `1480` vira `1.480`, `-1480` vira `-1.480`.
pub fn thousands(value: i64) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3 + 1);
    if value < 0 {
        out.push('-');
    }
    let len = digits.len();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (len - index).is_multiple_of(3) {
            out.push('.');
        }
        out.push(digit);
    }
    out
}

/// Decimal com vírgula e ponto de milhar: `(1.75, 2)` vira `1,75`; `(1480.5, 1)` vira
/// `1.480,5`. `decimals` casas sempre (`(3.0, 1)` vira `3,0`).
pub fn decimal(value: f64, decimals: usize) -> String {
    let text = format!("{:.*}", decimals, value.abs());
    let (int_part, frac_part) = match text.split_once('.') {
        Some((int_part, frac_part)) => (int_part, Some(frac_part)),
        None => (text.as_str(), None),
    };
    let int_value: i64 = int_part.parse().unwrap_or(0);
    let mut out = String::new();
    // Sinal só se sobrar algum dígito diferente de zero depois de arredondar.
    if value < 0.0 && text.chars().any(|c| matches!(c, '1'..='9')) {
        out.push('-');
    }
    out.push_str(&thousands(int_value));
    if let Some(frac_part) = frac_part {
        out.push(',');
        out.push_str(frac_part);
    }
    out
}

/// Nome do dia da semana como no design (`Segunda`, `Terça`...).
pub fn weekday_name(day: Weekday) -> &'static str {
    match day {
        Weekday::Mon => "Segunda",
        Weekday::Tue => "Terça",
        Weekday::Wed => "Quarta",
        Weekday::Thu => "Quinta",
        Weekday::Fri => "Sexta",
        Weekday::Sat => "Sábado",
        Weekday::Sun => "Domingo",
    }
}

/// Inicial do dia da semana para faixas e cabeçalhos (`D S T Q Q S S` a partir de domingo).
pub fn weekday_initial(day: Weekday) -> char {
    match day {
        Weekday::Sun => 'D',
        Weekday::Mon | Weekday::Sat => 'S',
        Weekday::Tue => 'T',
        Weekday::Wed | Weekday::Thu => 'Q',
        Weekday::Fri => 'S',
    }
}

/// Mês por extenso, minúsculo (`novembro`). Mês fora de 1..=12 devolve vazio.
pub fn month_name(month: u32) -> &'static str {
    match month {
        1 => "janeiro",
        2 => "fevereiro",
        3 => "março",
        4 => "abril",
        5 => "maio",
        6 => "junho",
        7 => "julho",
        8 => "agosto",
        9 => "setembro",
        10 => "outubro",
        11 => "novembro",
        12 => "dezembro",
        _ => "",
    }
}

/// Mês abreviado, minúsculo (`nov`). Mês fora de 1..=12 devolve vazio.
pub fn month_abbr(month: u32) -> &'static str {
    match month {
        1 => "jan",
        2 => "fev",
        3 => "mar",
        4 => "abr",
        5 => "mai",
        6 => "jun",
        7 => "jul",
        8 => "ago",
        9 => "set",
        10 => "out",
        11 => "nov",
        12 => "dez",
        _ => "",
    }
}

/// Data por extenso do cabeçalho do Dashboard: `Segunda, 30 de novembro`.
pub fn full_date(date: NaiveDate) -> String {
    format!(
        "{}, {} de {}",
        weekday_name(date.weekday()),
        date.day(),
        month_name(date.month())
    )
}

/// Data por extenso em caixa alta ("Dia completo"): `SEGUNDA, 30 DE NOVEMBRO`.
pub fn full_date_upper(date: NaiveDate) -> String {
    full_date(date).to_uppercase()
}

/// Data curta: `30 nov`.
pub fn short_date(date: NaiveDate) -> String {
    format!("{} {}", date.day(), month_abbr(date.month()))
}

/// Saudação por período da hora local (0..=23).
///
/// PROVISÓRIO: os limites não estão no design. Adotados: `Bom dia` de 05h a 11h,
/// `Boa tarde` de 12h a 17h, `Boa noite` de 18h a 04h (docs/telas/dashboard.md).
pub fn greeting(hour: u32) -> &'static str {
    match hour {
        5..=11 => "Bom dia",
        12..=17 => "Boa tarde",
        _ => "Boa noite",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).expect("data válida")
    }

    #[test]
    fn thousands_uses_dot_separator() {
        assert_eq!(thousands(0), "0");
        assert_eq!(thousands(7), "7");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(1_000), "1.000");
        assert_eq!(thousands(1_480), "1.480");
        assert_eq!(thousands(12_345), "12.345");
        assert_eq!(thousands(1_234_567), "1.234.567");
    }

    #[test]
    fn thousands_keeps_sign() {
        assert_eq!(thousands(-1_480), "-1.480");
        assert_eq!(thousands(-5), "-5");
    }

    #[test]
    fn decimal_uses_comma_and_groups_thousands() {
        assert_eq!(decimal(1.75, 2), "1,75");
        assert_eq!(decimal(3.0, 1), "3,0");
        assert_eq!(decimal(3.0, 0), "3");
        assert_eq!(decimal(1_480.5, 1), "1.480,5");
        assert_eq!(decimal(0.0, 2), "0,00");
    }

    #[test]
    fn decimal_negative_only_when_nonzero_after_rounding() {
        assert_eq!(decimal(-2.5, 1), "-2,5");
        assert_eq!(decimal(-0.001, 1), "0,0");
    }

    #[test]
    fn full_date_reads_like_the_design() {
        // 30/11/2026 é segunda-feira.
        assert_eq!(full_date(date(2026, 11, 30)), "Segunda, 30 de novembro");
        assert_eq!(full_date(date(2026, 3, 1)), "Domingo, 1 de março");
        assert_eq!(full_date(date(2026, 12, 5)), "Sábado, 5 de dezembro");
    }

    #[test]
    fn full_date_upper_keeps_accents() {
        assert_eq!(
            full_date_upper(date(2026, 11, 30)),
            "SEGUNDA, 30 DE NOVEMBRO"
        );
        assert_eq!(full_date_upper(date(2026, 12, 1)), "TERÇA, 1 DE DEZEMBRO");
    }

    #[test]
    fn short_date_uses_abbreviated_month() {
        assert_eq!(short_date(date(2026, 11, 30)), "30 nov");
        assert_eq!(short_date(date(2026, 9, 2)), "2 set");
    }

    #[test]
    fn weekday_initials_follow_the_week() {
        let week = [
            Weekday::Sun,
            Weekday::Mon,
            Weekday::Tue,
            Weekday::Wed,
            Weekday::Thu,
            Weekday::Fri,
            Weekday::Sat,
        ];
        let initials: String = week.into_iter().map(weekday_initial).collect();
        assert_eq!(initials, "DSTQQSS");
    }

    #[test]
    fn month_names_cover_the_year_and_reject_others() {
        assert_eq!(month_name(1), "janeiro");
        assert_eq!(month_name(12), "dezembro");
        assert_eq!(month_name(0), "");
        assert_eq!(month_abbr(2), "fev");
        assert_eq!(month_abbr(13), "");
    }

    #[test]
    fn greeting_changes_by_period() {
        assert_eq!(greeting(0), "Boa noite");
        assert_eq!(greeting(4), "Boa noite");
        assert_eq!(greeting(5), "Bom dia");
        assert_eq!(greeting(11), "Bom dia");
        assert_eq!(greeting(12), "Boa tarde");
        assert_eq!(greeting(17), "Boa tarde");
        assert_eq!(greeting(18), "Boa noite");
        assert_eq!(greeting(23), "Boa noite");
    }
}
