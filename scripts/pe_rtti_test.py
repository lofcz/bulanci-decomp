"""Exercise RTTI linking on fresh VC8 objects and a small set of placements."""

import struct
import unittest
from unittest.mock import patch

import check_matches
from eh.coff import parse
from eh.funcinfo import PEReader
import match_leaf as leaf
import pe_rtti
import verify_rtti


class RttiLinkTest(unittest.TestCase):
    source = "src/bulanci/CDSException.cpp"

    @classmethod
    def setUpClass(cls):
        sources = {cls.source, "src/bulanci/CDSObject.cpp"}
        cls.rows = {va: r for va, r in check_matches.submissions().items() if r["source"] in sources}
        cls.objects = {s: leaf.compile_unit(leaf.ROOT / s) for s in sources}
        cls.report = verify_rtti.verify_all(cls.rows, cls.objects)
        layout = pe_rtti._layout()
        cls.layout = {s["symbol"]: layout[s["symbol"]] for s in cls.report["sections"]}

    def link(self, objects=None, layout=None):
        with patch.object(check_matches, "submissions", return_value=self.rows), \
                patch.object(pe_rtti, "_layout", return_value=layout or self.layout), \
                patch.object(leaf, "reference_image", side_effect=AssertionError("PE access")), \
                patch.object(verify_rtti, "verify_all", side_effect=AssertionError("verification")):
            return list(pe_rtti.contributions(objects or self.objects))

    def test_complete_comdats_with_weak_default_fold_and_purecall(self):
        pe = PEReader(leaf.reference_image())
        linked = self.link()
        self.assertEqual(len(self.report["table_bindings"]), 2)
        for (va, data, name), row in zip(linked, self.report["sections"], strict=True):
            self.assertEqual((va, len(data), name), (row["va"], row["size"], row["symbol"]))
            self.assertEqual(data, pe.read(va, len(data)))

    def changed(self, name, offset):
        raw = bytearray(self.objects[self.source])
        sym, = [s for s in parse(raw).find(name) if s.section > 0]
        start, = struct.unpack_from("<I", raw, 20 + 40 * (sym.section - 1) + 20)
        raw[start + offset] ^= 1
        return self.objects | {self.source: bytes(raw)}

    def test_type_name_comes_from_the_object(self):
        name = "??_R0?AVCDSObject@@@8"
        original = {key: data for va, data, key in self.link()}
        changed = {key: data for va, data, key in self.link(self.changed(name, 13))}
        expected = bytearray(original[name])
        expected[13] ^= 1
        self.assertEqual(changed, original | {name: bytes(expected)})

    def test_changed_destructor_no_longer_folds(self):
        with self.assertRaisesRegex(ValueError, "No unique implementation"):
            self.link(self.changed("??_GCDSObject@@UAEPAXI@Z", 0))

    def test_conflicting_comdat_cannot_supply_a_duplicate_definition(self):
        changed = self.changed("??_R0?AVCDSObject@@@8", 13)
        objects = self.objects | {"duplicate.cpp": changed[self.source]}
        with self.assertRaisesRegex(ValueError, "Conflicting RTTI definitions"):
            pe_rtti._collect(objects, objects.keys(), self.layout, {})

    def test_bad_placements_and_incomplete_proof(self):
        with self.assertRaisesRegex(ValueError, "Missing RTTI definitions"):
            self.link(layout=self.layout | {"??_R3Absent@@8": 0x480000})
        first, second, *_ = self.layout
        with self.assertRaisesRegex(ValueError, "Overlapping RTTI placement"):
            self.link(layout=self.layout | {second: self.layout[first]})
        with self.assertRaisesRegex(ValueError, "incomplete RTTI proof"):
            verify_rtti.link_layout(self.report)

    def test_thunks_fold_only_after_their_callees(self):
        methods = {"owner": 100, "thunk": 200}
        bodies = {"owner": (b"method", ()), "copy": (b"method", ()),
                  "thunk": (b"adjustor", ((2, 20, "owner"),)),
                  "other": (b"adjustor", ((2, 20, "copy"),))}
        slots = {"copy", "other"}
        self.assertEqual(pe_rtti._fold(methods.copy(), bodies, slots, {}), {"copy": 100, "other": 200})
        with self.assertRaisesRegex(ValueError, "No unique implementation"):
            pe_rtti._fold(methods | {"second": 300}, bodies | {"second": bodies["owner"]}, slots, {})


if __name__ == "__main__":
    unittest.main()
