"""Integration checks with the bundled VC8 compiler. Run python scripts/match_leaf_test.py."""

import tempfile
import unittest
from pathlib import Path

import match_leaf as leaf


class LeafTest(unittest.TestCase):
    def test_spatial_pan(self):
        obj = leaf.compile_unit(leaf.ROOT / "src/bulanci/_Globals.cpp")
        symbol = "?ComputeSpatialPan@_Globals@@SAHPBUtagRECT@@@Z"
        with self.assertRaisesRegex(ValueError, "select one"):
            leaf.function(obj, 0x422500, None, {})
        _, code = leaf.function(obj, 0x422500, symbol, {})
        self.assertEqual(code, leaf.original(0x422500, 65))
        self.assertNotEqual(code, leaf.original(0x422500, 66))
        with self.assertRaises(ValueError):
            leaf.original(0x400000, 7)

    def test_global_reference_requires_binding(self):
        with tempfile.TemporaryDirectory() as work:
            src = Path(work) / "try.cpp"
            src.write_text('extern "C" int data[4];\nint *item() { return data + 1; }\n')
            obj = leaf.compile_unit(src)
        with self.assertRaisesRegex(ValueError, "missing --bind _data"):
            leaf.function(obj, 0x401000, None, {})
        _, code = leaf.function(obj, 0x401000, None, {"_data": 0x512340})
        self.assertEqual(code, bytes.fromhex("b8 44 23 51 00 c3"))

    def test_relative_reference(self):
        code = bytearray.fromhex("e8 00 00 00 00")
        leaf.relocate(code, 0x401010, 1, 0x14, 0x401000)
        self.assertEqual(code, bytes.fromhex("e8 eb ff ff ff"))
        with self.assertRaises(ValueError):
            leaf.relocate(code, 0x401010, 1, 0x07, 0x401000)


if __name__ == "__main__":
    unittest.main()
