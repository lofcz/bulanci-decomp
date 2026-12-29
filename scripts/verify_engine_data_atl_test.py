"""Verify the registrar pointers against freshly compiled VC8 objects."""
import struct
import unittest

import check_matches
from eh.coff import parse
from verify_engine_data import atl, load_records, sources, verify_all


class AtlRegistrarTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        units = {atl.KEYBOARD, atl.SOURCE}
        cls.passed = {va: row for va, row in check_matches.submissions().items()
                      if row["source"] in units}
        cls.objects = {}
        failures = check_matches.verify(cls.passed, jobs=2, objects=cls.objects)
        if failures:
            raise AssertionError(failures)
        cls.rows = [row for row in load_records() if row["source"] in units]
        cls.registrar = [row for row in cls.rows if row["source"] == atl.SOURCE]
        cls.unit = parse(cls.objects[atl.SOURCE])
        cls.section = cls.unit.symbol(atl.SYMBOLS[0]).section

    def test_only_new_literals_and_real_pointers_are_counted(self):
        self.assertIn(atl.SOURCE, sources())
        keys = [r for r in self.rows if r["source"] == atl.KEYBOARD]
        baseline = verify_all(self.passed, self.objects, records=keys)
        result = verify_all(self.passed, self.objects, records=self.registrar + keys)
        self.assertEqual(result["data_bytes"] - baseline["data_bytes"], 82)
        self.assertEqual(result["summary"]["relocations"] - baseline["summary"]["relocations"], 8)
        self.assertEqual([(r["va"], r["size"]) for r in result["sections"]
                          if r["source"] == atl.SOURCE],
                         [(0x483c04, 18), (0x483c18, 24), (0x483c30, 8)] +
                         [(0x483c38 + i * 4, 4) for i in range(8)])
        reserved = [dict(va=0x483c04, size=1), dict(va=0x483c39, size=2)]
        partial = verify_all(self.passed, self.objects, reserved, records=self.rows)
        self.assertEqual(partial["data_bytes"], result["data_bytes"] - 22)
        self.assertEqual(partial["summary"]["excluded"], 2)
        replay = verify_all(self.passed, self.objects, result["sections"], records=self.rows)
        self.assertEqual(replay["data_bytes"], 0)
        self.assertEqual(replay["summary"]["missing"], 0)

    def test_requires_verified_keyboard_names_and_atl_object(self):
        passed = self.passed.copy()
        del passed[atl.LABEL]
        objects = self.objects.copy()
        del objects[atl.SOURCE]
        for entries, units, rows in ((passed, self.objects, self.rows),
                                     (self.passed, objects, self.rows),
                                     (self.passed, self.objects, self.registrar)):
            result = verify_all(entries, units, records=rows)
            self.assertFalse(any(r["source"] == atl.SOURCE for r in result["sections"]))
            self.assertGreaterEqual(result["summary"]["missing"], 8)

    def test_rechecks_keyboard_caller(self):
        data = bytearray(self.objects[atl.KEYBOARD])
        owner = self.passed[atl.LABEL]
        section = parse(data).symbol(owner["symbol"]).section
        offset, = struct.unpack_from("<I", data, 20 + 40 * (section - 1) + 20)
        data[offset] ^= 1
        with self.assertRaisesRegex(ValueError, "unverified keyboard label caller"):
            verify_all(self.passed, self.objects | {atl.KEYBOARD: bytes(data)}, records=self.rows)

    def test_rejects_reordered_pointers_and_bad_addends(self):
        header = 20 + 40 * (self.section - 1)
        raw = self.objects[atl.SOURCE]
        data, rel = struct.unpack_from("<II", raw, header + 20)
        reordered, addend = bytearray(raw), bytearray(raw)
        reordered[rel + 4:rel + 8], reordered[rel + 14:rel + 18] = (
            raw[rel + 14:rel + 18], raw[rel + 4:rel + 8])
        addend[data] = 4
        for bad, reason in ((reordered, "pointers differ"), (addend, "registrar relocation")):
            with self.assertRaisesRegex(ValueError, reason):
                verify_all(self.passed, self.objects | {atl.SOURCE: bytes(bad)}, records=self.rows)

    def test_rejects_bad_shared_and_unique_literals(self):
        rels = self.unit.sections[self.section].relocations
        for index, reason in ((0, "conflicting ATL and keyboard string"), (4, "missing pooled literal")):
            data = bytearray(self.objects[atl.SOURCE])
            section = rels[index].symbol.section
            start, = struct.unpack_from("<I", data, 20 + 40 * (section - 1) + 20)
            data[start] ^= 128
            with self.assertRaisesRegex(ValueError, reason):
                verify_all(self.passed, self.objects | {atl.SOURCE: bytes(data)}, records=self.rows)


if __name__ == "__main__":
    unittest.main()
