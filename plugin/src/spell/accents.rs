//! Which syllable of a Spanish word is stressed, and whether that takes a written accent.
//!
//! Only what joining pronouns to verbs needs ([`super::derived`]): *permita* + *me* moves the
//! stress to the third syllable from the end, so it is written *permítame*.

const ACUTE: [(char, char); 5] = [('á', 'a'), ('é', 'e'), ('í', 'i'), ('ó', 'o'), ('ú', 'u')];

/// `word` without acute accents. The diaeresis and the tilde stay: they are part of the letter.
pub fn plain(word: &[char]) -> Vec<char> {
    word.iter()
        .map(|c| ACUTE.iter().find(|(a, _)| a == c).map_or(*c, |(_, p)| *p))
        .collect()
}

/// `word`, which has no accent, with one on the vowel at `at`.
pub fn with_accent(word: &[char], at: usize) -> Vec<char> {
    let mut out = word.to_vec();
    if let Some((accented, _)) = ACUTE.iter().find(|(_, p)| *p == word[at]) {
        out[at] = *accented;
    }
    out
}

fn is_weak(c: char) -> bool {
    matches!(c, 'i' | 'u' | 'ü')
}

/// Is the letter at `i` a vowel that is heard? The *u* of *que* and *guerra* is not.
pub fn is_vowel(word: &[char], i: usize) -> bool {
    match word[i] {
        'a' | 'e' | 'i' | 'o' | 'ü' => true,
        'u' => {
            let before = i.checked_sub(1).map(|p| word[p]);
            let light = matches!(word.get(i + 1), Some('e' | 'i'));
            !(before == Some('q') || (before == Some('g') && light))
        }
        _ => false,
    }
}

/// The syllables of `word`, which has no accents, as the vowels they are built around.
/// `stressed` is a vowel known to carry the stress, which separates *í-a* from *ia*.
fn syllables(word: &[char], stressed: Option<usize>) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = Vec::new();
    let breaks_off = |i: usize| is_weak(word[i]) && stressed == Some(i);
    for i in (0..word.len()).filter(|&i| is_vowel(word, i)) {
        // The silent *u* never stands between two heard vowels, so neighbours are adjacent.
        if let Some(last) = out.last_mut().filter(|l| l[l.len() - 1] + 1 == i) {
            let previous = last[last.len() - 1];
            let has_strong = last.iter().any(|&v| !is_weak(word[v]));
            let joins = if is_weak(word[i]) {
                word[previous] != word[i] && !(breaks_off(i) && has_strong)
            } else {
                !has_strong && !last.iter().any(|&v| breaks_off(v))
            };
            if joins {
                last.push(i);
                continue;
            }
        }
        out.push(vec![i]);
    }
    out
}

/// Does `word` end in a vowel, *n* or *s*?
fn ends_softly(word: &[char]) -> bool {
    word.last()
        .is_some_and(|c| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'n' | 's'))
}

/// The vowel of `word` that carries the stress.
pub fn stressed_vowel(word: &[char]) -> Option<usize> {
    let bare = plain(word);
    if let Some(at) = (0..word.len()).find(|&i| word[i] != bare[i]) {
        return Some(at);
    }
    let syllables = syllables(&bare, None);
    let back = if ends_softly(&bare) && syllables.len() > 1 {
        2
    } else {
        1
    };
    let syllable = syllables.get(syllables.len().checked_sub(back)?)?;
    let strong = syllable.iter().find(|&&v| !is_weak(bare[v]));
    strong.or(syllable.last()).copied()
}

/// `word`, which has no accent, as it is written when the vowel at `at` is stressed.
pub fn write_with_stress(word: &[char], at: usize) -> Vec<char> {
    let syllables = syllables(word, Some(at));
    let own = syllables
        .iter()
        .position(|s| s.contains(&at))
        .expect("the stressed letter is a vowel");
    let is_strong_neighbour = |i: Option<usize>| {
        i.is_some_and(|i| i < word.len() && is_vowel(word, i) && !is_weak(word[i]))
    };
    let hiatus = is_weak(word[at])
        && (is_strong_neighbour(at.checked_sub(1)) || is_strong_neighbour(Some(at + 1)));
    let accented = match syllables.len() - 1 - own {
        _ if hiatus => true,
        0 => syllables.len() > 1 && ends_softly(word),
        1 => !ends_softly(word),
        _ => true,
    };
    if accented {
        with_accent(word, at)
    } else {
        word.to_vec()
    }
}

#[cfg(test)]
mod tests {
    use super::{plain, stressed_vowel, write_with_stress};

    /// Taking the accent off and putting it back by the rules gives the same word.
    #[test]
    fn the_rules_give_back_the_accents() {
        for word in [
            "casa",
            "canción",
            "canciones",
            "árbol",
            "césped",
            "médico",
            "reloj",
            "fue",
            "vio",
            "día",
            "envía",
            "río",
            "aéreo",
            "caos",
            "héroe",
            "continuo",
            "continúo",
            "construir",
            "construí",
            "distribuido",
            "guerra",
            "pingüino",
            "quise",
            "también",
            "permítame",
            "dámelo",
            "sentaos",
            "rendíos",
            "caja",
            "oír",
            "país",
            "aire",
            "huésped",
        ] {
            let chars: Vec<char> = word.chars().collect();
            let at = stressed_vowel(&chars).unwrap();
            let written: String = write_with_stress(&plain(&chars), at).iter().collect();
            assert_eq!(written, word);
        }
    }
}
