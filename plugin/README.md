# harper-es.wasm: Spanish for Harper as a language plugin

One WebAssembly file that Harper's language plugin host loads (`harper-ls`, `harper-cli`). The
plugin system is Dronakurl's (Dronakurl/harper#14, branch `feature/language-plugins`); this crate
follows [harper-sk](https://github.com/sk-spell/harper-sk) and
[harper-german](https://github.com/Dronakurl/harper-german).

## What it does

- `SpanishSpellCheck` flags words that are neither in the dictionaries of RLA-ES nor built from
  their words (`src/spell/derived.rs`: *permítame*, *bellísimo*, *antirrobo*). It knows sentence
  capitals, Roman numerals and hyphen chains (*franco-alemán*). Suggestions put a missing or
  misplaced accent first, then letters that sound alike, and common words before rare ones.
- `SpanishDiacritic`: *tu eres*, *para mi*, *no se si*, *nada mas*, *esta haciendo*.
  `SpanishQuestionWord`: *¿Donde estás?*, *¿Porque lloras?*. Both *solo* and *sólo*, *este* and
  *éste* are accepted.
- `SpanishHaber`: *hubieron muchos*, *haber si*, *ha echo*, *a sido*, *ahí que ir*.
- `SpanishConjunction`: *padres y hijos*, *siete o ocho*. `SpanishContraction`: *a el*, *de el*.
  `SpanishStressedA`: *la agua*, *este área*. `SpanishDequeismo`: *pienso de que*.
- `SpanishOpeningMark`: a question or exclamation without *¿* or *¡*.
- `SpanishDateCapital`: *5 de Mayo de 2024*. `SpanishSpacing`, `SpanishNumberUnit`,
  `SpanishRepeatedWord`, `SpanishSentenceStart`.
- Fourteen Weir rules for fixed expressions, in `src/linting/weir_rules/`.
- Messages in Spanish and English (a Weir rule has `messageEs` next to `message`). They are Spanish
  until the host names another interface language.
- Language detection, which leaves Portuguese, Galician, Catalan, Italian, French and English alone.

A new rule goes in `src/linting/`, in `RULE_GROUPS` and in `RULE_LABELS`; a test fails if one is
missing.

## How careful the rules are

The rules were tried on the 14,287 sentences of the UD Spanish AnCora treebank (newspaper text,
not included here), and the false alarms seen there were fixed. The grammar and typography rules
still report 101 findings on it. Two are false alarms: a Catalan *Res?* and an owl's
*uh! uh!*. The rest are mistakes in the text, but 76 are missing *¿* and *¡*, most of
which the treebank lost where a dash stood before them. Other text will have false alarms this
one did not. Nor does it say how many mistakes the rules miss: they cover a few common ones, and
most rules never fired on this edited text, so only their own tests speak for them.

The spell check flags about 13,000 words there. hunspell rejects all of those too, except foreign
names with an apostrophe (*d'Ampezzo*), which it reads as two words. Nine in ten are capitalised,
mostly names; many of the rest are foreign or technical words.

## Building

```bash
just check         # formatting and clippy
just test          # native tests
just test-plugin   # bake the dictionary, build the module, load it through harper-plugin-host
just lint-text FILE
just release-files # dist/harper-es.wasm and its sha256
```

`just bake-pack` expands the word list into `pack/spanish.pack`, which is built into the module and
read in place. A pack is used only if it was baked from exactly these data and this code;
otherwise the dictionary is expanded at first use.

Measured on 26 December 2026 with `harper-plugin-host`: the module is 44.2 MB (19.5 MB
compressed). The first load compiles it in about 4 s; loading it from the cache after that takes
about 45 ms, the first check 40 ms and a short sentence after that less than 1 ms.

To release: set `version` in `Cargo.toml`, then push a tag `plugin-v` + that version or publish a
release with that tag on GitHub. The release workflow adds the files.

## Known differences from hunspell

- The words of `src/spell/derived.rs` and `data/supplement.tsv` are accepted.
- An imperative with a pronoun is accepted without its accent where *vos* would write it so
  (*quitame*).
- A chain joined by hyphens is accepted if its parts are right (*comic-cultura*).
