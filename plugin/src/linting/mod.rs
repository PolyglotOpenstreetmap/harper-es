//! Spanish linters.

mod common;
pub mod conjunction;
pub mod contraction;
pub mod date_capital;
pub mod dequeismo;
pub mod diacritic;
pub mod haber;
pub mod opening_mark;
pub mod question_word;
pub mod repeated_word;
pub mod sentence_start;
pub mod spacing;
pub mod spell_check;
pub mod stressed_a;
pub mod weir_rules;

use std::sync::Arc;

use harper_core::linting::LintGroup;
use harper_core::spell::Dictionary;

use crate::messages::MessageLanguage;

/// Every Spanish linter, all enabled, checking words against `dictionary` and writing its
/// messages in `language`.
pub fn new_curated_spanish(
    dictionary: Arc<impl Dictionary + 'static>,
    language: MessageLanguage,
) -> LintGroup {
    let mut group = LintGroup::empty();
    group.merge_from(weir_rules::lint_group(language));
    group.add(
        "SpanishSpellCheck",
        spell_check::SpanishSpellCheck::new(dictionary.clone(), language),
    );
    group.add(
        "SpanishOpeningMark",
        opening_mark::SpanishOpeningMark::new(dictionary.clone(), language),
    );
    group.add(
        "SpanishDiacritic",
        diacritic::SpanishDiacritic::new(dictionary.clone(), language),
    );
    group.add(
        "SpanishHaber",
        haber::SpanishHaber::new(dictionary.clone(), language),
    );
    group.add(
        "SpanishSentenceStart",
        sentence_start::SpanishSentenceStart::new(dictionary.clone(), language),
    );
    group.add(
        "SpanishQuestionWord",
        question_word::SpanishQuestionWord::new(language),
    );
    group.add(
        "SpanishConjunction",
        conjunction::SpanishConjunction::new(language),
    );
    group.add(
        "SpanishContraction",
        contraction::SpanishContraction::new(language),
    );
    group.add(
        "SpanishStressedA",
        stressed_a::SpanishStressedA::new(language),
    );
    group.add(
        "SpanishDequeismo",
        dequeismo::SpanishDequeismo::new(language),
    );
    group.add(
        "SpanishDateCapital",
        date_capital::SpanishDateCapital::new(language),
    );
    group.add(
        "SpanishRepeatedWord",
        repeated_word::SpanishRepeatedWord::new(language),
    );
    group.add("SpanishSpacing", spacing::SpanishSpacing::new(language));
    group.add(
        "SpanishNumberUnit",
        spacing::SpanishNumberUnit::new(language),
    );
    group.set_all_rules_to(Some(true));
    group
}

/// The themes the rules are listed under in a host's settings: `(label, description, rules)`.
/// Spanish, because the host asks for them before it says which language its interface uses.
pub const RULE_GROUPS: &[(&str, &str, &[&str])] = &[
    (
        "Ortografía",
        "Palabras que no están en el diccionario y tildes que faltan.",
        &[
            "SpanishSpellCheck",
            "SpanishDiacritic",
            "SpanishQuestionWord",
        ],
    ),
    (
        "Gramática",
        "El verbo «haber», conjunciones, artículos y dequeísmo.",
        &[
            "SpanishHaber",
            "SpanishConjunction",
            "SpanishContraction",
            "SpanishStressedA",
            "SpanishDequeismo",
            "PrimerVez",
            "DetrasMio",
        ],
    ),
    (
        "Expresiones",
        "Expresiones que se confunden con frecuencia.",
        &[
            "ContraMas",
            "MasMejor",
            "APesarQue",
            "DarseCuentaQue",
            "HechoDeMenos",
            "GrossoModo",
            "MotuProprio",
            "BajoMiPuntoDeVista",
            "ElPorque",
            "OtraVes",
            "SobretodoPorque",
            "VaHaber",
        ],
    ),
    (
        "Signos, espacios y mayúsculas",
        "«¿» y «¡», espacios, palabras repetidas y mayúsculas.",
        &[
            "SpanishOpeningMark",
            "SpanishSpacing",
            "SpanishNumberUnit",
            "SpanishRepeatedWord",
            "SpanishSentenceStart",
            "SpanishDateCapital",
        ],
    ),
];

