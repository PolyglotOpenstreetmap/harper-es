//! Spaces. After `SlovakSpacing` and `SlovakNumberUnit` of sk-spell/harper-sk (Apache-2.0).
//!
//! - `SpanishSpacing`: two spaces between words, a space before `,` `.` `;` `!` `?`, and no space
//!   after a comma between two words;
//! - `SpanishNumberUnit`: a unit written against its number (`5km` → `5 km`). The percent sign is
//!   left alone: many publishers write `11%`, though the academies ask for `11 %`.

use harper_core::linting::{Lint, LintKind, Linter, Suggestion};
use harper_core::{Document, Span};

use super::common::{lint, replace};
use crate::messages::MessageLanguage;

fn is_space(c: char) -> bool {
    c == ' ' || c == '\u{a0}'
}

pub struct SpanishSpacing {
    language: MessageLanguage,
}

impl SpanishSpacing {
    pub fn new(language: MessageLanguage) -> Self {
        Self { language }
    }

    /// The lint for the run of spaces `start..end`, which has text on both sides.
    fn check_run(&self, source: &[char], start: usize, end: usize) -> Option<Lint> {
        if end - start >= 2 {
            let message = self
                .language
                .pick("Basta un espacio.", "Use one space between words.");
            return Some(lint(
                Span::new(start, end),
                LintKind::Formatting,
                message.to_owned(),
                vec![replace(" ")],
            ));
        }
        let mark = source[end];
        // `.5`, `:)`, `...` and `.NET` are something else.
        let ends_clause = source
            .get(end + 1)
            .is_none_or(|n| n.is_whitespace() || (mark != '.' && n.is_alphabetic()));
        (matches!(mark, ',' | ';' | '!' | '?' | '.')
            && source[start - 1].is_alphabetic()
            && ends_clause)
            .then(|| {
                let message = match self.language {
                    MessageLanguage::Spanish => format!("No va espacio delante de «{mark}»."),
                    MessageLanguage::English => format!("No space before “{mark}”."),
                };
                lint(
                    Span::new(start, end),
                    LintKind::Formatting,
                    message,
                    vec![Suggestion::Remove],
                )
            })
    }
}

impl Linter for SpanishSpacing {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let source = document.get_source();
        let mut lints = Vec::new();
        for i in 1..source.len() {
            if is_space(source[i]) && !source[i - 1].is_whitespace() {
                let end = i + source[i..].iter().take_while(|c| is_space(**c)).count();
                if source.get(end).is_some_and(|c| !c.is_whitespace()) {
                    lints.extend(self.check_run(source, i, end));
                }
            }
            if source[i] == ','
                && source[i - 1].is_alphabetic()
                && source.get(i + 1).is_some_and(|n| n.is_alphabetic())
            {
                let message = self.language.pick(
                    "Después de una coma va un espacio.",
                    "Put a space after the comma.",
                );
                lints.push(lint(
                    Span::new(i, i + 1),
                    LintKind::Formatting,
                    message.to_owned(),
                    vec![replace(", ")],
                ));
            }
        }
        lints
    }

    fn description(&self) -> &str {
        self.language.pick(
            "Busca espacios dobles, un espacio delante de un signo y la falta de espacio tras una coma.",
            "Finds double spaces, a space before punctuation and a missing space after a comma.",
        )
    }
}

/// Units of measure that go with a number.
pub const UNITS: &[&str] = &[
    "°C", "°F", "ºC", "mm", "cm", "dm", "km", "mg", "kg", "ml", "cl", "dl", "MB", "GB", "TB", "kB",
    "Hz", "kHz", "MHz", "GHz", "kW", "MW", "kWh", "MWh", "mAh", "km/h", "m²", "m³", "km²",
];

pub struct SpanishNumberUnit {
    language: MessageLanguage,
}

impl SpanishNumberUnit {
    pub fn new(language: MessageLanguage) -> Self {
        Self { language }
    }
}

/// The length of the unit at the start of `rest`, if a unit and nothing more stands there.
fn unit_length(rest: &[char]) -> Option<usize> {
    UNITS
        .iter()
        .filter(|unit| {
            rest.iter()
                .copied()
                .take(unit.chars().count())
                .eq(unit.chars())
        })
        .map(|unit| unit.chars().count())
        .filter(|&n| {
            rest.get(n)
                .is_none_or(|c| !c.is_alphanumeric() && !matches!(c, '-' | '/' | '²' | '³'))
        })
        .max()
}

impl Linter for SpanishNumberUnit {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let source = document.get_source();
        let mut lints = Vec::new();
        for i in 0..source.len() {
            if !source[i].is_ascii_digit() {
                continue;
            }
            let Some(length) = unit_length(&source[i + 1..]) else {
                continue;
            };
            let start = source[..i]
                .iter()
                .rposition(|c| !c.is_ascii_digit() && !matches!(c, ',' | '.'))
                .map_or(0, |p| p + 1);
            // `A4mm`, `x86-5km`: part of a code or a name.
            if start > 0 && (source[start - 1].is_alphanumeric() || source[start - 1] == '-') {
                continue;
            }
            let number: String = source[start..=i].iter().collect();
            let unit: String = source[i + 1..=i + length].iter().collect();
            let fixed = format!("{number} {unit}");
            let message = match self.language {
                MessageLanguage::Spanish => {
                    format!("Entre un número y su unidad va un espacio: «{fixed}».")
                }
                MessageLanguage::English => {
                    format!("Put a space between a number and its unit: “{fixed}”.")
                }
            };
            lints.push(lint(
                Span::new(start, i + 1 + length),
                LintKind::Formatting,
                message,
                vec![replace(&fixed)],
            ));
        }
        lints
    }

    fn description(&self) -> &str {
        self.language.pick(
            "Busca unidades pegadas al número, como «5km».",
            "Finds units written against their number, such as “5km”.",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::{SpanishNumberUnit, SpanishSpacing};
    use crate::linting::testing::{assert_clean, assert_fix};
    use crate::messages::MessageLanguage;

    #[test]
    fn spacing() {
        let rule = || SpanishSpacing::new(MessageLanguage::Spanish);
        assert_fix(rule(), "Está  bien.", "Está bien.");
        assert_fix(rule(), "Está bien , ¿no ?", "Está bien, ¿no?");
        assert_fix(rule(), "Peras,uvas y pan.", "Peras, uvas y pan.");
        assert_clean(rule(), "Una lista:\n  con .NET, 3,5 y más ...");
    }

    #[test]
    fn units() {
        let rule = || SpanishNumberUnit::new(MessageLanguage::Spanish);
        assert_fix(rule(), "Faltan 5km más.", "Faltan 5 km más.");
        assert_fix(rule(), "Hoy hay 21,5°C.", "Hoy hay 21,5 °C.");
        assert_fix(rule(), "Iba a 120km/h.", "Iba a 120 km/h.");
        assert_clean(rule(), "Son 5 km, 11%, un código 5km-B y un A4cm.");
    }
}
