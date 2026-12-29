"""Static link tests for the initialized engine data. Requires VC8."""
from concurrent.futures import ThreadPoolExecutor
import struct
import subprocess
import unittest
from unittest.mock import patch

import check_matches
from eh.coff import parse
from eh.funcinfo import PEReader
import match_leaf as leaf
import pe_globals
import verify_engine_data


class GlobalLinkTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.entries = {va: row for va, row in check_matches.submissions().items()
                       if row["source"].startswith("src/")}
        sources = sorted(verify_engine_data.sources())

        def compile_source(source):
            return leaf.compile_unit(leaf.ROOT / source, log=subprocess.DEVNULL)

        with ThreadPoolExecutor(max_workers=2) as pool:
            cls.objects = dict(zip(sources, pool.map(compile_source, sources)))

    def link(self, objects):
        with patch.object(leaf, "reference_image", side_effect=AssertionError("reference read")), \
                patch.object(verify_engine_data, "verify_all", side_effect=AssertionError("verifier")):
            return list(pe_globals.contributions(objects))

    def test_all_spans_match_the_independent_verifier(self):
        linked = self.link(self.objects)
        proof = verify_engine_data.verify_all(self.entries, self.objects)
        self.assertEqual(proof["summary"]["missing"], 0)
        self.assertEqual([(va, len(data), name) for va, data, name in linked],
                         [(s["va"], s["size"], s["symbol"]) for s in proof["sections"]])
        pe = PEReader(leaf.reference_image())
        for va, data, name in linked:
            with self.subTest(va=hex(va), name=name):
                self.assertEqual(data, pe.read(va, len(data)))

    def test_reordered_globals_come_from_their_own_coff_offsets(self):
        # VC8 puts the two arrays in a single section in the opposite order
        # to their final VAs. Change one byte of the second input array.
        source = "src/bulanci/CLevelScore.cpp"
        obj = bytearray(self.objects[source])
        unit = parse(obj)
        symbol = unit.symbol("_defaultDeaths")
        start, = struct.unpack_from("<I", obj, 20 + 40 * (symbol.section - 1) + 20)
        obj[start + symbol.value] ^= 1
        before = {va: data for va, data, _ in self.link(self.objects)}
        after = self.link(self.objects | {source: bytes(obj)})
        changed = [(name, data) for va, data, name in after if data != before[va]]
        payload = unit.sections[symbol.section].data[symbol.value:]
        self.assertEqual(changed, [(symbol.name, bytes([payload[0] ^ 1]) + payload[1:])])

    def test_table_follows_fresh_relocations(self):
        # Swapping two COFF references changes the two slots, while the
        # literal COMDATs retain their original order and addresses.
        source = "src/bulanci/GameTexts.cpp"
        obj = bytearray(self.objects[source])
        unit = parse(obj)
        table = unit.symbol("_textTable")
        section = unit.sections[table.section]
        start, = struct.unpack_from("<I", obj, 20 + 40 * (table.section - 1) + 24)
        a, b = [start + i * 10 + 4 for i, rel in enumerate(section.relocations)
                if rel.offset - table.value in (4, 8)]
        obj[a:a + 4], obj[b:b + 4] = obj[b:b + 4], obj[a:a + 4]
        before = {va: data for va, data, _ in self.link(self.objects)}
        after = self.link(self.objects | {source: bytes(obj)})
        va, table = next((va, data) for va, data, name in after if name == "_textTable")
        original = before[va]
        self.assertNotEqual(table, original)
        before[va] = original[:4] + original[8:12] + original[4:8] + original[12:]
        self.assertEqual({va: data for va, data, _ in after}, before)

    def test_shared_literal_and_callback_must_still_agree(self):
        folded = next(row for row in verify_engine_data.load_records() if row.get("folded"))
        alias, = folded["folded"]
        for source, symbol, reason in [
                ("src/bulanci/GameTexts.cpp", "??_C@_11LOCGONAA@?$AA?$AA@", "pooled definitions"),
                (folded["source"], alias, "folded function")]:
            with self.subTest(symbol=symbol):
                obj = bytearray(self.objects[source])
                section = parse(obj).symbol(symbol).section
                start, = struct.unpack_from("<I", obj, 20 + 40 * (section - 1) + 20)
                obj[start] ^= 1
                with self.assertRaisesRegex(ValueError, reason):
                    self.link(self.objects | {source: bytes(obj)})


if __name__ == "__main__":
    unittest.main()
