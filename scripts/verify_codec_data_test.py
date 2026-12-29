"""Run with python scripts/verify_codec_data_test.py and VC8 installed."""
import copy
import unittest

import verify_codec_data as codec


class CodecDataTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rows = codec.load_records()
        cls.objects = {s: codec.leaf.compile_unit(codec.leaf.ROOT / s)
                       for s in sorted(codec.sources())}
        cls.report = codec.verify_all(cls.objects)

    def test_complete_replay(self):
        self.assertEqual(self.report["summary"]["excluded"], 0)
        self.assertEqual(len(self.rows), len(self.report["sections"]))
        self.assertEqual(sum(r["size"] for r in self.rows), self.report["data_bytes"])
        self.assertEqual(self.report["summary"]["relocations"], 88)

    def test_missing_data_only_units(self):
        absent = {"third_party/libmad-0.15.1b/huffman.c", "third_party/libmad-0.15.1b/layer12.c"}
        result = codec.verify_all({s: obj for s, obj in self.objects.items() if s not in absent})
        self.assertEqual(result["summary"]["missing"], 2)
        self.assertEqual(result["summary"]["excluded"], 2)
        self.assertEqual(self.report["data_bytes"] - result["data_bytes"], 4672 + 828)
        self.assertEqual(codec.verify_all({})["data_bytes"], 0)

    def test_overlap_excludes_whole_table(self):
        result = codec.verify_all(self.objects, reserved=[dict(va=0x48bb39, size=1)])
        self.assertEqual(result["summary"]["excluded"], 1)
        self.assertEqual(self.report["data_bytes"] - result["data_bytes"], 67288)
        self.assertEqual(self.report["summary"]["relocations"] -
                         result["summary"]["relocations"], 27)

    def test_reserved_codec_sections_do_not_get_second_credit(self):
        result = codec.verify_all(self.objects, reserved=self.report["sections"])
        self.assertEqual(result["summary"]["excluded"], len(self.rows))
        self.assertEqual(result["summary"]["relocations"], 0)
        self.assertEqual(result["data_bytes"], 0)

    def test_relocated_string_pool_reference(self):
        row = copy.deepcopy(next(r for r in self.rows if r["symbol"] == "_z_errmsg"))
        symbol = next(iter(row["bindings"]))
        row["bindings"][symbol] = "0x0048971a"
        with self.assertRaisesRegex(ValueError, "invalid codec data target"):
            codec.verify_all(self.objects, records=[row])

    def test_repeated_literals_need_correct_callers(self):
        rows = copy.deepcopy(self.rows)
        tables = [r for r in rows if r["symbol"] == "_extend_test"]
        a, b = tables
        a["va"], b["va"] = b["va"], a["va"]
        with self.assertRaisesRegex(ValueError, "conflicting codec location"):
            codec.verify_all(self.objects, records=rows)

    def test_invalid_claims(self):
        row = next(r for r in self.rows if r["symbol"] == "_configuration_table")
        for claim in (dict(row, source="not-a-vendor.c"), dict(row, size=4),
                      dict(row, bindings={}), dict(row, symbol="unknown"),
                      dict(row, bindings=dict(row["bindings"], _deflate_fast=0x401000))):
            with self.assertRaises(ValueError):
                codec.verify_all(self.objects, records=[claim])
        with self.assertRaises(ValueError):
            codec.verify_all(self.objects, records=[row, row])


if __name__ == "__main__":
    unittest.main()
