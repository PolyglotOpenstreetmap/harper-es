//! `SpanishStressedA`: feminine nouns that begin with a stressed *a* take *el* (*el agua*), but
//! every other determiner stays feminine (*esta agua*, *la misma agua*).
//!
//! Only nouns that are not also verbs: *la arma* may be someone putting it together.

use harper_core::linting::{Lint, LintKind, Linter};
use harper_core::{Document, TokenStringExt};

use super::common::{is_capitalized, like, lint, next_word, replace, words_from};
use crate::messages::MessageLanguage;

const NOUNS: &[&str] = &[
    "agua", "águila", "alma", "hambre", "área", "aula", "ala", "hacha", "hada", "ánfora", "asma",
    "acta", "alga", "arpa", "ave", "arca", "haba", "ascua", "álgebra",
];

const DETERMINERS: &[(&str, &str)] = &[
    ("la", "el"),
    ("este", "esta"),
    ("ese", "esa"),
    ("aquel", "aquella"),
    ("mucho", "mucha"),
    ("poco", "poca"),
    ("tanto", "tanta"),
    ("otro", "otra"),
];

pub struct SpanishStressedA {
    language: MessageLanguage,
}

impl SpanishStressedA {
    pub fn new(language: MessageLanguage) -> Self {
        Self { language }
    }
}

impl Linter for SpanishStressedA {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        for sentence in document.iter_sentences() {
            for at in (0..sentence.len()).filter(|&i| sentence[i].kind.is_word()) {
                let (_, [determiner, noun]) = words_from::<2>(document, sentence, at);
                let Some((_, fixed)) = DETERMINERS.iter().find(|d| d.0 == determiner) else {
                    continue;
                };
                // *La Ave* is a name.
                let is_name =
                    next_word(sentence, at).is_none_or(|i| is_capitalized(document, &sentence[i]));
                if !NOUNS.contains(&noun.as_str()) || is_name {
                    continue;
                }
                let message = match self.language {
                    MessageLanguage::Spanish if *fixed != "el" => {
                        format!("«{noun}» es femenino: «{fixed} {noun}».")
                    }
                    MessageLanguage::English if *fixed != "el" => {
                        format!("“{noun}” is feminine: “{fixed} {noun}”.")
                    }
                    MessageLanguage::Spanish => {
                        format!("«{noun}» es femenino, pero lleva «el»: «{fixed} {noun}».")
                    }
                    MessageLanguage::English => {
                        format!("“{noun}” is feminine but takes “el”: “{fixed} {noun}”.")
                    }
                };
                lints.push(lint(
                    sentence[at].span,
                    LintKind::Agreement,
                    message,
                    vec![replace(&like(
                        document.get_span_content(&sentence[at].span),
                        fixed,
                    ))],
                ));
            }
        }
        lints
    }

    fn description(&self) -> &str {
        self.language.pick(
            "Busca «la agua» y «este agua» en lugar de «el agua» y «esta agua».",
            "Finds “la agua” and “este agua” for “el agua” and “esta agua”.",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishStressedA;
    use crate::linting::testing::{assert_clean, assert_fix};
    use crate::messages::MessageLanguage;

    #[test]
    fn stressed_a() {
        let rule = || SpanishStressedA::new(MessageLanguage::Spanish);
        assert_fix(rule(), "La agua está fría.", "El agua está fría.");
        assert_fix(
            rule(),
            "En este área hay poco hambre.",
            "En esta área hay poca hambre.",
        );
        for text in [
            "El agua fría, las aguas y esta agua.",
            "La alarma y la arena.",
            "Compra la pieza y la arma.",
            "La misma agua, un águila.",
        ] {
            assert_clean(rule(), text);
        }
    }
}