/// The names the rules are listed under in a host's settings, `(rule, label)`.
pub const RULE_LABELS: &[(&str, &str)] = &[
    ("SpanishSpellCheck", "Faltas de ortografía"),
    (
        "SpanishDiacritic",
        "Tilde en tú, mí, sí, sé, más, aún y está",
    ),
    ("SpanishQuestionWord", "Tilde en qué, cómo, dónde… tras «¿»"),
    ("SpanishHaber", "Haber, a ver, hecho y ahí"),
    ("SpanishConjunction", "«e» ante i, «u» ante o"),
    ("SpanishContraction", "Al y del"),
    ("SpanishStressedA", "El agua, esta agua"),
    ("SpanishDequeismo", "Dequeísmo"),
    ("SpanishOpeningMark", "Signos de apertura ¿ y ¡"),
    (
        "SpanishSpacing",
        "Espacios entre palabras y junto a los signos",
    ),
    ("SpanishNumberUnit", "Espacio entre número y unidad"),
    ("SpanishRepeatedWord", "Palabras repetidas"),
    ("SpanishSentenceStart", "Mayúscula al principio de la frase"),
    ("SpanishDateCapital", "Meses y días con minúscula"),
    ("PrimerVez", "La primera vez"),
    ("DetrasMio", "Detrás de mí"),
    ("ContraMas", "Cuanto más"),
    ("MasMejor", "Mejor, sin «más»"),
    ("APesarQue", "A pesar de que"),
    ("DarseCuentaQue", "Darse cuenta de que"),
    ("HechoDeMenos", "Echar de menos"),
    ("GrossoModo", "Grosso modo"),
    ("MotuProprio", "Motu proprio"),
    ("BajoMiPuntoDeVista", "Desde mi punto de vista"),
    ("ElPorque", "El porqué"),
    ("OtraVes", "Otra vez, tal vez"),
    ("SobretodoPorque", "Sobre todo"),
    ("VaHaber", "Va a haber"),
];

#[cfg(test)]
mod testing {
    use harper_core::Document;
    use harper_core::linting::{Lint, Linter};

    use crate::parsers::PlainSpanish;
    use crate::spell::spanish_dictionary;

    pub fn lints(mut rule: impl Linter, text: &str) -> (Document, Vec<Lint>) {
        let document = Document::new(text, &PlainSpanish, &*spanish_dictionary());
        let lints = rule.lint(&document);
        (document, lints)
    }

    /// Applying the first suggestion of every lint in `text` gives `expected`.
    #[track_caller]
    pub fn assert_fix(rule: impl Linter, text: &str, expected: &str) {
        let (_, mut lints) = lints(rule, text);
        assert!(!lints.is_empty(), "nothing found in: {text}");
        lints.sort_by_key(|l| std::cmp::Reverse(l.span.start));
        let mut fixed: Vec<char> = text.chars().collect();
        for lint in &lints {
            lint.suggestions[0].apply(lint.span, &mut fixed);
        }
        assert_eq!(fixed.iter().collect::<String>(), expected);
    }

    #[track_caller]
    pub fn assert_clean(rule: impl Linter, text: &str) {
        let messages: Vec<String> = lints(rule, text).1.into_iter().map(|l| l.message).collect();
        assert!(messages.is_empty(), "{text}: {messages:?}");
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::{RULE_GROUPS, RULE_LABELS, new_curated_spanish};
    use crate::messages::MessageLanguage;
    use crate::spell::spanish_dictionary;

    #[test]
    fn every_rule_has_one_group_one_label_and_a_description() {
        for language in [MessageLanguage::Spanish, MessageLanguage::English] {
            let group = new_curated_spanish(spanish_dictionary(), language);
            let rules: BTreeSet<&str> = group.iter_keys().collect();
            let grouped: Vec<&str> = RULE_GROUPS.iter().flat_map(|g| g.2).copied().collect();
            assert_eq!(grouped.len(), rules.len());
            assert_eq!(grouped.into_iter().collect::<BTreeSet<_>>(), rules);
            assert_eq!(RULE_LABELS.len(), rules.len());
            assert_eq!(
                RULE_LABELS.iter().map(|l| l.0).collect::<BTreeSet<_>>(),
                rules
            );
            assert!(group.all_descriptions().values().all(|d| !d.is_empty()));
        }
    }
}
