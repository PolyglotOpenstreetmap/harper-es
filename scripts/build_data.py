#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
#
# The generated data are derived from the RLA-ES dictionaries and stay under their licence,
# see NOTICE.
"""build_data.py — translate the hunspell dictionaries of RLA-ES into Harper's format.

    dictionary.dict     the word list, one entry per line with its affix flags
    annotations.json    the affix classes, word metadata and suggestion hints

RLA-ES has a dictionary per country. The plugin accepts what is right in any of them, so the
result is their union: all of es_ES, then from every other country the entries that add forms.

Usage: build_data.py upstream/dictionaries/es -o data [--source-rev REV]
"""
import argparse
import glob
import json
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import hunspell_es as hunspell  # noqa: E402

FIRST_COUNTRY = "es_ES"

# The classes that conjugate a verb: person endings (R), stem changes (E, I) and irregular
# verbs (X). The plugin joins pronouns to verbs only (plugin/src/spell/derived.rs).
VERB_FLAGS = frozenset("REIX")
VERB = {"verb": {}}

# Harper's flags are single characters. They are handed out from the Private Use Area, so they
# are never a letter, `/` or `#`.
FIRST_FLAG = 0xE000

LICENCE = [
    "Spanish dictionary data for Harper.",
    "Derived from the dictionaries of RLA-ES <https://github.com/sbosio/rla-es>, as published in",
    "LibreOffice/dictionaries <https://github.com/LibreOffice/dictionaries>.",
    "Copyright (c) Santiago Bosio and the RLA-ES contributors.",
    "SPDX-License-Identifier: MPL-1.1 (full text: LICENSE-MPL-1.1)",
    "GENERATED FILE, do not edit by hand. Rebuild with scripts/build_data.py.",
]


def countries(folder):
    """The countries, Spain first."""
    names = sorted(os.path.basename(p)[:-len(".aff")]
                   for p in glob.glob(os.path.join(folder, "es_*.aff")))
    return sorted(names, key=lambda name: name != FIRST_COUNTRY)


def read_supplement(path):
    """Words RLA-ES lacks, kept by hand: `word<TAB>why`."""
    if not os.path.exists(path):
        return []
    with open(path, encoding="utf-8") as f:
        return [line.split("\t")[0] for line in f.read().splitlines()
                if line and not line.startswith("#")]


class Classes:
    """Hands out one flag per distinct affix class. Most are the same in every country."""

    def __init__(self):
        self.flags, self.annotations = {}, {}

    def flag(self, name, affix):
        is_verb = name in VERB_FLAGS
        rules = tuple(rule[:3] for rule in affix.rules)
        key = (affix.kind, affix.cross, is_verb, rules)
        if key not in self.flags:
            new = self.flags[key] = chr(FIRST_FLAG + len(self.flags))
            self.annotations[new] = {
                "#": f"RLA-ES {affix.kind} class {name}",
                "kind": affix.kind,
                "cross_product": affix.cross,
                "replacements": [{"remove": r, "add": a, "condition": c} for r, a, c in rules],
                "target": [{"metadata": VERB}] if is_verb else [],
                "base_metadata": VERB if is_verb else {},
            }
        return self.flags[key]

    def line(self, word, flags, affixes):
        new = "".join(self.flag(f, affixes[f]) for f in sorted(flags & affixes.keys()))
        return f"{word}/{new}" if new else word


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("source", help="folder with es_XX.aff and es_XX.dic")
    ap.add_argument("-o", "--out", default="data")
    ap.add_argument("--source-rev", default="unknown")
    a = ap.parse_args()

    classes, lines, known, seen, hints = Classes(), {}, set(), {}, None
    for country in countries(a.source):
        affixes, country_hints = hunspell.read_aff(os.path.join(a.source, country + ".aff"))
        hints = hints or country_hints
        # Several countries share one .aff, and most entries are in all of them.
        done = seen.setdefault(tuple(sorted(affixes.items())), set())
        before = len(known)
        for entry in hunspell.read_dic(os.path.join(a.source, country + ".dic")):
            if entry in done:
                continue
            done.add(entry)
            forms = hunspell.forms(entry, affixes)
            if forms <= known:
                continue
            known |= forms
            lines[classes.line(entry.word, entry.flags, affixes)] = None
            # Harper's format has no suffix on a suffix (canción → canciones), so the first
            # result becomes an entry with the second suffix.
            for form, cont, _ in hunspell.suffixed(entry.word, entry.flags, affixes):
                if cont & affixes.keys():
                    lines[classes.line(form, cont, affixes)] = None
        print(f"{country}: +{len(known) - before:,} forms", file=sys.stderr)

    for word in read_supplement(os.path.join(a.out, "supplement.tsv")):
        if word in known:
            print(f"note: RLA-ES has '{word}' now, its line in supplement.tsv can go",
                  file=sys.stderr)
        else:
            lines[word] = None

    header = LICENCE + [f"Source revision: {a.source_rev}"]
    with open(os.path.join(a.out, "dictionary.dict"), "w", encoding="utf-8") as f:
        f.write(f"{len(lines)}\n" + "".join(f"# {line}\n" for line in header))
        f.write("\n".join(lines) + "\n")
    with open(os.path.join(a.out, "annotations.json"), "w", encoding="utf-8") as f:
        json.dump({"#": header, "affixes": classes.annotations, "properties": {},
                   "suggestions": hints}, f, ensure_ascii=False, indent=1)
        f.write("\n")
    print(f"entries: {len(lines):,} · affix classes: {len(classes.flags)} · "
          f"forms: {len(known):,}", file=sys.stderr)


if __name__ == "__main__":
    main()
