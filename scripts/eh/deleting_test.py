"""Run with PYTHONPATH=scripts python -m unittest eh.deleting_test."""

import unittest
from collections import defaultdict
from dataclasses import replace

import check_matches
import match_leaf
from eh.coff import parse
from eh.deleting import Deleting
from eh.owners import _scalar_default
from verify_eh import verified_parent
from verify_rtti import verify_all

SCALAR = "??_GCChatList@@UAEPAXI@Z"
WEAK = "??_ECChatList@@UAEPAXI@Z"
THUNK = "??_ECChatList@@W3AEPAXI@Z"


class DeletingTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rows = {
            va: row
            for va, row in check_matches.submissions().items()
            if row["symbol"].startswith(("??1CListBox@@", "??_GCListBox@@", "??_ECListBox@@"))
        }
        (cls.base,) = {row["source"] for row in cls.rows.values()}
        cls.owner = match_leaf.compile_unit(match_leaf.ROOT / cls.base)
        cls.derived = match_leaf.compile_unit(match_leaf.ROOT / "src/bulanci/CChatList.cpp")
        for row in cls.rows.values():
            verified_parent(cls.owner, row)

    def setUp(self):
        self.deleting = Deleting()
        self.defaults = defaultdict(set)
        self.refs = defaultdict(set)
        self.checked = {row["symbol"]: va for va, row in self.rows.items()}
        for row in self.rows.values():
            for name, va in row["bindings"].items():
                self.refs[name].add(va)
        for obj in (self.owner, self.derived):
            coff = parse(obj)
            self.deleting.collect(coff)
            for sym in coff.symbols.values():
                if sym.name.startswith("??_E"):
                    self.defaults[sym.name].add(_scalar_default(coff, sym))

    def resolve(self):
        return self.deleting.resolve(self.rows, self.checked, self.refs, self.defaults)

    def assert_rejected(self):
        scalar, adjusted = self.resolve()
        self.assertNotIn(WEAK, scalar)
        self.assertNotIn(THUNK, adjusted)

    def test_owner_and_adjustor(self):
        scalar, adjusted = self.resolve()
        self.assertEqual(scalar[WEAK], "??_GCListBox@@UAEPAXI@Z")
        self.assertEqual(adjusted[THUNK], "??_ECListBox@@W3AEPAXI@Z")
        self.assertNotIn(WEAK, self.checked)
        self.assertNotIn(THUNK, self.checked)

    def test_slot_comparisons_and_override(self):
        source = "src/bulanci/CChatList.cpp"
        objects = {self.base: self.owner, source: self.derived}
        rows = dict(self.rows)
        rows.update(
            {
                va: r
                for va, r in check_matches.submissions().items()
                if r["source"] == source and r["symbol"].startswith("?GetObjectClassTable@")
            }
        )
        scalar = "??_7CChatList@@6BCDSObject@@@"
        adjusted = "??_7CChatList@@6BIDSStreamable@@@"
        tables = verify_all(rows, objects)["tables"]
        self.assertEqual(tables[scalar]["slots"]["folded_slots"][4], "??_GCListBox@@UAEPAXI@Z")
        self.assertEqual(tables[adjusted]["slots"]["folded_slots"][12], "??_ECListBox@@W3AEPAXI@Z")
        override = {WEAK: self.checked["??_GCListBox@@UAEPAXI@Z"]}
        tables = verify_all(rows, objects, override)["tables"]
        self.assertNotIn(4, tables[scalar]["slots"]["folded_slots"])
        self.assertIn(THUNK, tables[adjusted]["slots"]["unknown"])

    def test_missing_destructor_dependency(self):
        del self.checked["??1CListBox@@UAE@XZ"]
        self.assert_rejected()

    def test_differing_owner_relocation(self):
        coff = parse(self.owner)
        (sym,) = [s for s in coff.find("??_GCListBox@@UAEPAXI@Z") if s.section]
        sec = coff.sections[sym.section]
        sec.relocations[0] = replace(sec.relocations[0], type=6)
        self.deleting.collect(coff)
        self.assert_rejected()

    def test_strong_override(self):
        self.defaults[WEAK].add(None)
        self.assert_rejected()

    def test_conflicting_reference(self):
        self.refs[WEAK].add(self.checked["??_GCListBox@@UAEPAXI@Z"] + 1)
        self.assert_rejected()

    def test_missing_owner(self):
        del self.checked["??_GCListBox@@UAEPAXI@Z"]
        self.assert_rejected()

    def test_differing_copy(self):
        coff = parse(self.derived)
        (sym,) = [s for s in coff.find(SCALAR) if s.section]
        sec = coff.sections[sym.section]
        sec.data = bytes([sec.data[0] ^ 1]) + sec.data[1:]
        self.deleting.collect(coff)
        self.assert_rejected()

    def test_thunk_relocation_changes(self):
        coff = parse(self.derived)
        sec = coff.sections[coff.symbol(THUNK).section]
        sec.relocations[0] = replace(sec.relocations[0], addend=1)
        self.deleting.collect(coff)
        scalar, adjusted = self.resolve()
        self.assertIn(WEAK, scalar)
        self.assertNotIn(THUNK, adjusted)


if __name__ == "__main__":
    unittest.main()
