//! `SpanishRepeatedWord`: a small word typed twice (`de de`). Only words that never follow
//! themselves in a correct sentence; *nos nos* and *no no* may.

use harper_core::linting::{Lint, LintKind, Linter, Suggestion};
use harper_core::{Document, Span, TokenStringExt};

use super::common::{clause_starts, lint, lower, next_word, previous_word};
use crate::messages::MessageLanguage;

const WORDS: &[&str] = &[
    "de", "del", "la", "el", "en", "y", "a", "al", "los", "las", "un", "una", "con", "por", "su",
    "sus", "que", "se", "es",
];

pub struct SpanishRepeatedWord {
    language: MessageLanguage,
}

impl SpanishRepeatedWord {
    pub fn new(language: MessageLanguage) -> Self {
        Self { language }
    }
}

impl Linter for SpanishRepeatedWord {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        for sentence in document.iter_sentences() {
            for at in (0..sentence.len()).filter(|&i| sentence[i].kind.is_word()) {
                let word = lower(document, &sentence[at]);
                let Some(next) = next_word(sentence, at) else {
                    continue;
                };
                let second = document.get_span_content(&sentence[next].span);
                // `la La Rioja`: the second one starts a name.
                if !WORDS.contains(&word.as_str()) || !second.iter().copied().eq(word.chars()) {
                    continue;
                }
                // `los Y y los Z`: the first one is a name.
                if document.get_span_content(&sentence[at].span)[0].is_uppercase()
                    && !clause_starts(sentence, at)
                {
                    continue;
                }
                // `la la la`: singing.
                if [previous_word(sentence, at), next_word(sentence, next)]
                    .into_iter()
                    .flatten()
                    .any(|i| lower(document, &sentence[i]) == word)
                {
                    continue;
                }
                lints.push(lint(
                    Span::new(sentence[at].span.end, sentence[next].span.end),
                    LintKind::Repetition,
                    match self.language {
                        MessageLanguage::Spanish => format!("«{word}» está escrito dos veces."),
                        MessageLanguage::English => format!("“{word}” is written twice."),
                    },
                    vec![Suggestion::Remove],
                ));
            }
        }
        lints
    }

    fn description(&self) -> &str {
        self.language.pick(
            "Busca palabras cortas escritas dos veces por descuido, como «de de».",
            "Finds small words typed twice by accident, such as “de de”.",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishRepeatedWord;
    use crate::linting::testing::{assert_clean, assert_fix};
    use crate::messages::MessageLanguage;

    #[test]
    fn repeated_words() {
        let rule = || SpanishRepeatedWord::new(MessageLanguage::Spanish);
        assert_fix(rule(), "Está en la la mesa.", "Está en la mesa.");
        assert_fix(rule(), "El el libro es suyo.", "El libro es suyo.");
        assert_clean(rule(), "No, no nos nos vamos. Cantaba la la la.");
        assert_clean(
            rule(),
            "El vino de la La Rioja, los comandos Y y los demás.",
        );
    }
}
