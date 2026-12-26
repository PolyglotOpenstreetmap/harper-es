//! `SpanishDequeismo`: *de* before *que* where the verb takes none (*pienso de que* → *pienso
//! que*, *es posible de que* → *es posible que*).
//!
//! Not in a question about something (*¿Qué piensas de que se vaya?*).

use harper_core::linting::{Lint, LintKind, Linter};
use harper_core::{Document, TokenStringExt};

use harper_core::Span;

use super::common::{lint, lower, replace, words_from};
use crate::messages::MessageLanguage;

/// Verbs of saying and thinking that never take *de* before *que*. Not *informar* or *advertir*,
/// which may.
const VERBS: &[&str] = &[
    "pienso",
    "piensa",
    "piensan",
    "pensamos",
    "pensaba",
    "creo",
    "cree",
    "creen",
    "creemos",
    "creía",
    "opino",
    "opina",
    "opinan",
    "digo",
    "dice",
    "dicen",
    "dijo",
    "dijeron",
    "decía",
    "afirma",
    "afirmó",
    "afirman",
    "considero",
    "considera",
    "consideran",
    "consideró",
    "supongo",
    "supone",
    "espero",
    "esperamos",
    "esperan",
    "manifestó",
    "aseguró",
    "comentó",
    "explicó",
    "parece",
    "resulta",
    "sostiene",
    "declaró",
    "señaló",
    "indicó",
];

const ADJECTIVES: &[&str] = &[
    "posible",
    "imposible",
    "probable",
    "necesario",
    "importante",
    "evidente",
    "obvio",
    "cierto",
    "lógico",
    "normal",
];

pub struct SpanishDequeismo {
    language: MessageLanguage,
}

impl SpanishDequeismo {
    pub fn new(language: MessageLanguage) -> Self {
        Self { language }
    }
}

impl Linter for SpanishDequeismo {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        for sentence in document.iter_sentences() {
            let asks = sentence
                .iter()
                .any(|t| t.kind.is_word() && lower(document, t) == "qué");
            if asks {
                continue;
            }
            for at in (0..sentence.len()).filter(|&i| sentence[i].kind.is_word()) {
                let (places, words) = words_from::<4>(document, sentence, at);
                let words = words.each_ref().map(String::as_str);
                let (de, que) = match words {
                    [verb, "de", "que", _] if VERBS.contains(&verb) => (1, 2),
                    ["es" | "era" | "sea", adjective, "de", "que"]
                        if ADJECTIVES.contains(&adjective) =>
                    {
                        (2, 3)
                    }
                    _ => continue,
                };
                let message = match self.language {
                    MessageLanguage::Spanish => {
                        format!("Sobra «de»: «{} que».", words[de - 1])
                    }
                    MessageLanguage::English => {
                        format!("No “de” here: “{} que”.", words[de - 1])
                    }
                };
                lints.push(lint(
                    Span::new(
                        sentence[places[de]].span.start,
                        sentence[places[que]].span.end,
                    ),
                    LintKind::Grammar,
                    message,
                    vec![replace("que")],
                ));
            }
        }
        lints
    }

    fn description(&self) -> &str {
        self.language.pick(
            "Busca el dequeísmo: «pienso de que», «es posible de que».",
            "Finds “de que” after verbs that take “que” alone: “pienso de que”.",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishDequeismo;
    use crate::linting::testing::{assert_clean, assert_fix};
    use crate::messages::MessageLanguage;

    #[test]
    fn dequeismo() {
        let rule = || SpanishDequeismo::new(MessageLanguage::Spanish);
        assert_fix(rule(), "Pienso de que vendrá.", "Pienso que vendrá.");
        assert_fix(
            rule(),
            "Es posible de que llueva.",
            "Es posible que llueva.",
        );
        for text in [
            "Pienso que vendrá.",
            "Estoy seguro de que vendrá.",
            "Me alegro de que vengas.",
            "¿Qué piensa de que se vaya?",
            "Está a la espera de que llegue.",
            "Nos informó de que vendría.",
        ] {
            assert_clean(rule(), text);
        }
    }
}
