import struct
import unittest

from eh import pe_rtti as rtti
from eh.funcinfo import PEReader


class TestIndex(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.image = rtti.match_leaf.reference_image()
        cls.index = rtti.build_index()
        cls.win = next(
            t
            for t in cls.index["vtables"].values()
            if t["name"] == ".?AVCWindow@@" and t["offset"] == 0
        )
        cls.sections = PEReader(cls.image).sections
        cls.h = cls.index["hierarchies"][cls.win["hierarchy"]]
        cls.base = cls.h["bases"][0]

    def reject(self, va, word):
        offset = next(
            ptr + va - start for start, end, ptr, _ in self.sections if start <= va <= end - 4
        )
        sample = bytearray(self.image)
        struct.pack_into("<I", sample, offset, word)
        with self.assertRaises(ValueError):
            rtti._index(sample)

    def test_graph(self):
        tables = self.index["vtables"]
        self.assertEqual(len(tables), 489)
        self.assertEqual(set(self.index["locators"]), {v["locator"] for v in tables.values()})
        self.assertEqual(self.win["name"], ".?AVCWindow@@")
        self.assertEqual(
            {v["offset"] for v in tables.values() if v["type"] == self.win["type"]}, {0, 4, 16, 24}
        )
        self.assertTrue(all(t["name"].startswith(".?AV") for t in tables.values()))
        self.assertTrue(any(t["name"].startswith(".PAV") for t in self.index["types"].values()))

    def test_bad_pointer(self):
        col = self.win["locator"]
        td = self.win["type"]
        for field, value in [
            (col + 12, td + 1),
            (col + 16, td),
            (self.h["va"] + 12, col + 1),
            (self.h["array"], 0),
            (self.base + 24, 0),
            (self.win["va"], td),
            (self.win["va"] - 4, 0),
            (td + 4, 1),
            (self.index["types"][td]["vftable"] - 4, 0),
        ]:
            with self.subTest(field=hex(field)):
                self.reject(field, value)

    def test_bad_structure(self):
        col = self.win["locator"]
        for field, value in [
            (col, 1),
            (col + 4, 0x888),
            (col + 8, 4),
            (self.base + 4, 0),
            (self.base + 12, 0),
            (self.h["va"] + 8, 0xFFFFFFFF),
            (self.h["array"] + 4 * len(self.h["bases"]), 1),
        ]:
            with self.subTest(field=hex(field)):
                self.reject(field, value)

    def test_truncation(self):
        for size in (0, 63, 512, 0x87000, 0xB3000):
            with self.subTest(size=size), self.assertRaises(ValueError):
                rtti._index(self.image[:size])


if __name__ == "__main__":
    unittest.main()
