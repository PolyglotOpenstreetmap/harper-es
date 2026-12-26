//! Is a text Spanish?
//!
//! Counts common words. Portuguese, Galician, Catalan, Italian and French share many of them
//! (*de*, *a*, *que*, *la*), so only words Spanish has to itself count in full, and words of
//! the neighbours count against. The letters say more than the words where they occur: *¿*, *¡*
//! and *ñ* against *ç*, *ã* and *è*. No dictionary is needed: a host can ask before the plugin
//! loads.

use harper_core::parsers::Parser;

use crate::parsers::PlainSpanish;

/// Common Spanish words that are not common words of a neighbour.
const SPANISH: &[&str] = &[
    "ahora",
    "algo",
    "algún",
    "alguna",
    "algunos",
    "allí",
    "aquí",
    "así",
    "aunque",
    "ayer",
    "bien",
    "bueno",
    "cada",
    "cómo",
    "con",
    "cuál",
    "cualquier",
    "cuando",
    "cuándo",
    "del",
    "desde",
    "después",
    "dijo",
    "donde",
    "dónde",
    "el",
    "él",
    "ella",
    "ellas",
    "ellos",
    "en",
    "entonces",
    "eres",
    "es",
    "ese",
    "eso",
    "está",
    "están",
    "este",
    "esto",
    "estoy",
    "fue",
    "fueron",
    "gracias",
    "ha",
    "hace",
    "hacer",
    "han",
    "hasta",
    "hay",
    "hemos",
    "hombre",
    "hoy",
    "la",
    "las",
    "le",
    "les",
    "lo",
    "los",
    "luego",
    "mañana",
    "más",
    "mi",
    "mis",
    "mucho",
    "muchos",
    "muy",
    "nada",
    "ni",
    "niño",
    "nos",
    "nosotros",
    "nuestro",
    "nuestra",
    "nunca",
    "otra",
    "otro",
    "para",
    "pero",
    "poco",
    "por",
    "porque",
    "puede",
    "pueden",
    "qué",
    "quien",
    "quién",
    "quiero",
    "se",
    "según",
    "ser",
    "si",
    "sí",
    "siempre",
    "sin",
    "sobre",
    "solo",
    "son",
    "soy",
    "su",
    "sus",
    "también",
    "tenemos",
    "tengo",
    "tiene",
    "tienen",
    "todo",
    "todos",
    "un",
    "una",
    "uno",
    "unos",
    "usted",
    "vamos",
    "vez",
    "y",
    "ya",
    "yo",
];

/// Those of [`SPANISH`] that a neighbour has as well: weak evidence.
const SHARED: &[&str] = &[
    "algo", "bien", "cada", "con", "del", "el", "ella", "en", "es", "este", "ha", "hace", "la",
    "las", "le", "les", "lo", "los", "mi", "nada", "ni", "nos", "para", "por", "se", "ser", "si",
    "sin", "sobre", "solo", "son", "su", "todo", "todos", "un", "una", "uno", "vamos", "vez",
];

/// Words of Portuguese, Galician, Catalan, Italian, French and English that Spanish lacks.
const FOREIGN: &[&str] = &[
    // Portuguese and Galician
    "ao", "aos", "as", "às", "com", "da", "das", "dela", "dele", "do", "dos", "e", "é", "ela",
    "ele", "eles", "em", "eu", "foi", "isso", "isto", "já", "mais", "mas", "me", "meu", "minha",
    "muito", "na", "não", "nas", "num", "numa", "os", "ou", "pela", "pelo", "quando", "são", "sem",
    "seu", "sua", "tem", "também", "um", "uma", "você", "á", "ás", "co", "coa", "polo", "pola",
    "unha", "non", "máis", "moi", "nunha", "nun", "ten", "tamén", "xa", "ó", "cando", "súa",
    // Catalan
    "amb", "als", "això", "aquest", "aquesta", "dels", "els", "és", "i", "més", "molt", "però",
    "per", "què", "són", "seva", "també", "hi", "ho", "ens", "tot", // Italian
    "alla", "che", "ci", "come", "della", "delle", "di", "è", "gli", "il", "io", "ma", "nel",
    "più", "questo", "sono", "anche", "perché", "dei", // French
    "au", "aux", "avec", "ce", "cette", "dans", "des", "du", "elle", "est", "et", "ils", "je",
    "ne", "nous", "où", "pas", "plus", "pour", "qui", "sur", "une", "vous", // English
    "the", "and", "of", "to", "is", "in", "that", "for", "with", "are", "this", "have", "not",
];

