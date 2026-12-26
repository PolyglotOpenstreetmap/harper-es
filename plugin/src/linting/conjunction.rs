//! `SpanishConjunction`: *y* becomes *e* before the sound of *i* (*padres e hijos*), and *o*
//! becomes *u* before that of *o* (*siete u ocho*).
//!
//! Not before a diphthong (*agua y hielo*), and not where the conjunction opens the sentence
//! (*¿Y Inés?*).

use harper_core::linting::{Lint, LintKind, Linter};
use harper_core::{Document, TokenStringExt};

use super::common::{clause_starts, lint, lower, next_word, replace};
use crate::messages::MessageLanguage;
use crate::spell::accents::plain;

pub struct SpanishConjunction {
    language: MessageLanguage,
}

impl SpanishConjunction {
    pub fn new(language: MessageLanguage) -> Self {
        Self { language }
    }
}

/// What the conjunction `word` should be before `next`, both in lowercase.
fn corrected(word: &str, next: &str) -> Option<&'static str> {
    let next = plain(&next.chars().collect::<Vec<_>>());
    let sound = next.strip_prefix(&['h']).unwrap_or(&next);
    let is_vowel = |c: Option<&char>| c.is_some_and(|c| "aeiou".contains(*c));
    match (word, sound) {
        (_, [_] | []) => None,
        ("y", ['i', rest @ ..]) if !is_vowel(rest.first()) => Some("e"),
        ("e", ['i', 'e', ..]) if next[0] == 'h' => Some("y"),
        ("o", ['o', ..]) => Some("u"),
        _ => None,
    }
}

impl Linter for SpanishConjunction {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        for sentence in document.iter_sentences() {
            for at in (0..sentence.len()).filter(|&i| sentence[i].kind.is_word()) {
                let written = document.get_span_content(&sentence[at].span);
                let ([c @ ('y' | 'e' | 'o')], false) = (written, clause_starts(sentence, at))
                else {
                    continue;
                };
                let Some(next) = next_word(sentence, at) else {
                    continue;
                };
                // How letters are read out is not known: *IBM*, *ONU*.
                let name = document.get_span_content(&sentence[next].span);
                if name.len() > 1 && name.iter().all(|c| !c.is_lowercase()) {
                    continue;
                }
                let following = lower(document, &sentence[next]);
                let Some(fixed) = corrected(&c.to_string(), &following) else {
                    continue;
                };
                let message = match self.language {
                    MessageLanguage::Spanish => {
                        format!("Delante de «{following}» se usa «{fixed}».")
                    }
                    MessageLanguage::English => format!("Use “{fixed}” before “{following}”."),
                };
                lints.push(lint(
                    sentence[at].span,
                    LintKind::Grammar,
                    message,
                    vec![replace(fixed)],
                ));
            }
        }
        lints
    }

    fn description(&self) -> &str {
        self.language.pick(
            "Busca «y» delante de «i» («padres y hijos») y «o» delante de «o» («siete o ocho»).",
            "Finds “y” before the sound of “i” and “o” before that of “o”.",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishConjunction;
    use crate::linting::testing::{assert_clean, assert_fix};
    use crate::messages::MessageLanguage;

    #[test]
    fn conjunctions() {
        let rule = || SpanishConjunction::new(MessageLanguage::Spanish);
        assert_fix(rule(), "Son padres y hijos.", "Son padres e hijos.");
        assert_fix(rule(), "España y Italia.", "España e Italia.");
        assert_fix(rule(), "Unos siete o ocho días.", "Unos siete u ocho días.");
        assert_fix(rule(), "Mujeres o hombres.", "Mujeres u hombres.");
        assert_fix(rule(), "Agua e hielo.", "Agua y hielo.");
        for text in [
            "Agua y hielo, padres e hijos.",
            "Carbón y hierro o acero.",
            "¿Y Inés? Y Isabel no vino.",
            "Protones y iones.",
            "La OTAN o ONU y IBM.",
            "Lee e interpreta uno u otro.",
        ] {
            assert_clean(rule(), text);
        }
    }
}
