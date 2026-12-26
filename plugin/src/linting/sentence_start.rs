//! `SpanishSentenceStart`: a sentence that starts with a small letter after a sentence that
//! clearly ended.
//!
//! Only a full stop counts. `?` and `!` also stand inside a sentence (*¿Vienes?, preguntó*) or in
//! a name (*Yahoo! compra otra empresa*).

use harper_core::linting::{Lint, LintKind, Linter};
use harper_core::spell::Dictionary;
use harper_core::{Document, Token, TokenStringExt};

use super::common::{like, lint, lower, replace};
use crate::messages::MessageLanguage;
use crate::parsers::is_abbreviation;
use crate::spell::words::is_correct;

/// Words that are also abbreviations with a full stop (*54,3 seg.*, *art. 5*). The full
/// stop after one says nothing about the end of the sentence.
const ALSO_ABBREVIATIONS: &[&str] = &["art", "col", "gral", "min", "prov", "red", "sec", "seg"];

pub struct SpanishSentenceStart<T: Dictionary> {
    dictionary: T,
    language: MessageLanguage,
}

impl<T: Dictionary> SpanishSentenceStart<T> {
    pub fn new(dictionary: T, language: MessageLanguage) -> Self {
        Self {
            dictionary,
            language,
        }
    }

    /// Does `sentence` end in a mark that really ends it, not in the full stop of an
    /// abbreviation, an initial, a number or a web address?
    fn is_finished(&self, document: &Document, sentence: &[Token]) -> bool {
        let mut from_end = sentence.iter().rev().filter(|t| !t.kind.is_whitespace());
        let Some(mark) = from_end.next() else {
            return false;
        };
        let source = document.get_source();
        if document.get_span_content(&mark.span) != ['.']
            || source
                .get(mark.span.end)
                .is_some_and(|c| !c.is_whitespace())
        {
            return false;
        }
        from_end.next().is_some_and(|t| {
            let word = document.get_span_content(&t.span);
            t.kind.is_word()
                && word.len() > 2
                && !is_abbreviation(word)
                && !ALSO_ABBREVIATIONS.contains(&lower(document, t).as_str())
                && is_correct(&self.dictionary, word)
        })
    }
}

impl<T: Dictionary> Linter for SpanishSentenceStart<T> {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let source = document.get_source();
        let mut lints = Vec::new();
        for paragraph in document.iter_paragraphs() {
            let mut previous: Option<&[Token]> = None;
            for sentence in paragraph.iter_sentences() {
                let before = previous.replace(sentence);
                let Some(first) = sentence.iter().find(|t| !t.kind.is_whitespace()) else {
                    continue;
                };
                let written = document.get_span_content(&first.span);
                let after = source.get(first.span.end);
                if !first.kind.is_word()
                    || !written[0].is_lowercase()
                    // `iPhone`, `mi-archivo`, `ejemplo.es`, `a)`: written so on purpose.
                    || written.iter().any(|c| c.is_uppercase())
                    || after.is_some_and(|c| matches!(c, '-' | '.' | ')' | '/' | '_'))
                    || is_abbreviation(written)
                    || !is_correct(&self.dictionary, written)
                    || !before.is_some_and(|s| self.is_finished(document, s))
                {
                    continue;
                }
                let text: String = written.iter().collect();
                let fixed = like(&['A'], &text);
                lints.push(lint(
                    first.span,
                    LintKind::Capitalization,
                    self.language
                        .pick(
                            "La frase empieza con mayúscula.",
                            "A sentence starts with a capital letter.",
                        )
                        .to_owned(),
                    vec![replace(&fixed)],
                ));
            }
        }
        lints
    }

    fn description(&self) -> &str {
        self.language.pick(
            "Busca frases que empiezan con minúscula.",
            "Finds sentences that start with a small letter.",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishSentenceStart;
    use crate::linting::testing::{assert_clean, assert_fix};
    use crate::messages::MessageLanguage;
    use crate::spell::spanish_dictionary;

    #[test]
    fn sentence_start() {
        let rule = || SpanishSentenceStart::new(spanish_dictionary(), MessageLanguage::Spanish);
        assert_fix(
            rule(),
            "Llegó a casa. después se fue.",
            "Llegó a casa. Después se fue.",
        );
        for text in [
            "Llegó a casa. Después se fue.",
            "Peras, manzanas, etc. son frutas.",
            "¿Vienes? preguntó ella.",
            "Yahoo! compra otra empresa.",
            "Corrió 54,3 seg. sin fallos.",
            "Vi a J. de la Vega en el bloque 3. en el sol.",
            "un título sin mayúscula",
        ] {
            assert_clean(rule(), text);
        }
    }
}