/// How sure we are that `text` is Spanish, from 0 to 1, or `None` if it does not look Spanish or
/// is too short to say. `english_ratio` is the share of its words in Harper's English
/// dictionary, if the host knows it.
pub fn spanish_confidence(text: &str, english_ratio: Option<f32>) -> Option<f32> {
    let chars: Vec<char> = text.chars().collect();
    let words: Vec<String> = PlainSpanish
        .parse(&chars)
        .iter()
        .filter(|t| t.kind.is_word())
        .map(|t| t.get_ch(&chars).iter().collect::<String>().to_lowercase())
        .collect();
    if words.len() < 4 || english_ratio.is_some_and(|r| r > 0.85) {
        return None;
    }
    let share = |test: &dyn Fn(&str) -> bool| {
        words.iter().filter(|w| test(w)).count() as f32 / words.len() as f32
    };
    let has = |letters: &[char]| chars.iter().any(|c| letters.contains(c));

    let spanish = share(&|w| SPANISH.contains(&w));
    let own = share(&|w| SPANISH.contains(&w) && !SHARED.contains(&w));
    let foreign = share(&|w| FOREIGN.contains(&w) && !SPANISH.contains(&w));
    let marks = has(&['¿', '¡', 'ñ', 'Ñ']);
    // None of these stands in a Spanish word.
    let foreign_letters = chars
        .iter()
        .filter(|c| "çÇãõâêôàèìòùœßäö".contains(**c))
        .count() as f32
        / words.len() as f32;

    // Beyond a stray name or quotation, the text is a neighbour's.
    if foreign_letters > 0.04 || foreign * 2.0 > spanish || (own == 0.0 && !marks) {
        return None;
    }
    match spanish {
        s if s >= 0.3 && own >= 0.08 => Some(0.93),
        s if s >= 0.2 && (own >= 0.04 || marks) => Some(0.85),
        s if s >= 0.12 && foreign < 0.03 => Some(0.6),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::spanish_confidence;

    fn confidence(text: &str) -> Option<f32> {
        spanish_confidence(text, None)
    }

    #[test]
    fn recognizes_spanish() {
        for text in [
            "Hoy hace buen tiempo y voy a la playa con mis amigos.",
            "El ayuntamiento ha decidido que el puente se cerrará el próximo año.",
            "¿Me puedes llamar mañana para hablar de la reunión?",
            "No tenemos ni idea de dónde está.",
            "Vos sabés que siempre te ayudo cuando puedo.",
        ] {
            assert!(confidence(text).is_some_and(|c| c >= 0.6), "{text}");
        }
    }

    #[test]
    fn leaves_the_neighbours_alone() {
        for text in [
            // Portuguese
            "O governo decidiu que a ponte será fechada no próximo ano para obras.",
            "Hoje está bom tempo e vou para a praia com os meus amigos.",
            "Ela disse que não sabe quando o irmão volta para casa.",
            // Galician
            "O concello decidiu que a ponte pechará o vindeiro ano para facer obras.",
            "Hoxe vai bo tempo e vou á praia cos meus amigos.",
            // Catalan
            "L'ajuntament ha decidit que el pont es tancarà l'any que ve per fer obres.",
            "Avui fa bon temps i vaig a la platja amb els meus amics.",
            "No tenim ni idea d'on és, però demà ho sabrem.",
            // Italian
            "Il comune ha deciso che il ponte sarà chiuso il prossimo anno per lavori.",
            "Oggi fa bel tempo e vado in spiaggia con i miei amici.",
            // French
            "La mairie a décidé que le pont sera fermé l'année prochaine pour des travaux.",
            "Il fait beau et je vais à la plage avec mes amis.",
            // English
            "The house is in the middle of our street and we have a garden.",
        ] {
            assert_eq!(confidence(text), None, "{text}");
        }
    }

    #[test]
    fn says_nothing_about_a_few_words() {
        assert_eq!(confidence("La casa"), None);
        assert_eq!(confidence(""), None);
    }
}
