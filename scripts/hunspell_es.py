# SPDX-License-Identifier: Apache-2.0
"""hunspell_es.py — read the es_XX.aff and es_XX.dic files of RLA-ES.

Only what the Spanish dictionaries use is understood: one-character flags (`FLAG UTF-8`) and
affix rules, whose results may carry flags of their own (`ción/S`).

A flag may be followed by U+FE0F, which only makes it an emoji (`☎️`). It is not part of the flag.
"""
import re
from collections import namedtuple

Rule = namedtuple("Rule", "remove add condition cont")
Affix = namedtuple("Affix", "kind cross rules")
Entry = namedtuple("Entry", "word flags")


def split_flags(text):
    return frozenset(text.replace("\ufe0f", ""))


def read_aff(path):
    """(affix classes by flag, suggestion hints)."""
    rules, kinds = {}, {}
    hints = {"rep": [], "map": [], "key": [], "try": ""}
    with open(path, encoding="utf-8") as f:
        for raw in f:
            parts = raw.split("#", 1)[0].split()
            if not parts:
                continue
            key = parts[0]
            if key in ("SFX", "PFX"):
                (flag,) = split_flags(parts[1])
                if flag not in kinds:
                    kinds[flag] = ("suffix" if key == "SFX" else "prefix", parts[2] == "Y")
                    rules[flag] = []
                    continue
                add, _, cont = parts[3].partition("/")
                rules[flag].append(Rule(
                    "" if parts[2] == "0" else parts[2],
                    "" if add == "0" else add,
                    parts[4] if len(parts) > 4 else ".",
                    split_flags(cont)))
            elif key == "REP" and len(parts) >= 3:
                hints["rep"].append(parts[1:3])
            elif key == "MAP" and not parts[1].isdigit():
                hints["map"].append(list(parts[1]))
            elif key == "KEY":
                hints["key"] = [row for row in parts[1].split("|") if row]
            elif key == "TRY":
                hints["try"] = parts[1]
    return {flag: Affix(*kinds[flag], tuple(rules[flag])) for flag in kinds}, hints


def read_dic(path):
    with open(path, encoding="utf-8") as f:
        lines = f.read().splitlines()
    for line in lines[1:]:                    # the first line is the entry count
        word, _, flags = line.split("\t")[0].strip().partition("/")
        if word:
            yield Entry(word, split_flags(flags))


_compiled = {}


def matches(rule, kind, word):
    pattern = _compiled.get((kind, rule.condition))
    if pattern is None:
        source = f"(?:{rule.condition})$" if kind == "suffix" else rule.condition
        pattern = _compiled[kind, rule.condition] = re.compile(source)
    if kind == "suffix":
        return word.endswith(rule.remove) and pattern.search(word) is not None
    return word.startswith(rule.remove) and pattern.match(word) is not None


def suffixed(word, flags, affixes):
    """(form, continuation flags, may take a prefix) for every suffix of `flags`."""
    for flag in sorted(flags & affixes.keys()):
        affix = affixes[flag]
        if affix.kind == "suffix":
            for rule in affix.rules:
                if matches(rule, "suffix", word):
                    yield word[:len(word) - len(rule.remove)] + rule.add, rule.cont, affix.cross


def forms(entry, affixes):
    """Every form of `entry`: the word, one or two suffixes, and prefixes before those."""
    bases = [(entry.word, True)]
    for form, cont, cross in suffixed(entry.word, entry.flags, affixes):
        bases.append((form, cross))
        bases.extend((again, cross and more)
                     for again, _, more in suffixed(form, cont, affixes))
    out = {form for form, _ in bases}
    for flag in entry.flags & affixes.keys():
        affix = affixes[flag]
        if affix.kind == "prefix":
            for rule in affix.rules:
                out.update(rule.add + base[len(rule.remove):] for base, cross in bases
                           if (cross and affix.cross or base == entry.word)
                           and matches(rule, "prefix", base))
    return out
