//! `SpanishHaber`: the verb *haber* and the words that sound like it.
//!
//! - *haber* that says something exists has no plural: *hubieron muchos* → *hubo muchos*,
//!   *van a haber varios* → *va a haber varios*, *han habido* → *ha habido*;
//! - *haber si* → *a ver si*;
//! - *ha echo* → *ha hecho*, *de echo* → *de hecho*;
//! - *a sido* → *ha sido*;
//! - *ahí que ir* → *hay que ir*, *por hay* → *por ahí*.

use harper_core::linting::{Lint, LintKind, Linter};
use harper_core::spell::Dictionary;
use harper_core::{Document, Span, Token, TokenStringExt};

use super::common::{clause_starts, like, lint, lower, previous_word, replace, words_from};
use crate::messages::MessageLanguage;

const PLURALS: &[(&str, &str)] = &[
    ("hubieron", "hubo"),
    ("habían", "había"),
    ("habrán", "habrá"),
    ("habrían", "habría"),
    ("hayan", "haya"),
    ("hubieran", "hubiera"),
    ("hubiesen", "hubiese"),
];

/// Verbs that pass the plural on to *haber*: *pueden haber*.
const HELPERS: &[(&str, &str)] = &[
    ("pueden", "puede"),
    ("podían", "podía"),
    ("podrían", "podría"),
    ("deben", "debe"),
    ("deberían", "debería"),
    ("suelen", "suele"),
    ("van", "va"),
    ("iban", "iba"),
];

/// What counts the things that exist. With a participle after it (*habían dos llegado*) no one
/// writes these, so they show that *haber* stands alone.
const QUANTITIES: &[&str] = &[
    "muchos",
    "muchas",
    "muchísimos",
    "muchísimas",
    "varios",
    "varias",
    "algunos",
    "algunas",
    "pocos",
    "pocas",
    "bastantes",
    "demasiados",
    "demasiadas",
    "tantos",
    "tantas",
    "dos",
    "tres",
    "cuatro",
    "cinco",
    "seis",
    "siete",
    "ocho",
    "nueve",
    "diez",
    "veinte",
    "cien",
    "cientos",
    "miles",
];

const AUXILIARIES: &[&str] = &[
    "he",
    "has",
    "ha",
    "hemos",
    "habéis",
    "han",
    "había",
    "habías",
    "habíamos",
    "habían",
    "habrá",
    "habría",
    "haya",
    "hayan",
    "hubiera",
    "haber",
    "habiendo",
];

/// Something is wrong from the word at `at` on: how many words, and what they should be.
struct Finding {
    words: usize,
    fixed: String,
    plural: bool,
}

pub struct SpanishHaber<T: Dictionary> {
    dictionary: T,
    language: MessageLanguage,
}

impl<T: Dictionary> SpanishHaber<T> {
    pub fn new(dictionary: T, language: MessageLanguage) -> Self {
        Self {
            dictionary,
            language,
        }
    }

    fn is_infinitive(&self, word: &str) -> bool {
        ["ar", "er", "ir"].iter().any(|e| word.ends_with(e))
            && self
                .dictionary
                .get_word_metadata_str(word)
                .is_some_and(|m| m.is_verb())
    }

    fn check(&self, document: &Document, tokens: &[Token], at: usize) -> Option<Finding> {
        let (places, words) = words_from::<5>(document, tokens, at);
        let [first, second, third, fourth, fifth] = words.each_ref().map(String::as_str);
        let counts = |quantity: &str, noun: &str| {
            QUANTITIES.contains(&quantity) && !["veces", "años", ""].contains(&noun)
        };
        let singular = |table: &[(&str, &str)], verb: &str| {
            table
                .iter()
                .find(|(plural, _)| *plural == verb)
                .map(|(_, singular)| (*singular).to_owned())
        };
        let plural = |words, fixed| {
            Some(Finding {
                words,
                fixed,
                plural: true,
            })
        };
        let wrong = |words, fixed: &str| {
            Some(Finding {
                words,
                fixed: fixed.to_owned(),
                plural: false,
            })
        };
        if let Some(fixed) = singular(PLURALS, first).filter(|_| counts(second, third)) {
            return plural(1, fixed);
        }
        if let Some(helper) = singular(HELPERS, first) {
            if second == "haber" && counts(third, fourth) {
                return plural(2, format!("{helper} haber"));
            }
            if second == "a" && third == "haber" && counts(fourth, fifth) {
                return plural(3, format!("{helper} a haber"));
            }
        }
        let before = || {
            previous_word(tokens, at)
                .map(|i| lower(document, &tokens[i]))
                .unwrap_or_default()
        };
        match (first, second) {
            ("han", "habido") => plural(2, "ha habido".into()),
            ("haber", "si") if clause_starts(tokens, at) => wrong(1, "a ver"),
            ("vamos", "haber") => wrong(2, "vamos a ver"),
            (auxiliary, "echo") if AUXILIARIES.contains(&auxiliary) => {
                wrong(2, &format!("{auxiliary} hecho"))
            }
            // *Echo de menos* may follow a phrase that ends in *de*.
            ("de", "echo") if third != "de" => wrong(2, "de hecho"),
            ("a", "sido" | "habido" | "podido") => wrong(1, "ha"),
            ("ay" | "ahí", "que") if self.is_infinitive(third) && before() != "de" => {
                wrong(1, "hay")
            }
            ("por", "hay") if tokens[places[1]].span.end == document.get_source().len() => {
                wrong(2, "por ahí")
            }
            ("por", "hay") if third.is_empty() || ["cerca", "arriba", "abajo"].contains(&third) => {
                wrong(2, "por ahí")
            }
            ("hay", "está" | "están" | "estaba" | "viene" | "vienen") => wrong(1, "ahí"),
            _ => None,
        }
    }
}

