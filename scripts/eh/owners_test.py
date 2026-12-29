"""A checked adjustor still depends on its COFF target and weak default."""

import struct
import unittest

import check_matches
from eh.coff import parse
from verify_rtti import verify_all


class AdjustorTest(unittest.TestCase):
    table = "??_7CDSChain@@6BIDSStreamable@@@"
    deleting = "??_ECDSChain@@W3AEPAXI@Z"
    weak = "??_ECDSChain@@UAEPAXI@Z"
    release = "?ReleaseObject@CDSChain@@W3AEXXZ"
    copy = "src/bulanci/CDSView.cpp"
    mouse = "src/bulanci/CDSMouse.cpp"
    mouse_table = "??_7CDSMouse@@6BIDSReferenced@@@"

    @classmethod
    def setUpClass(cls):
        sources = {
            cls.copy,
            cls.mouse,
            "src/bulanci/CDSChain.cpp",
            "src/bulanci/CDSObject.cpp",
            "src/bulanci/CDSException.cpp",
            "src/bulanci/CDSFileStream.cpp",
            "src/bulanci/CDSStreams.cpp",
            "src/bulanci/IDSInterface.cpp",
        }
        cls.rows = {
            va: row for va, row in check_matches.submissions().items() if row["source"] in sources
        }
        cls.objects = {}
        errors = check_matches.verify(cls.rows, jobs=1, objects=cls.objects)
        if errors:
            raise AssertionError(errors)
        cls.raw = cls.objects[cls.copy]
        cls.coff = parse(cls.raw)

    def reject(self, target, *, copy=None, approved=None):
        objects = self.objects if copy is None else {**self.objects, self.copy: bytes(copy)}
        result = verify_all(self.rows, objects, approved)
        table = result["tables"][self.table]
        self.assertEqual(table["status"], "locator_only")
        self.assertIn(target, table["slots"]["unknown"])
        self.assertNotIn(self.table, result["table_bindings"])

    def test_exact(self):
        result = verify_all(self.rows, self.objects)
        self.assertEqual(result["tables"][self.table]["status"], "exact")
        self.assertEqual(result["tables"][self.mouse_table]["status"], "exact")

    def test_direct_adjustor_needs_the_folded_scalar(self):
        # The mouse scalar is folded into CDSException. The adjustor itself
        # has its own checked row, unchanged by either of these mutations.
        original = self.objects[self.mouse]
        coff = parse(original)
        weak = coff.symbol("??_ECDSMouse@@UAEPAXI@Z")
        other = next(s for s in coff.find("??_GCDSObject@@UAEPAXI@Z") if not s.section)
        scalar = next(s for s in coff.find("??_GCDSMouse@@UAEPAXI@Z") if s.section)
        symbols, = struct.unpack_from("<I", original, 8)
        data, = struct.unpack_from("<I", original, 20 + 40 * (scalar.section - 1) + 20)
        for fmt, offset, value in (
            ("<I", symbols + 18 * (weak.index + 1), other.index),
            ("<B", data, original[data] ^ 1),
        ):
            with self.subTest(offset=offset):
                raw = bytearray(original)
                struct.pack_into(fmt, raw, offset, value)
                result = verify_all(self.rows, {**self.objects, self.mouse: bytes(raw)})
                table = result["tables"][self.mouse_table]
                self.assertIn("??_ECDSMouse@@W3AEPAXI@Z", table["slots"]["unknown"])
                self.assertNotIn(self.mouse_table, result["table_bindings"])

    def test_wrong_weak_default_in_another_unit(self):
        raw = bytearray(self.raw)
        symbols, = struct.unpack_from("<I", raw, 8)
        weak = self.coff.symbol(self.weak)
        other = next(s for s in self.coff.find("??_GCDSObject@@UAEPAXI@Z") if not s.section)
        struct.pack_into("<I", raw, symbols + 18 * (weak.index + 1), other.index)
        self.reject(self.deleting, copy=raw)

    def test_strong_override_invalidates_weak_adjustor(self):
        scalar = next(va for va, r in self.rows.items() if r["symbol"] == "??_GCDSChain@@UAEPAXI@Z")
        self.reject(self.deleting, approved={self.weak: scalar})

    def test_differing_adjustor_or_folded_primary_copy(self):
        for symbol in (self.release, "?ReleaseObject@CDSChain@@UAEXXZ"):
            with self.subTest(symbol=symbol):
                section = self.coff.symbol(symbol).section
                data, = struct.unpack_from("<I", self.raw, 20 + 40 * (section - 1) + 20)
                raw = bytearray(self.raw)
                raw[data] ^= 1
                self.reject(self.release, copy=raw)


if __name__ == "__main__":
    unittest.main()
