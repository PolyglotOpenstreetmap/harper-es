//! `SpanishContraction`: *a el* is *al* and *de el* is *del*, unless the article belongs to a name
//! (*de El Salvador*) or the word is the pronoun *él* without its accent (*es de el*).

use harper_core::linting::{Lint, LintKind, Linter};
use harper_core::{Document, TokenStringExt};

use harper_core::Span;

use super::common::{clause_ends, like, lint, lower, next_word, replace};
use crate::messages::MessageLanguage;

/// After these the *el* is the pronoun: *a el le gusta*.
const AFTER_THE_PRONOUN: &[&str] = &["le", "lo", "se", "me", "te", "nos", "no", "y", "también"];

pub struct SpanishContraction {
    language: MessageLanguage,
}

impl SpanishContraction {
    pub fn new(language: MessageLanguage) -> Self {
        Self { language }
    }
}

impl Linter for SpanishContraction {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        for sentence in document.iter_sentences() {
            for at in (0..sentence.len()).filter(|&i| sentence[i].kind.is_word()) {
                let written = document.get_span_content(&sentence[at].span);
                let (contracted, apart) = match lower(document, &sentence[at]).as_str() {
                    "a" => ("al", "a él"),
                    "de" => ("del", "de él"),
                    _ => continue,
                };
                let Some(article) = next_word(sentence, at)
                    .filter(|&i| document.get_span_content(&sentence[i].span) == ['e', 'l'])
                else {
                    continue;
                };
                let following = next_word(sentence, article)
                    .map(|i| lower(document, &sentence[i]))
                    .unwrap_or_default();
                let fixes: &[&str] = if following == "mismo" {
                    &[contracted, apart]
                } else if clause_ends(sentence, article)
                    || AFTER_THE_PRONOUN.contains(&following.as_str())
                {
                    &[apart]
                } else {
                    &[contracted]
                };
                let message = match self.language {
                    MessageLanguage::Spanish => format!("Aquí se escribe «{}».", fixes[0]),
                    MessageLanguage::English => format!("Write “{}” here.", fixes[0]),
                };
                lints.push(lint(
                    Span::new(sentence[at].span.start, sentence[article].span.end),
                    LintKind::Grammar,
                    message,
                    fixes.iter().map(|f| replace(&like(written, f))).collect(),
                ));
            }
        }
        lints
    }

    fn description(&self) -> &str {
        self.language.pick(
            "Busca «a el» y «de el» en lugar de «al», «del», «a él» o «de él».",
            "Finds “a el” and “de el” for “al”, “del”, “a él” or “de él”.",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishContraction;
    use crate::linting::testing::{assert_clean, assert_fix};
    use crate::messages::MessageLanguage;

    #[test]
    fn contractions() {
        let rule = || SpanishContraction::new(MessageLanguage::Spanish);
        assert_fix(rule(), "Voy a el mercado.", "Voy al mercado.");
        assert_fix(rule(), "La casa de el alcalde.", "La casa del alcalde.");
        assert_fix(rule(), "Ese libro es de el.", "Ese libro es de él.");
        assert_fix(rule(), "A el le gusta.", "A él le gusta.");
        for text in [
            "Voy al mercado del pueblo.",
            "Viene de El Salvador.",
            "Es de él, a él le gusta.",
            "El título de «el Quijote».",
        ] {
            assert_clean(rule(), text);
        }
    }
}
