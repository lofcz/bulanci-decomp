"""Run with python scripts/verify_engine_data_test.py and VC8 installed."""
import struct
import unittest

import check_matches
from eh.coff import parse
from verify_engine_data import load_records, verify_all


class EngineDataTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.texts = "src/bulanci/GameTexts.cpp"
        cls.errors = "src/bulanci/CDSDirectXException.cpp"
        cls.keyboard = "src/bulanci/CKeybShow.cpp"
        sources = {cls.texts, cls.errors, "src/bulanci/CDSStaticTexts.cpp", cls.keyboard,
                   "src/bulanci/CHelpScript.cpp", "src/bulanci/CHistoryScript.cpp",
                   "src/bulanci/CHelpHistoryScript.cpp", "src/bulanci/CDSImage.cpp"}
        cls.rows = [r for r in load_records() if r["source"] in sources]
        cls.entries = {va: r for va, r in check_matches.submissions().items()
                       if r["source"] in sources}
        cls.objects = {}
        failures = check_matches.verify(cls.entries, jobs=2, objects=cls.objects)
        if failures:
            raise AssertionError(failures)

    def test_adjacent_globals_and_shared_literals(self):
        result = verify_all(self.entries, self.objects, records=self.rows)
        spans = {r["va"]: r["size"] for r in result["sections"]}
        self.assertEqual(spans[0x4af9b8], 127 * 4)
        self.assertEqual(spans[0x4afbb4], 16)
        self.assertEqual(spans[0x4b0288], 108 * 8)
        self.assertEqual(spans[0x4b05e8], 17 * 8)
        self.assertEqual(spans[0x4b0670], 53 * 8)
        self.assertEqual(spans[0x47f668], 2)
        self.assertEqual(len(spans), len(result["sections"]))
        self.assertEqual(result["summary"]["relocations"], 130 + 179 + 256 + 16 + 14)
        self.assertEqual(result["summary"]["excluded"], 0)
        replay = verify_all(self.entries, self.objects, result["sections"], records=self.rows)
        self.assertEqual(replay["data_bytes"], 0)
        self.assertEqual(replay["summary"]["relocations"], 0)

    def test_scan_codes_use_the_contiguous_literal_pool(self):
        rows = [r for r in self.rows if r["source"] == self.keyboard]
        result = verify_all(self.entries, self.objects, records=rows)
        spans = {r["va"]: r["size"] for r in result["sections"]}
        self.assertEqual(spans[0x4af368], 1024)
        self.assertEqual(spans[0x4af768], 12)
        self.assertEqual(spans[0x4af774], 12)
        self.assertEqual(spans[0x4af780], 44)
        self.assertEqual(result["summary"]["relocations"], 256)
        table = next(r for r in rows if r["symbol"] == "_scanCodeNames")
        with self.assertRaisesRegex(ValueError, "ambiguous pooled literal"):
            verify_all(self.entries, self.objects, records=[dict(table, reverse_pool=False)])

    def test_folded_callback_requires_both_bodies(self):
        row = next(r for r in self.rows if r["symbol"] == "_historyOpcodes")
        src = row["source"]
        alias, = row["folded"]
        entries = self.entries.copy()
        del entries[0x4217e0]
        result = verify_all(entries, self.objects, records=[row])
        self.assertEqual(result["summary"]["missing"], 1)
        self.assertEqual(result["data_bytes"], 0)
        data = bytearray(self.objects[src])
        section = parse(data).symbol(alias).section
        start, = struct.unpack_from("<I", data, 20 + 40 * (section - 1) + 20)
        data[start] ^= 1
        with self.assertRaisesRegex(ValueError, "different folded callback"):
            verify_all(self.entries, self.objects | {src: bytes(data)}, records=[row])

    def test_anchor_must_be_used_by_passing_code(self):
        entries = self.entries.copy()
        del entries[0x43b6f0]
        rows = [r for r in self.rows if r["symbol"].startswith("?direct")]
        self.assertEqual(len(rows), 3)
        for passed, objects in [(entries, self.objects), (self.entries, {})]:
            result = verify_all(passed, objects, records=rows)
            self.assertEqual(result["summary"]["missing"], 3)
            self.assertEqual(result["data_bytes"], 0)

    def test_invalid_claims(self):
        row = next(r for r in self.rows if r["symbol"] == "_textTable")
        for rows in ([dict(row, size=4)], [row, row]):
            with self.assertRaises(ValueError):
                verify_all(self.entries, self.objects, records=rows)

    def test_padding_is_not_part_of_the_bits_per_pixel_array(self):
        row = next(r for r in self.rows if r["symbol"] == "_DAT_004b0050")
        result = verify_all(self.entries, self.objects, records=[row])
        self.assertEqual(result["data_bytes"], 32)
        self.assertEqual(result["sections"][0]["va"], 0x4b0050)
        for size in (28, 36):
            with self.assertRaisesRegex(ValueError, "invalid engine data alignment"):
                verify_all(self.entries, self.objects, records=[dict(row, size=size)])

    def test_pixel_callbacks_only_account_for_table_bytes(self):
        row = next(r for r in self.rows if r.get("callbacks") == "PixelOps")
        src = row["source"]
        result = verify_all(self.entries, self.objects, records=[row])
        self.assertEqual(result["data_bytes"], 64)
        self.assertEqual(result["summary"]["relocations"], 14)
        self.assertEqual([s["va"] for s in result["sections"]], [0x4b0070])
        # Exchange two read callbacks while retaining all original symbols.
        data = bytearray(self.objects[src])
        unit = parse(data)
        table = unit.symbol(row["symbol"])
        sec = unit.sections[table.section]
        base, = struct.unpack_from("<I", data, 20 + 40 * (table.section - 1) + 24)
        first, second = [base + 10 * i + 4 for i, rel in enumerate(sec.relocations)
                         if rel.offset - table.value in (0, 8)]
        data[first:first + 4], data[second:second + 4] = data[second:second + 4], data[first:first + 4]
        with self.assertRaisesRegex(ValueError, "engine data mismatch at 0x4b0070"):
            verify_all(self.entries, self.objects | {src: bytes(data)}, records=[row])

    def test_pixel_callbacks_require_the_declared_specialization(self):
        row = next(r for r in self.rows if r.get("callbacks") == "PixelOps")
        src = row["source"]
        original = self.objects[src]
        changed = original.replace(b"PixelOps::ReadPacked<1>\0", b"PixelOps::ReadPacked<2>\0")
        self.assertNotEqual(original, changed)
        with self.assertRaisesRegex(ValueError, "wrong pixel specialization"):
            verify_all(self.entries, self.objects | {src: changed}, records=[row])

    def test_pointer_order_matters_even_if_all_strings_still_match(self):
        data = bytearray(self.objects[self.texts])
        unit = parse(data)
        sec = unit.symbol("_textTable").section
        relocs, = struct.unpack_from("<I", data, 20 + 40 * (sec - 1) + 24)
        # Exchange the COFF symbol references of the first two strings.
        data[relocs + 4:relocs + 8], data[relocs + 14:relocs + 18] = (
            data[relocs + 14:relocs + 18], data[relocs + 4:relocs + 8])
        objects = self.objects | {self.texts: bytes(data)}
        with self.assertRaisesRegex(ValueError, "engine data mismatch at 0x4af9b8"):
            verify_all(self.entries, objects, records=self.rows)


if __name__ == "__main__":
    unittest.main()
