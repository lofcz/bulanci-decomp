"""Verify sharing between two checked vftables with distinct destructors."""

import struct
import unittest
from unittest.mock import patch

import check_linked_vtables as linked
import check_matches
import match_leaf as leaf
import verify_rtti
from eh.funcinfo import PEReader


class LinkedVTablesTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        sources = {"src/bulanci/CDSObject.cpp", "src/bulanci/CDSException.cpp"}
        rows = {k: r for k, r in check_matches.submissions().items() if r["source"] in sources}
        objects = {}
        errors = check_matches.verify(rows, objects=objects)
        if errors:
            raise AssertionError(errors)
        cls.rtti = verify_rtti.verify_all(rows, objects)
        cls.symbols = {}
        for name, va in cls.rtti["table_bindings"].items():
            cls.symbols[name] = {("table.obj", va)}
            cls.symbols["??_R4" + name[4:]] = {("table.obj", cls.rtti["tables"][name]["locator"])}
        cls.base = cls.rtti["table_bindings"]["??_7CDSObject@@6B@"]
        cls.exception = cls.rtti["table_bindings"]["??_7CDSException@@6B@"]
        pe = PEReader(leaf.reference_image())
        start, _, raw, _ = pe.sections[1]
        cls.delta = raw - start
        cls.image = pe.data[:max(ptr + end - va for va, end, ptr, _ in pe.sections)]

    def check(self, changes=(), *, symbols=None, rtti=None):
        data = bytearray(self.image)
        for address, target in changes:
            struct.pack_into("<I", data, address + self.delta, target)
        with patch.object(linked, "read_map", return_value=self.symbols if symbols is None else symbols):
            return linked.verify(data, None, self.rtti if rtti is None else rtti)

    def test_shared_method_can_move_as_a_group(self):
        result = self.check([(self.base + 4, 0x401000), (self.exception + 4, 0x401000)])
        self.assertEqual(result, dict(tables=2, slots=7, targets=6))

    def test_rejects_split_and_merge_across_tables(self):
        with self.assertRaisesRegex(ValueError, "splits"):
            self.check([(self.exception + 4, 0x401000)])
        destructor, = struct.unpack_from("<I", self.image, self.base + self.delta)
        with self.assertRaisesRegex(ValueError, "merges"):
            self.check([(self.exception, destructor)])

    def test_equal_counts_cannot_hide_a_different_shared_slot(self):
        first, shared = struct.unpack_from("<II", self.image, self.exception + self.delta)
        with self.assertRaisesRegex(ValueError, "merges"):
            self.check([(self.exception, shared), (self.exception + 4, first)])

    def test_missing_table_and_invalid_pointers(self):
        with self.assertRaisesRegex(ValueError, "Missing"):
            self.check(symbols={})
        with self.assertRaisesRegex(ValueError, "Missing"):
            self.check(rtti=self.rtti | {"sections": []})
        with self.assertRaisesRegex(ValueError, "locator"):
            self.check([(self.base - 4, self.exception)])
        with self.assertRaisesRegex(ValueError, "permissions"):
            self.check([(self.base, self.exception)])


if __name__ == "__main__":
    unittest.main()
