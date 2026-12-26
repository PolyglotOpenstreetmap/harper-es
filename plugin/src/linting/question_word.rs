//! `SpanishQuestionWord`: a question word without its accent right after `¿` (*¿Donde estás?*),
//! and *¿Porque…?* for *¿Por qué…?*.
//!
//! Most of these words may also open a question without being one (*¿Que no vienes?*,
//! *¿Como siempre?*), so the next word decides.

use harper_core::linting::{Lint, LintKind, Linter};
use harper_core::{Document, Token};

use super::common::{like, lint, replace, words_from};
use crate::messages::MessageLanguage;

/// `(as written, as it should be, the words after it that make it a question word)`.
const QUESTIONS: &[(&str, &str, &[&str])] = &[
    (
        "que",
        "qué",
        &[
            "hora",
            "tal",
            "haces",
            "hago",
            "hacemos",
            "pasa",
            "pasó",
            "significa",
            "opinas",
            "piensas",
            "dices",
            "buscas",
            "tipo",
            "clase",
            "día",
        ],
    ),
    (
        "como",
        "cómo",
        &[
            "estás", "está", "están", "te", "se", "puedo", "puede", "podemos", "hago", "hacer",
            "es", "fue", "llegar", "va", "vas", "van", "funciona", "sabes",
        ],
    ),
    (
        "donde",
        "dónde",
        &[
            "está", "estás", "están", "estaba", "es", "vives", "vive", "puedo", "hay", "queda",
            "vas", "van", "fue", "trabajas",
        ],
    ),
    ("cuando", "cuándo", &["fue", "será", "nació"]),
    (
        "quien",
        "quién",
        &[
            "es", "eres", "fue", "era", "sabe", "puede", "ha", "va", "dijo",
        ],
    ),
    ("quienes", "quiénes", &["son", "fueron", "eran", "van"]),
    ("cual", "cuál", &["es", "fue", "era", "será"]),
    ("cuales", "cuáles", &["son", "fueron", "eran", "serán"]),
    (
        "cuanto",
        "cuánto",
        &[
            "cuesta", "vale", "tiempo", "dinero", "mide", "pesa", "falta", "es",
        ],
    ),
    ("cuantos", "cuántos", &[]),
    ("cuantas", "cuántas", &[]),
];

pub struct SpanishQuestionWord {
    language: MessageLanguage,
}

impl SpanishQuestionWord {
    pub fn new(language: MessageLanguage) -> Self {
        Self { language }
    }
}

/// How `word` should be written before `next`, if not as it is.
fn corrected(word: &str, next: &str) -> Option<&'static str> {
    if word == "porque" {
        return (!["sí", "si", "no", ""].contains(&next)).then_some("por qué");
    }
    QUESTIONS
        .iter()
        .find(|(wrong, _, after)| {
            *wrong == word && !next.is_empty() && (after.is_empty() || after.contains(&next))
        })
        .map(|q| q.1)
}

impl Linter for SpanishQuestionWord {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let source = document.get_source();
        let tokens: &[Token] = document.get_tokens();
        (0..tokens.len())
            .filter(|&at| {
                let start = tokens[at].span.start;
                tokens[at].kind.is_word() && start > 0 && source[start - 1] == '¿'
            })
            .filter_map(|at| {
                let (_, [word, next]) = words_from::<2>(document, tokens, at);
                let fixed = corrected(&word, &next)?;
                let message = match self.language {
                    MessageLanguage::Spanish => format!("Al preguntar se escribe «{fixed}»."),
                    MessageLanguage::English => format!("In a question it is “{fixed}”."),
                };
                Some(lint(
                    tokens[at].span,
                    LintKind::Spelling,
                    message,
                    vec![replace(&like(
                        document.get_span_content(&tokens[at].span),
                        fixed,
                    ))],
                ))
            })
            .collect()
    }

    fn description(&self) -> &str {
        self.language.pick(
            "Busca interrogativos sin tilde: «¿Donde estás?», «¿Porque lloras?».",
            "Finds question words without their accent: “¿Donde estás?”, “¿Porque lloras?”.",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishQuestionWord;
    use crate::linting::testing::{assert_clean, assert_fix};
    use crate::messages::MessageLanguage;

    #[test]
    fn question_words() {
        let rule = || SpanishQuestionWord::new(MessageLanguage::Spanish);
        assert_fix(rule(), "¿Donde estás?", "¿Dónde estás?");
        assert_fix(rule(), "¿Porque lloras?", "¿Por qué lloras?");
        assert_fix(rule(), "Oye, ¿que hora es?", "Oye, ¿qué hora es?");
        assert_fix(rule(), "¿Cuantos años tienes?", "¿Cuántos años tienes?");
        for text in [
            "¿Dónde estás? ¿Por qué lloras?",
            "¿Que no vienes?",
            "¿Como siempre?",
            "¿Porque no?",
            "¿Cuando llueve, qué haces?",
            "Voy donde estás, porque lloras.",
        ] {
            assert_clean(rule(), text);
        }
    }
}
