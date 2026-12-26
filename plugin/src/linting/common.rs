//! What the hand-written rules share.

use harper_core::linting::{Lint, LintKind, Suggestion};
use harper_core::{Document, Span, Token};

use crate::spell::words::{capitalize, lower as lowercase};

pub fn lint(span: Span<char>, kind: LintKind, message: String, fixes: Vec<Suggestion>) -> Lint {
    Lint {
        span,
        lint_kind: kind,
        message,
        suggestions: fixes,
        priority: 31,
    }
}

pub fn replace(text: &str) -> Suggestion {
    Suggestion::ReplaceWith(text.chars().collect())
}

/// The text of `token` in lowercase.
pub fn lower(document: &Document, token: &Token) -> String {
    lowercase(document.get_span_content(&token.span))
        .iter()
        .collect()
}

/// `text` with a capital initial if `original` has one.
pub fn like(original: &[char], text: &str) -> String {
    if original.first().is_some_and(|c| c.is_uppercase()) {
        capitalize(&text.chars().collect::<Vec<_>>())
            .iter()
            .collect()
    } else {
        text.to_owned()
    }
}

/// The word that follows `tokens[at]` with nothing but white space between them.
pub fn next_word(tokens: &[Token], at: usize) -> Option<usize> {
    let next = at + 1 + tokens[at + 1..].iter().position(|t| !t.kind.is_space())?;
    (next > at + 1 && tokens[next].kind.is_word()).then_some(next)
}

/// The word right before `tokens[at]`, likewise.
pub fn previous_word(tokens: &[Token], at: usize) -> Option<usize> {
    let previous = tokens[..at].iter().rposition(|t| !t.kind.is_space())?;
    (previous + 1 < at && tokens[previous].kind.is_word()).then_some(previous)
}

/// Up to `N` words from `tokens[at]` on with nothing but white space between them: their places
/// in `tokens`, and their text in lowercase, empty where there is no such word.
pub fn words_from<const N: usize>(
    document: &Document,
    tokens: &[Token],
    at: usize,
) -> ([usize; N], [String; N]) {
    let mut places = [at; N];
    let mut words = std::array::from_fn(|_| String::new());
    let mut place = tokens[at].kind.is_word().then_some(at);
    for i in 0..N {
        let Some(here) = place else { break };
        places[i] = here;
        words[i] = lower(document, &tokens[here]);
        place = next_word(tokens, here);
    }
    (places, words)
}

/// Does nothing more follow `tokens[at]` in its clause? A mark after a space opens something:
/// *que si «Todo» gusta*.
pub fn clause_ends(tokens: &[Token], at: usize) -> bool {
    tokens
        .get(at + 1)
        .is_none_or(|t| t.kind.is_punctuation() && !t.kind.is_hyphen())
}

/// Does `tokens[at]` begin its clause: nothing before it, or a mark?
pub fn clause_starts(tokens: &[Token], at: usize) -> bool {
    tokens[..at]
        .iter()
        .rfind(|t| !t.kind.is_space())
        .is_none_or(|t| !t.kind.is_word() && !t.kind.is_number() && !t.kind.is_hyphen())
}

/// Is `tokens[at]` written with a capital initial?
pub fn is_capitalized(document: &Document, token: &Token) -> bool {
    document
        .get_span_content(&token.span)
        .first()
        .is_some_and(|c| c.is_uppercase())
}
