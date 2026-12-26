#!/usr/bin/env python3
# SPDX-License-Identifier: Apache-2.0
"""Tests of the translation from the RLA-ES dictionaries, on dictionaries of a few words."""
import os
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import hunspell_es  # noqa: E402
from expand import expand_word, load_affixes, parse_word_list  # noqa: E402

UPSTREAM = os.path.join(HERE, "..", "upstream", "dictionaries", "es")

AFF = """\
SET UTF-8
FLAG UTF-8
TRY aeo
REP 1
REP v b
SFX S Y 2
SFX S 0 s [aeo]
SFX S ón ones ón
SFX A Y 1
SFX A r ción/S ar
SFX R Y 1
SFX R r mos ar
PFX d N 1
PFX d 0 des .
PFX ☎️ Y 1
PFX ☎️ 0 tele .
"""
VOSEO = AFF.replace("SFX R Y 1", "SFX R Y 2") + "SFX R ar ás ar\n"


def build(source, out):
    subprocess.run([sys.executable, os.path.join(HERE, "build_data.py"), source, "-o", out],
                   check=True, capture_output=True)


def expanded(folder):
    affixes, _ = load_affixes(os.path.join(folder, "annotations.json"))
    return {form for word, flags in parse_word_list(os.path.join(folder, "dictionary.dict"))
            for form in expand_word(word, flags, affixes)}


class SmallDictionaries(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.dir = folder.name

    def write(self, name, text):
        path = os.path.join(self.dir, name)
        with open(path, "w", encoding="utf-8") as f:
            f.write(text)
        return path

    def forms(self, dic):
        affixes, _ = hunspell_es.read_aff(self.write("es_ES.aff", AFF))
        return [hunspell_es.forms(e, affixes)
                for e in hunspell_es.read_dic(self.write("es_ES.dic", dic))]

    def test_conditions(self):
        self.assertEqual(self.forms("2\ncasa/S\nbalón/S\n"),
                         [{"casa", "casas"}, {"balón", "balones"}])

    def test_a_suffix_on_a_suffix(self):
        self.assertEqual(self.forms("1\nnatar/A\n"), [{"natar", "natación", "nataciones"}])

    def test_prefix_and_suffix_cross_only_when_both_allow_it(self):
        self.assertEqual(self.forms("1\ncosa/Sd\n"), [{"cosa", "cosas", "descosa"}])
        self.assertEqual(self.forms("1\nvisión/S☎️\n"),
                         [{"visión", "televisión", "visiones", "televisiones"}])

    def test_the_union_of_the_countries(self):
        self.write("es_ES.aff", AFF)
        self.write("es_ES.dic", "2\nhablar/AR\ncasa/S\n")
        self.write("es_AR.aff", VOSEO)
        self.write("es_AR.dic", "2\nhablar/R\nche\n")
        self.write("supplement.tsv", "# comment\npyme\tcommon word\n")
        build(self.dir, self.dir)
        self.assertEqual(expanded(self.dir), {
            "hablar", "hablamos", "hablás", "hablación", "hablaciones", "casa", "casas", "che",
            "pyme"})


class CommittedData(unittest.TestCase):
    """The data in the repository hold what the plugin relies on."""

    @classmethod
    def setUpClass(cls):
        cls.forms = expanded(os.path.join(HERE, "..", "data"))

    def test_words(self):
        for word in ("casa", "canciones", "cantáramos", "tenés", "vosotros", "dímelo", "sólo",
                     "Madrid", "señor", "guion"):
            self.assertIn(word, self.forms)

    def test_mistakes_are_not_words(self):
        for word in ("fué", "tí", "haiga", "cancion", "guión"):
            self.assertNotIn(word, self.forms)

    def test_few_enough_to_hold_in_memory(self):
        self.assertLess(len(self.forms), 900_000)


@unittest.skipUnless(os.path.exists(UPSTREAM), "run `make fetch` first")
class Rebuild(unittest.TestCase):
    def test_two_builds_are_the_same(self):
        with tempfile.TemporaryDirectory() as one, tempfile.TemporaryDirectory() as two:
            build(UPSTREAM, one)
            build(UPSTREAM, two)
            for name in ("annotations.json", "dictionary.dict"):
                with open(os.path.join(one, name), "rb") as a, \
                        open(os.path.join(two, name), "rb") as b:
                    self.assertEqual(a.read(), b.read(), name)


if __name__ == "__main__":
    unittest.main()
