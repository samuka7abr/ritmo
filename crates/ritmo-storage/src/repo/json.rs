//! JSON mínimo para o `template.payload`: o suficiente para escrever e ler o
//! `TemplateSnapshot` sem puxar `serde` (o domínio não tem serde e o storage só
//! precisa de objetos, listas, textos, números, booleanos e nulo).
//!
//! Escreve JSON válido (RFC 8259) e lê qualquer JSON válido, com limite de
//! profundidade para um payload corrompido não estourar a pilha.

/// Profundidade máxima de aninhamento aceita na leitura.
const MAX_DEPTH: usize = 32;

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    /// Campos na ordem em que foram escritos.
    Obj(Vec<(String, Json)>),
}

impl Json {
    pub(super) fn field(key: &str, value: Json) -> (String, Json) {
        (key.to_string(), value)
    }

    pub(super) fn opt_str(value: &Option<String>) -> Json {
        value.as_ref().map_or(Json::Null, |s| Json::Str(s.clone()))
    }

    pub(super) fn opt_num(value: Option<f64>) -> Json {
        value.map_or(Json::Null, Json::Num)
    }

    pub(super) fn to_text(&self) -> String {
        let mut out = String::new();
        self.write(&mut out);
        out
    }

    fn write(&self, out: &mut String) {
        match self {
            Json::Null => out.push_str("null"),
            Json::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
            // JSON não tem NaN nem infinito; `Display` do f64 é o menor texto que volta igual.
            Json::Num(value) if value.is_finite() => out.push_str(&value.to_string()),
            Json::Num(_) => out.push_str("null"),
            Json::Str(text) => write_string(out, text),
            Json::Arr(items) => {
                out.push('[');
                for (index, item) in items.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    item.write(out);
                }
                out.push(']');
            }
            Json::Obj(fields) => {
                out.push('{');
                for (index, (key, value)) in fields.iter().enumerate() {
                    if index > 0 {
                        out.push(',');
                    }
                    write_string(out, key);
                    out.push(':');
                    value.write(out);
                }
                out.push('}');
            }
        }
    }

    pub(super) fn parse(text: &str) -> Result<Json, String> {
        let mut parser = Parser { text, pos: 0 };
        let value = parser.value(0)?;
        parser.skip_whitespace();
        if parser.pos == text.len() {
            Ok(value)
        } else {
            Err(format!("texto sobrando na posição {}", parser.pos))
        }
    }
}

fn write_string(out: &mut String, text: &str) {
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => out.push_str(&format!("\\u{:04x}", u32::from(c))),
            c => out.push(c),
        }
    }
    out.push('"');
}

struct Parser<'a> {
    text: &'a str,
    pos: usize,
}

impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.pos).copied()
    }

    fn next_char(&mut self) -> Option<char> {
        let c = self.text.get(self.pos..)?.chars().next()?;
        self.pos += c.len_utf8();
        Some(c)
    }

    fn skip_whitespace(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.pos += 1;
        }
    }

    fn expect(&mut self, byte: u8) -> Result<(), String> {
        if self.peek() == Some(byte) {
            self.pos += 1;
            Ok(())
        } else {
            Err(format!(
                "esperava '{}' na posição {}",
                char::from(byte),
                self.pos
            ))
        }
    }

    fn literal(&mut self, word: &str, value: Json) -> Result<Json, String> {
        if self
            .text
            .get(self.pos..)
            .is_some_and(|rest| rest.starts_with(word))
        {
            self.pos += word.len();
            Ok(value)
        } else {
            Err(format!("valor inválido na posição {}", self.pos))
        }
    }

    fn value(&mut self, depth: usize) -> Result<Json, String> {
        if depth > MAX_DEPTH {
            return Err("aninhamento fundo demais".to_string());
        }
        self.skip_whitespace();
        match self.peek() {
            Some(b'n') => self.literal("null", Json::Null),
            Some(b't') => self.literal("true", Json::Bool(true)),
            Some(b'f') => self.literal("false", Json::Bool(false)),
            Some(b'"') => self.string().map(Json::Str),
            Some(b'[') => self.array(depth),
            Some(b'{') => self.object(depth),
            Some(b'-' | b'0'..=b'9') => self.number(),
            _ => Err(format!("valor esperado na posição {}", self.pos)),
        }
    }

    fn number(&mut self) -> Result<Json, String> {
        let start = self.pos;
        while matches!(
            self.peek(),
            Some(b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
        ) {
            self.pos += 1;
        }
        let token = self.text.get(start..self.pos).unwrap_or_default();
        token
            .parse::<f64>()
            .ok()
            .filter(|number| number.is_finite())
            .map(Json::Num)
            .ok_or_else(|| format!("número inválido na posição {start}"))
    }

    fn hex4(&mut self) -> Result<u32, String> {
        let digits = self
            .text
            .get(self.pos..self.pos + 4)
            .ok_or("escape \\u incompleto")?;
        if !digits.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err("escape \\u inválido".to_string());
        }
        let unit = u32::from_str_radix(digits, 16).map_err(|_| "escape \\u inválido")?;
        self.pos += 4;
        Ok(unit)
    }

    fn string(&mut self) -> Result<String, String> {
        self.expect(b'"')?;
        let mut out = String::new();
        loop {
            let c = self.next_char().ok_or("texto não terminado")?;
            match c {
                '"' => return Ok(out),
                '\\' => out.push(self.escape()?),
                c if u32::from(c) < 0x20 => {
                    return Err("caractere de controle no texto".to_string());
                }
                c => out.push(c),
            }
        }
    }

    fn escape(&mut self) -> Result<char, String> {
        let c = self.next_char().ok_or("escape incompleto")?;
        Ok(match c {
            '"' => '"',
            '\\' => '\\',
            '/' => '/',
            'b' => '\u{8}',
            'f' => '\u{c}',
            'n' => '\n',
            'r' => '\r',
            't' => '\t',
            'u' => {
                let unit = self.hex4()?;
                let code = if (0xD800..0xDC00).contains(&unit) {
                    // Par substituto: o escape seguinte completa o caractere.
                    if self.next_char() != Some('\\') || self.next_char() != Some('u') {
                        return Err("par substituto incompleto".to_string());
                    }
                    let low = self.hex4()?;
                    if !(0xDC00..0xE000).contains(&low) {
                        return Err("par substituto inválido".to_string());
                    }
                    0x10000 + ((unit - 0xD800) << 10) + (low - 0xDC00)
                } else {
                    unit
                };
                char::from_u32(code).ok_or("escape \\u inválido")?
            }
            other => return Err(format!("escape inválido '\\{other}'")),
        })
    }

    fn array(&mut self, depth: usize) -> Result<Json, String> {
        self.expect(b'[')?;
        let mut items = Vec::new();
        self.skip_whitespace();
        if self.peek() == Some(b']') {
            self.pos += 1;
            return Ok(Json::Arr(items));
        }
        loop {
            items.push(self.value(depth + 1)?);
            self.skip_whitespace();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Ok(Json::Arr(items));
                }
                _ => return Err(format!("esperava ',' ou ']' na posição {}", self.pos)),
            }
        }
    }

    fn object(&mut self, depth: usize) -> Result<Json, String> {
        self.expect(b'{')?;
        let mut fields = Vec::new();
        self.skip_whitespace();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            return Ok(Json::Obj(fields));
        }
        loop {
            self.skip_whitespace();
            let key = self.string()?;
            self.skip_whitespace();
            self.expect(b':')?;
            fields.push((key, self.value(depth + 1)?));
            self.skip_whitespace();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return Ok(Json::Obj(fields));
                }
                _ => return Err(format!("esperava ',' ou '}}' na posição {}", self.pos)),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round_trip(json: &Json) -> Json {
        Json::parse(&json.to_text()).expect("o que se escreve se lê")
    }

    #[test]
    fn writes_compact_json_and_reads_it_back() {
        let json = Json::Obj(vec![
            Json::field("a", Json::Num(1.0)),
            Json::field(
                "b",
                Json::Arr(vec![Json::Null, Json::Bool(true), Json::Num(-2.5)]),
            ),
            Json::field("c", Json::Str("x".to_string())),
        ]);
        assert_eq!(json.to_text(), r#"{"a":1,"b":[null,true,-2.5],"c":"x"}"#);
        assert_eq!(round_trip(&json), json);
    }

    #[test]
    fn strings_escape_quotes_backslashes_and_control_characters() {
        let text = "aspas \" barra \\ linha\nnova\ttab\u{1} é 🏋️";
        let json = Json::Str(text.to_string());
        assert_eq!(round_trip(&json), json);
        assert!(!json.to_text().contains('\n'));
    }

    #[test]
    fn numbers_round_trip_exactly() {
        for value in [
            0.0,
            0.1 + 0.2,
            1.0 / 3.0,
            2400.0,
            1e-7,
            123_456_789.012_345_68,
        ] {
            assert_eq!(round_trip(&Json::Num(value)), Json::Num(value), "{value}");
        }
    }

    #[test]
    fn reads_standard_json_with_whitespace_and_unicode_escapes() {
        let parsed = Json::parse(" { \"k\" : [ 1 , 2 ] , \"s\" : \"\\u00e9\\ud83c\\udfcb\" } ")
            .expect("JSON válido");
        assert_eq!(
            parsed,
            Json::Obj(vec![
                Json::field("k", Json::Arr(vec![Json::Num(1.0), Json::Num(2.0)])),
                Json::field("s", Json::Str("é🏋".to_string())),
            ])
        );
    }

    #[test]
    fn rejects_malformed_input() {
        for text in [
            "",
            "{",
            "[1,",
            "{\"a\"}",
            "{\"a\":}",
            "tru",
            "\"abc",
            "[1] 2",
            "01x",
            "{'a':1}",
            "\"\\x\"",
            "\"\\ud800\"",
        ] {
            assert!(Json::parse(text).is_err(), "deveria recusar {text:?}");
        }
    }

    #[test]
    fn deep_nesting_is_refused_instead_of_overflowing_the_stack() {
        let text = "[".repeat(10_000);
        assert!(Json::parse(&text).is_err());
    }
}
