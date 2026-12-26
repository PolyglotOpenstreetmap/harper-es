//! `SpanishOpeningMark`: a question or exclamation without `¿` or `¡` (*Vienes mañana?*).
//!
//! The marks may be mixed (*¡Qué has hecho?*), so either one will do. Where in the sentence the
//! question begins is the writer's to say (*Si llueve, ¿vienes?*); the suggestion puts the mark at
//! the start of the sentence.

use harper_core::linting::{Lint, LintKind, Linter};
use harper_core::spell::Dictionary;
use harper_core::{Document, Span, Token, TokenStringExt};

use super::common::{lint, replace};
use crate::messages::MessageLanguage;
use crate::spell::words::is_correct;

pub struct SpanishOpeningMark<T: Dictionary> {
    dictionary: T,
    language: MessageLanguage,
}

impl<T: Dictionary> SpanishOpeningMark<T> {
    pub fn new(dictionary: T, language: MessageLanguage) -> Self {
        Self {
            dictionary,
            language,
        }
    }

    /// The first word of the sentence that the mark at `mark` closes, if the text between them
    /// is Spanish and has no opening mark.
    fn unopened<'a>(
        &self,
        source: &[char],
        paragraph: &'a [Token],
        mark: usize,
    ) -> Option<&'a Token> {
        let start = paragraph.first()?.span.start;
        let before = &source[start..mark];
        let previous = before
            .iter()
            .rposition(|c| matches!(c, '¿' | '¡' | '?' | '!'));
        if previous.is_some_and(|p| matches!(before[p], '¿' | '¡')) {
            return None;
        }
        // Where the sentence starts: after a full stop, a colon, a quotation mark or a dash.
        let opens = |i: usize| match before[i] {
            '.' | ':' | '…' | ';' => before.get(i + 1).is_some_and(|c| c.is_whitespace()),
            '-' => before.get(i + 1) == Some(&' '),
            '\n' | '"' | '“' | '«' | '(' | '[' | '—' | '–' => true,
            _ => false,
        };
        let from = start
            + (0..before.len())
                .rev()
                .find(|&i| opens(i))
                .map_or(0, |i| i + 1)
                .max(previous.map_or(0, |p| p + 1));
        let words: Vec<&Token> = paragraph
            .iter()
            .filter(|t| t.kind.is_word() && (from..mark).contains(&t.span.start))
            .collect();
        let known = words
            .iter()
            .filter(|t| is_correct(&self.dictionary, &source[t.span.start..t.span.end]))
            .count();
        // *Yahoo!*, *What else?* and other names and quotations.
        (!words.is_empty() && known * 5 >= words.len() * 4).then(|| words[0])
    }
}

impl<T: Dictionary> Linter for SpanishOpeningMark<T> {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let source = document.get_source();
        let mut lints = Vec::new();
        for paragraph in document.iter_paragraphs() {
            let Some(whole) = paragraph.span() else {
                continue;
            };
            for mark in whole.start + 1..whole.end {
                let sign = match source[mark] {
                    '?' => '¿',
                    '!' => '¡',
                    _ => continue,
                };
                let rest = source[mark..]
                    .iter()
                    .skip_while(|c| matches!(c, '?' | '!' | '.' | '…'))
                    .collect::<Vec<_>>();
                // `(?)`, `?id=5`, and *Yahoo! compra*, where the sentence goes on.
                // A title in the text: *Ja hi som! (TV-3)*.
                let is_title = rest.iter().find(|c| !c.is_whitespace()) == Some(&&'(');
                let ends = !is_title
                    && rest.first().is_none_or(|c| {
                        c.is_whitespace() || matches!(c, '"' | '”' | '»' | ')' | ']' | '—' | '\'')
                    })
                    && rest
                        .iter()
                        .find(|c| c.is_alphanumeric())
                        .is_none_or(|c| !c.is_lowercase());
                if !ends
                    || !(source[mark - 1].is_alphanumeric() || "»”\")".contains(source[mark - 1]))
                {
                    continue;
                }
                let Some(first) = self.unopened(source, paragraph, mark) else {
                    continue;
                };
                let word: String = source[first.span.start..first.span.end].iter().collect();
                let message = match self.language {
                    MessageLanguage::Spanish => {
                        format!("Falta el signo de apertura «{sign}» donde empieza la frase.")
                    }
                    MessageLanguage::English => {
                        format!("Spanish puts “{sign}” where the question or exclamation begins.")
                    }
                };
                lints.push(lint(
                    Span::new(first.span.start, first.span.end),
                    LintKind::Punctuation,
                    message,
                    vec![replace(&format!("{sign}{word}"))],
                ));
            }
        }
        lints
    }

    fn description(&self) -> &str {
        self.language.pick(
            "Busca preguntas y exclamaciones sin «¿» o «¡» al principio.",
            "Finds questions and exclamations without “¿” or “¡” at the start.",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishOpeningMark;
    use crate::linting::testing::{assert_clean, assert_fix};
    use crate::messages::MessageLanguage;
    use crate::spell::spanish_dictionary;

    #[test]
    fn opening_marks() {
        let rule = || SpanishOpeningMark::new(spanish_dictionary(), MessageLanguage::Spanish);
        assert_fix(rule(), "Vienes mañana?", "¿Vienes mañana?");
        assert_fix(
            rule(),
            "Hola. Qué alegría verte!",
            "Hola. ¡Qué alegría verte!",
        );
        assert_fix(rule(), "¿Sí? Y cuándo?", "¿Sí? ¿Y cuándo?");
        assert_fix(rule(), "Preguntó: «Quién es?»", "Preguntó: «¿Quién es?»");
        assert_fix(rule(), "- Cómo lo saben?", "- ¿Cómo lo saben?");
        for text in [
            "¿Vienes mañana? ¡Claro!",
            "Si llueve, ¿vienes igual?",
            "¡Qué has hecho?",
            "¿Llega a las 5 p. m. o más tarde?",
            "Yahoo! compra otra empresa.",
            "El programa «What else?» es inglés.",
            "Presenta el programa Hola! (TV-3).",
            "Nació en 1520 (?) en Toledo.",
            "Mira example.com/?id=5 cuando puedas.",
        ] {
            assert_clean(rule(), text);
        }
    }
}
