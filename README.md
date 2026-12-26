# harper-es

Spanish for [Harper](https://github.com/Automattic/harper), the offline grammar and spell
checker: a language plugin, `harper-es.wasm`, and the data it is built from.

**The dictionary is the work of [RLA-ES](https://github.com/sbosio/rla-es)**, begun and
coordinated by Santiago Bosio. This repository translates its dictionaries, as
[LibreOffice](https://github.com/LibreOffice/dictionaries) publishes them, into files the plugin
can read, and keeps that translation re-runnable. It follows
[sk-spell/harper-sk](https://github.com/sk-spell/harper-sk), which does this for Slovak, and
uses code of [harper-german](https://github.com/Dronakurl/harper-german). It is unofficial, and
neither RLA-ES nor Harper has reviewed it.

Guía en español: [docs/guia.es.md](docs/guia.es.md).

## Using it

The module needs a Harper with the language plugin host, which official Harper does not have
yet. `harper-ls` and `harper-cli` with the host come without a language, so the builds in the
`tools-v…` [releases of harper-sk](https://github.com/sk-spell/harper-sk/releases) (Linux and
Windows) work for Spanish as well. Or build them from the
[`feature/language-plugins`](https://github.com/Dronakurl/harper/tree/feature/language-plugins)
branch.

```sh
harper-cli plugin install harper-es.wasm
harper-cli lint --language es texto.txt
```

`harper-ls` recognises Spanish documents of ten words or more; set `fallbackLanguage` to `"es"`
for shorter ones.

Unlike harper-sk, this repository does not build browser and Thunderbird add-ons or the tools
themselves.

## What is in here

| Path | What it is |
|---|---|
| `data/dictionary.dict` | word list: 79,176 entries, expanding to 719,000 word forms |
| `data/annotations.json` | affix classes and suggestion hints (REP, MAP, TRY) |
| `data/supplement.tsv` | words RLA-ES lacks, added by hand (`word<TAB>why`) |
| `data/frequency/classes.tsv` | how common a word is, to order suggestions ([more](data/frequency/README.md)) |
| `plugin/` | the plugin: spell check, grammar rules, language detection ([more](plugin/README.md)) |
| `scripts/build_data.py`, `hunspell_es.py` | `es_*.aff` + `es_*.dic` → `data/` |
| `scripts/check_data.py`, `expand.py` | the checks against hunspell |

Everything in `data/` but `supplement.tsv` is generated. Do not edit it by hand: fix the
generator, or report the word to [RLA-ES](https://github.com/sbosio/rla-es/issues). Words RLA-ES
lacks and the plugin needs go in `data/supplement.tsv`.

## Rebuilding

```sh
make                 # clone or update the dictionaries, then regenerate data/
make build UPSTREAM=../dictionaries
make check           # unit tests and the checks against hunspell (needs hunspell and Rust)
```

The scripts need Python 3 and git, no packages. The files name the revision they came from. A
workflow rebuilds them every Monday and opens a pull request if they changed.

## How Spanish differs from Slovak here

**One list for all countries.** RLA-ES has a dictionary for each of 23 countries, which differ
mostly in the forms of *vos* and *vosotros*. The data are their union: a word right in one
country is right here. So *tenés* and *tenéis* are both accepted. The price is that some missing
accents pass unnoticed, because *quitame* is what someone who says *vos* writes for *quítame*.

**No trim.** Slovak expands to 2.9 million forms and has to be cut down to fit in memory. The
union has 719,000, so the plugin holds the whole list, and there are no trim scripts.

**Words the plugin builds.** Spanish joins pronouns to verbs and moves the accent along
(*permita* + *me* = *permítame*). RLA-ES lists the common ones and hunspell rejects the rest,
*vámonos* and *permítame* among them. The plugin recognises these, and superlatives in *-ísimo*,
adverbs in *-mente* and words with a prefix such as *anti-*
(`plugin/src/spell/derived.rs`).

## How faithful is it

hunspell with the dictionaries of RLA-ES is the judge: a word is right if it accepts it with at
least one of them. Both checks run in CI.

| Check | Question | Current |
|---|---|---|
| precision | is every form we generate a word hunspell accepts? | 196 are not, 0.027 % |
| coverage | of the 200,000 most common words in subtitles, which do we judge differently? | hunspell accepts, we reject: 21, 0.000 % of the text |
| | | hunspell rejects, we accept: 80 words, 0.004 % of the text |
| | | hunspell rejects, we build: 5,300 words, 0.118 % of the text |

Of the 196, all but 15 are the words of the supplement. The words we reject are garbled
characters in the subtitles, not words. Those we accept are the supplement and a few forms such as
*deshizo*. The words the plugin builds have a line and a limit of their own (0.5 %, against 0.1 %
and 0.2 % for the others), because accepting them is a choice and not a mistake in the
translation.

## Licensing

Mixed, file by file. [`NOTICE`](NOTICE) has the full statement.

- **`data/`**: MPL 1.1, from RLA-ES, which offers GPL 3+, LGPL 3+ or MPL 1.1+
  ([text](LICENSE-MPL-1.1)). `data/supplement.tsv` is Apache-2.0.
- **`data/frequency/classes.tsv`**: CC BY-SA 4.0, from the OpenSubtitles frequency list of
  [hermitdave/FrequencyWords](https://github.com/hermitdave/FrequencyWords)
  ([text](LICENSE-CC-BY-SA-4.0)).
- **Everything else**: Apache-2.0, like Harper ([text](LICENSE-APACHE-2.0)).

`harper-es.wasm` contains all three.
