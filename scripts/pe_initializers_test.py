"""Static link tests for VC8 startup and codec data contributions."""
from pathlib import Path
import struct
import unittest
from unittest.mock import patch

import check_matches
import match_leaf as leaf
import pe_initializers as link
import verify_codec_data
from eh.coff import parse
from eh.funcinfo import PEReader


class InitializerLinkTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        # Use the first two startup units to exercise object order and a multi-slot section.
        cls.order = link.ORDER.read_text().splitlines()[:2]
        engine = {"src/bulanci/" + Path(name).with_suffix(".cpp").name for name in cls.order}
        cls.entries = [(va, r) for va, r in check_matches.submissions().items()
                       if r["source"] in engine and r["symbol"].startswith("??__E")]
        cls.first_size = 4 * sum(Path(r["source"]).with_suffix(".obj").name == cls.order[0]
                                 for _, r in cls.entries)
        cls.objects = {s: leaf.compile_unit(leaf.ROOT / s)
                       for s in sorted(engine | verify_codec_data.sources())}
        cls.pe = PEReader(leaf.reference_image())
        cls.start = next(int(r["va"], 0) + r["size"] for r in link.records("crt.jsonl")
                         if r["symbol"] == "___xc_a")
        cls.end = cls.start + 4 * len(cls.entries)

    def test_link_from_objects_only(self):
        # Narrow the end sentinel and symbol list to the startup prefix. Keep all codecs.
        records = link.records

        def prefix(name):
            if name == "matches.jsonl":
                return [r for _, r in reversed(self.entries)]
            if name == "crt.jsonl":
                return [dict(r, va=hex(self.end)) if r["symbol"] == "___xc_z" else r
                        for r in records(name)]
            return records(name)

        with patch.object(link, "ORDER") as order, patch.object(link, "records", prefix), \
                patch.object(leaf, "reference_image", side_effect=AssertionError("reference read")):
            order.read_text.return_value = "\n".join(self.order)
            spans = list(link.contributions(self.objects))
        sections = verify_codec_data.verify_all(self.objects)["sections"]
        expected = [(self.start, self.end - self.start, ".CRT$XCU")]
        expected.extend((r["va"], r["size"], r["symbol"]) for r in sections)
        self.assertEqual([(va, len(data), symbol) for va, data, symbol in spans], expected)
        for va, data, symbol in spans:
            with self.subTest(symbol=symbol):
                self.assertIsInstance(data, bytes)
                self.assertEqual(data, self.pe.read(va, len(data)))

    def test_startup_object_order_and_bounds(self):
        with patch.object(link, "ORDER") as order:
            order.read_text.return_value = "\n".join(reversed(self.order))
            table = link.initializer_table(self.objects, self.entries, self.start, self.end)
            original = self.pe.read(self.start, self.end - self.start)
            self.assertEqual(table, original[self.first_size:] + original[:self.first_size])
            with self.assertRaisesRegex(ValueError, "sentinels"):
                link.initializer_table(self.objects, self.entries, self.start, self.end + 4)
            with self.assertRaisesRegex(ValueError, "Duplicate initializer"):
                link.initializer_table(self.objects, self.entries * 2, self.start, self.end)

    def test_codec_relocations_follow_their_symbols(self):
        rows = {r["symbol"]: r for r in verify_codec_data.load_records()}
        for name, local in (("_sflen_table", True), ("_static_l_desc", False)):
            row = rows[name]
            section = parse(self.objects[row["source"]]).sections[row["section"]]
            ref = next(r for r in section.relocations
                       if r.symbol.value and (r.symbol.section == section.index) == local)
            moved = int(row["va"], 0) + 32
            _, data, _ = link.codec_data(section, dict(row, va=hex(moved)))
            if local:
                target = moved + ref.symbol.value
            else:
                target = int(row["bindings"][ref.symbol.name], 0)
                with self.assertRaisesRegex(ValueError, "Missing codec binding"):
                    link.codec_data(section, dict(row, bindings={}))
            self.assertEqual(struct.unpack_from("<I", data, ref.offset)[0], target + ref.addend)


if __name__ == "__main__":
    unittest.main()