impl<T: Dictionary> Linter for SpanishHaber<T> {
    fn lint(&mut self, document: &Document) -> Vec<Lint> {
        let mut lints = Vec::new();
        for sentence in document.iter_sentences() {
            for at in (0..sentence.len()).filter(|&i| sentence[i].kind.is_word()) {
                let Some(found) = self.check(document, sentence, at) else {
                    continue;
                };
                let (places, _) = words_from::<5>(document, sentence, at);
                let fixed = &found.fixed;
                let message = match (self.language, found.plural) {
                    (MessageLanguage::Spanish, true) => {
                        format!(
                            "El verbo «haber» no lleva plural cuando significa ‘existir’: «{fixed}»."
                        )
                    }
                    (MessageLanguage::English, true) => {
                        format!("“Haber” has no plural when it means “there is”: “{fixed}”.")
                    }
                    (MessageLanguage::Spanish, false) => format!("Aquí se escribe «{fixed}»."),
                    (MessageLanguage::English, false) => format!("Write “{fixed}” here."),
                };
                lints.push(lint(
                    Span::new(
                        sentence[at].span.start,
                        sentence[places[found.words - 1]].span.end,
                    ),
                    if found.plural {
                        LintKind::Agreement
                    } else {
                        LintKind::WordChoice
                    },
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
            "Busca errores con «haber»: «hubieron muchos», «haber si», «ha echo», «a sido», «ahí que ir».",
            "Finds mistakes with “haber”: “hubieron muchos”, “haber si”, “ha echo”, “a sido”, “ahí que ir”.",
        )
    }
}

#[cfg(test)]
mod tests {
    use super::SpanishHaber;
    use crate::linting::testing::{assert_clean, assert_fix};
    use crate::messages::MessageLanguage;
    use crate::spell::spanish_dictionary;

    #[test]
    fn haber() {
        let rule = || SpanishHaber::new(spanish_dictionary(), MessageLanguage::Spanish);
        for (wrong, right) in [
            ("Hubieron muchos problemas.", "Hubo muchos problemas."),
            ("Habían tres coches.", "Había tres coches."),
            ("Van a haber varios cambios.", "Va a haber varios cambios."),
            ("Pueden haber algunas dudas.", "Puede haber algunas dudas."),
            ("Han habido quejas.", "Ha habido quejas."),
            ("Haber si vienes.", "A ver si vienes."),
            ("Ya lo ha echo.", "Ya lo ha hecho."),
            ("De echo, no vino.", "De hecho, no vino."),
            ("A sido un error.", "Ha sido un error."),
            ("Ahí que trabajar más.", "Hay que trabajar más."),
            ("Vive por hay.", "Vive por ahí."),
        ] {
            assert_fix(rule(), wrong, right);
        }
        for text in [
            "Hubo muchos problemas cuando hubieron llegado.",
            "Lo habían dicho muchas personas.",
            "Se habían varias veces quejado.",
            "Tiene que haber si acaso uno.",
            "Te echo de menos. Lo he hecho.",
            "De ahí que comer sea caro.",
            "Hay que trabajar. Ahí está.",
            "Se debe a su sentido común.",
            "Las causas por las que hay guerra.",
        ] {
            assert_clean(rule(), text);
        }
    }
}
