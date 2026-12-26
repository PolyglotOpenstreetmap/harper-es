#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
# After scripts/check_data.py of sk-spell/harper-sk, copyright 2026 Branislav Klocok.
"""check_data.py — hold the data and the plugin's judgement of words against hunspell itself.

hunspell with the dictionaries of RLA-ES is the judge. A word is right if it accepts it with at
least one country's dictionary, because the plugin accepts the words of every country.

  precision  every form the data expand to must be a word hunspell accepts
  coverage   the plugin must accept the words hunspell accepts in real text, and reject the
             ones it rejects. Words the plugin builds itself (permítame, bellísimo, antirrobo;
             plugin/src/spell/derived.rs) are not in the dictionaries, so they are counted apart.

    check_data.py precision --hunspell upstream/dictionaries/es
    check_data.py coverage  --hunspell upstream/dictionaries/es --words es_full.txt \\
                            --accepts plugin/target/release/examples/accepts

--words is a frequency list, `word count` per line. Exit code 1 when a limit is exceeded.
"""
import argparse
import os
import re
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from build_data import countries  # noqa: E402
from expand import expand_word, load_affixes, parse_word_list  # noqa: E402

WORD_RE = re.compile(r"^[^\W\d_]{2,}$")


def hunspell_rejects(words, folder):
    """The words no country's dictionary accepts."""
    left = sorted(words)
    for country in countries(folder):
        result = subprocess.run(
            ["hunspell", "-i", "UTF-8", "-d", os.path.join(folder, country), "-l"],
            input="\n".join(left), capture_output=True, text=True)
        if result.returncode != 0:
            sys.exit(f"hunspell failed: {result.stderr[:300]}")
        left = [word for word in result.stdout.split("\n") if word]
    return set(left)


def precision(a):
    affixes, _ = load_affixes(f"{a.data}/annotations.json")
    forms = {form for word, flags in parse_word_list(f"{a.data}/dictionary.dict")
             for form in expand_word(word, flags, affixes)}
    invented = sorted(forms & hunspell_rejects(forms, a.hunspell))
    share = len(invented) / len(forms)
    print(f"generated forms: {len(forms):,} · hunspell rejects {len(invented):,} ({share:.3%})")
    print("  " + ", ".join(invented[:20]))
    return share > a.max_invented


def coverage(a):
    rows = []
    with open(a.words, encoding="utf-8", errors="replace") as f:
        for line in f:
            word, _, count = line.rstrip().rpartition(" ")
            if WORD_RE.match(word):
                rows.append((word, int(count)))
            if len(rows) == a.top:
                break
    words = [w for w, _ in rows]
    with tempfile.NamedTemporaryFile("w", suffix=".txt", encoding="utf-8") as f:
        f.write("\n".join(words))
        f.flush()
        # `-word` is rejected, `+word` built by the plugin; the others are in the word list.
        judged = subprocess.run([a.accepts, f.name], capture_output=True, text=True,
                                check=True).stdout.split("\n")
    ours = {line[1:] for line in judged if line.startswith("-")}
    built = {line[1:] for line in judged if line.startswith("+")}
    theirs = hunspell_rejects(words, a.hunspell)
    total = sum(n for _, n in rows)
    failed = False
    for title, differing, limit in (
            ("hunspell accepts, we reject", ours - theirs, a.max_lost),
            ("hunspell rejects, we accept", theirs - ours - built, a.max_lax),
            ("hunspell rejects, we build", theirs & built, a.max_built)):
        found = [(w, n) for w, n in rows if w in differing]
        mass = sum(n for _, n in found) / total
        print(f"{title}: {len(found):,} of {len(rows):,} words, {mass:.3%} of the text "
              f"(limit {limit:.3%})")
        print("  " + ", ".join(w for w, _ in found[:40]))
        failed |= mass > limit
    return failed


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("check", choices=("precision", "coverage"))
    ap.add_argument("--data", default="data")
    ap.add_argument("--hunspell", required=True, help="folder with es_XX.aff and es_XX.dic")
    ap.add_argument("--words", help="frequency list")
    ap.add_argument("--accepts", help="the built `accepts` example of the plugin")
    ap.add_argument("--top", type=int, default=200_000)
    ap.add_argument("--max-invented", type=float, default=0.001)
    ap.add_argument("--max-lost", type=float, default=0.001)
    ap.add_argument("--max-lax", type=float, default=0.002)
    ap.add_argument("--max-built", type=float, default=0.005)
    a = ap.parse_args()
    failed = precision(a) if a.check == "precision" else coverage(a)
    print("FAIL" if failed else "OK")
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
