//! `SpanishDateCapital`: months and days of the week take a small letter (*el 5 de mayo de 2024*,
//! *el lunes 3*). Only in a date, because *Plaza de Mayo*, *Viernes Santo* and *Julio* are names.

use harper_core::linting::{Lint, LintKind, Linter};
use harper_core::{Document, Token, TokenStringExt};

use super::common::{is_capitalized, lint, lower, next_word, previous_word, replace};
use crate::messages::MessageLanguage;

const MONTHS: &[&str] = &[
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "setiembre",
    "octubre",
    "noviembre",
    "diciembre",
];

const DAYS: &[&str] = &[
    "lunes",
    "martes",
    "miércoles",
    "jueves",
    "viernes",
    "sábado",
    "domingo",
];

pub struct SpanishDateCapital {
    language: MessageLanguage,
}

impl SpanishDateCapital {
    pub fn new(language: MessageLanguage) -> Self {
        Self { language }
    }
}

/// The token next to `tokens[at]` past white space, if it is a number: before it or after it.
fn has_number(tokens: &[Token], at: usize, after: bool) -> bool {
    let found = if after {
        tokens[at + 1..].iter().find(|t| !t.kind.is_space())
    } else {
        tokens[..at].iter().rfind(|t| !t.kind.is_space())
    };
    found.is_some_and(|t| t.kind.is_number())
}

/// Is the word at `at` the month in *5 de Mayo de 2024*?
fn is_month_of_a_date(document: &Document, tokens: &[Token], at: usize) -> bool {
    let of = |i: &usize| ["de", "del"].contains(&lower(document, &tokens[*i]).as_str());
    let day = previous_word(tokens, at)
        .filter(of)
        .is_some_and(|i| has_number(tokens, i, false));
    let year = has_number(tokens, at, true)
        || next_word(tokens, at)
            .filter(of)
            .is_some_and(|i| has_number(tokens, i, true));
    day && year
}

impl Linter for SpanishDateCapital {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        for sentence in document.iter_sentences() {
            for at in (0..sentence.len()).filter(|&i| sentence[i].kind.is_word()) {
                let word = lower(document, &sentence[at]);
                let in_date = (MONTHS.contains(&word.as_str())
                    && is_month_of_a_date(document, sentence, at))
                    || (DAYS.contains(&word.as_str())
                        && previous_word(sentence, at).is_some_and(|i| {
                            ["el", "este", "del", "al"]
                                .contains(&lower(document, &sentence[i]).as_str())
                        })
                        && has_number(sentence, at, true));
                if !in_date || !is_capitalized(document, &sentence[at]) {
                    continue;
                }
                lints.push(lint(
                    sentence[at].span,
                    LintKind::Capitalization,
                    self.language
                        .pick(
                            "Los meses y los días de la semana se escriben con minúscula.",
                            "Months and days of the week take a small letter in Spanish.",
                        )
                        .to_owned(),
                    vec![replace(&word)],
                ));
            }
        }
        lints
    }

    fn description(&self) -> &str {
        self.language.pick(
            "Busca meses y días de la semana con mayúscula en una fecha.",
            "Finds months and days of the week with a capital in a date.",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishDateCapital;
    use crate::linting::testing::{assert_clean, assert_fix};
    use crate::messages::MessageLanguage;

    #[test]
    fn dates() {
        let rule = || SpanishDateCapital::new(MessageLanguage::Spanish);
        assert_fix(
            rule(),
            "Nació el 5 de Mayo de 1990.",
            "Nació el 5 de mayo de 1990.",
        );
        assert_fix(rule(), "Viene el Lunes 3.", "Viene el lunes 3.");
        for text in [
            "Nació el 5 de mayo de 1990.",
            "La Plaza de Mayo y el Viernes Santo.",
            "Vive en la calle 25 de Mayo.",
            "Habló con Julio en 1990.",
        ] {
            assert_clean(rule(), text);
        }
    }
}
