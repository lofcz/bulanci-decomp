import unittest
from unittest.mock import patch

import check_matches
from eh import bmp
from eh.coff import parse
import match_leaf as leaf


class BitmapTargetsTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.obj = parse(leaf.compile_unit(leaf.ROOT / bmp.SOURCE))
        rows = check_matches.submissions()
        cls.rows = {va: rows[va] for edges in bmp.EDGES.values() for va in edges}
        cls.owners = {r["symbol"]: va for va, r in cls.rows.items()}
        cls.pair = [(va, code) for va, code in bmp.candidates() if va in (0x4320c0, 0x432440)]

    def identify(self):
        return bmp.identify(self.obj, self.rows, self.owners)

    def test_graphs_unique_across_entire_image(self):
        self.assertEqual(self.identify(), {bmp.LOAD: 0x4320c0, bmp.SAVE: 0x432440})

    def test_require_verified_dependencies(self):
        owners = self.owners.copy()
        del owners[self.rows[0x436020]["symbol"]]
        self.assertEqual(bmp.identify(self.obj, self.rows, owners), {})

    def test_missing_or_ambiguous_evidence(self):
        load, save = self.pair
        for candidates in ([load], [save], [load, save, save]):
            with self.subTest(count=len(candidates)), patch.object(
                    bmp, "candidates", return_value=candidates), self.assertRaises(ValueError):
                self.identify()

    def test_remove_loader_call_or_either_recursive_save(self):
        for site in (0x432125, 0x4324e8, 0x43253f):
            entries = []
            for start, data in self.pair:
                if start <= site < start + len(data):
                    code = bytearray(data)
                    self.assertEqual(code[site - start], 0xe8)
                    code[site - start] = 0x90
                    data = bytes(code)
                entries.append((start, data))
            with self.subTest(site=site), patch.object(
                    bmp, "candidates", return_value=entries), self.assertRaises(ValueError):
                self.identify()
