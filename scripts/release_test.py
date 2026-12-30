"""Check the 1.80 to 1.82 address map. build_game.py --exact checks the result."""

import importlib
import os
import unittest
from unittest.mock import patch

import release


class Release(unittest.TestCase):
    def setUp(self):
        self.addCleanup(importlib.reload, release)

    def load(self, name):
        with patch.dict(os.environ, BULANCI_RELEASE=name):
            return importlib.reload(release)

    def test_ledger_release_is_unchanged(self):
        old = self.load("1.80")
        self.assertEqual(old.address(0x42eb30), 0x42eb30)
        row = {"va": "0x00401000", "bindings": {}}
        self.assertIs(old.convert(row), row)

    def test_moved_functions_and_fixed_data(self):
        new = self.load("1.82")
        self.assertEqual(new.address(0x406340), 0x42ee30)  # CDSPtrSlotVec::Resize
        self.assertEqual(new.address(0x406344), 0x42ee34)
        self.assertEqual(new.address(0x415290), 0x415280)  # CGame::ProcessNetworkMessage
        self.assertEqual(new.address(0x47f668), 0x47f668)
        self.assertEqual(new.convert({"va": "0x00415290"})["va"], "0x00415280")

    def test_functions_do_not_overlap(self):
        new = self.load("1.82")
        rows = sorted((int(r["va"], 0), r["size"]) for r in
                      new.functions(new.CONFIG / "matches.jsonl"))
        self.assertTrue(all(a + size <= b for (a, size), (b, _) in zip(rows, rows[1:])))

    def test_reject_unknown_release(self):
        with self.assertRaisesRegex(ValueError, "unknown release"):
            self.load("2.0")


if __name__ == "__main__":
    unittest.main()
