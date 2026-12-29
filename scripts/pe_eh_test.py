"""Recompile representative VC8 owners, then link from COFF without the PE."""

import json
import struct
import unittest
from unittest.mock import patch

import check_matches
from eh.coff import parse
from eh.funcinfo import PEReader
import match_leaf as leaf
import pe_eh
import verify_eh


class ExceptionLinkTest(unittest.TestCase):
    jpeg = "src/bulanci/CDSJpegImage.cpp"
    compress = 0x431e50

    @classmethod
    def setUpClass(cls):
        manifest = check_matches.submissions()
        # A value throw, two image catches, and three pointer throws that
        # share catchable types, including two sites with the same ThrowInfo.
        cls.rows = {k: manifest[k] for k in (0x401000, 0x431b70, cls.compress,
                                             0x434c20, 0x434d00, 0x434d50)}
        cls.objects = {s: leaf.compile_unit(leaf.ROOT / s) for s in {r["source"] for r in cls.rows.values()}}
        dtor = manifest[0x4256c0]
        cls.proof = verify_eh.verify_all(cls.rows, cls.objects, {dtor["symbol"]: 0x4256c0})
        cls.records = verify_eh.link_layout(cls.rows, cls.proof)
        cls.layout = "\n".join(map(json.dumps, cls.records))
        cls.name = cls.rows[cls.compress]["symbol"]
        cls.obj = parse(cls.objects[cls.jpeg])

    def link(self, *, raw=None, layout=None):
        objects = self.objects if raw is None else self.objects | {self.jpeg: raw}
        with patch.object(leaf, "reference_image", side_effect=AssertionError), \
                patch.object(verify_eh, "verify_all", side_effect=AssertionError), \
                patch.object(check_matches, "submissions", return_value=self.rows), \
                patch.object(pe_eh, "LAYOUT") as path:
            path.read_text.return_value = layout or self.layout
            return {va: data for va, data, _ in pe_eh.contributions(objects)}

    def test_exact_paired_sections_and_deduplicated_throws(self):
        pe = PEReader(leaf.reference_image())
        expected = {s["va"]: pe.read(s["va"], s["size"], s["kind"] == ".text$x")
                    for s in self.proof["sections"]}
        self.assertEqual(self.link(), expected)
        self.assertEqual(self.link(layout="\n".join(reversed(self.layout.splitlines()))), expected)

    def test_catch_pointer_follows_parent_coff_label(self):
        label = self.obj.symbol("__catch$" + self.name + "$0")
        raw = bytearray(self.objects[self.jpeg])
        symbols, = struct.unpack_from("<I", raw, 8)
        struct.pack_into("<I", raw, symbols + 18 * label.index + 8, label.value + 1)
        data = self.proof["rows"][self.compress]["sections"][1]
        site, = [r.offset for r in self.obj.sections[data["section"]].relocations if r.symbol == label]
        expected = self.link()
        changed = bytearray(expected[data["va"]])
        struct.pack_into("<I", changed, site, self.compress + label.value + 1)
        self.assertEqual(self.link(raw=bytes(raw)), expected | {data["va"]: bytes(changed)})

    def test_unregistered_handler_and_misplaced_prefix_fail(self):
        handler = self.obj.symbol(pe_eh.HANDLER + self.name)
        sx, = [s for s in self.obj.sections.values() if s.name == ".sxdata"]
        raw = bytearray(self.objects[self.jpeg])
        start, = struct.unpack_from("<I", raw, 20 + 40 * (sx.index - 1) + 20)
        site = sx.data.index(struct.pack("<I", handler.index))
        struct.pack_into("<I", raw, start + site, self.obj.symbol(self.name).index)
        with self.assertRaisesRegex(ValueError, "unregistered"):
            self.link(raw=bytes(raw))
        record, = [r for r in self.records if r.get("parent") == self.rows[self.compress]["va"]]
        layout = self.layout.replace(record["code"], hex(int(record["code"], 0) + 1))
        with self.assertRaisesRegex(ValueError, "association"):
            self.link(layout=layout)

    def test_layout_requires_complete_pairs_and_placed_throw_roots(self):
        root = next(r for r in self.records if r.get("symbol", "").startswith("__TI"))
        for records in (self.records[1:], self.records + self.records[:1],
                        [r for r in self.records if r != root], self.records + [root]):
            with self.assertRaises(ValueError):
                pe_eh.placements(self.rows, records)
        with self.assertRaisesRegex(ValueError, "incomplete EH section set"):
            verify_eh.link_layout(self.rows, self.proof | {"sections": self.proof["sections"][1:]})

    def test_anonymous_cleanups_stay_local_across_checkout_paths(self):
        first = "??1AnimationRef@?A0x1234abcd@@QAE@XZ"
        second = first.replace("1234abcd", "87654321")
        key = pe_eh.symbol_key("src/bulanci/CSwitch.cpp", first)
        self.assertEqual(key, pe_eh.symbol_key("src/bulanci/CSwitch.cpp", second))
        self.assertNotEqual(key, pe_eh.symbol_key(self.jpeg, second))


if __name__ == "__main__":
    unittest.main()
