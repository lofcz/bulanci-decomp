"""Verify the resource writer independently of code and PE linking."""

import struct
import unittest

import build_game
import pe_resources


class Resources(unittest.TestCase):
    def test_complete_retail_section(self):
        image = build_game.leaf.reference_image()
        items = build_game.resources(image)
        section = pe_resources.section(items)
        self.assertIsInstance(section, bytes)
        self.assertEqual(len(section), 0x1c08)

        header, = struct.unpack_from("<I", image, 60)
        count, optional = struct.unpack_from("<H12xH", image, header + 6)
        start = header + 24 + optional
        records = [struct.unpack_from("<8sIIII", image, start + i * 40) for i in range(count)]
        (_, length, rva, raw_size, ptr), = [r for r in records if r[0].rstrip(b"\0") == b".rsrc"]
        self.assertEqual((rva, length), (0xbb000, len(section)))
        self.assertEqual(section, image[ptr:ptr + length])
        self.assertEqual(pe_resources.padding(raw_size - length), image[ptr + length:ptr + raw_size])

    def test_numeric_order_languages_and_alignment(self):
        # A second language changes both the directory sizes and data RVAs.
        items = {(24, 1, 1033): b"xml", (3, 10, 1033): b"icon2", (3, 2, 1033): b"abcd",
                 (3, 2, 1029): b"A"}
        section = pe_resources.section(items)
        self.assertEqual(section, pe_resources.section(dict(reversed(items.items()))))

        def directory(pos):
            flags, stamp, major, minor, named, count = struct.unpack_from("<II4H", section, pos)
            self.assertEqual((flags, stamp, major, minor, named), (0, 0, 4, 0, 0))
            return [struct.unpack_from("<II", section, pos + 16 + i * 8) for i in range(count)]

        leaves = []
        for kind, by_id in directory(0):
            self.assertTrue(by_id & 0x80000000)
            for name, by_language in directory(by_id & 0x7fffffff):
                self.assertTrue(by_language & 0x80000000)
                for lang, entry in directory(by_language & 0x7fffffff):
                    self.assertFalse(entry & 0x80000000)
                    key = (kind, name, lang)
                    leaves.append(key)
                    rva, size, codepage, reserved = struct.unpack_from("<4I", section, entry)
                    pos = rva - 0xbb000
                    self.assertEqual((pos % 4, codepage, reserved), (0, 1252, 0))
                    self.assertEqual(section[pos:pos + size], items[key])
        self.assertEqual(leaves, sorted(items))
        self.assertTrue(section.endswith(b"APADabcdicon2PADxmlP"))

    def test_reject_unsupported_records(self):
        for key in [(3, 1), (10, 1, 1033), (3, "name", 1033), (14, -1, 0), (24, 1, 65536)]:
            with self.subTest(key=key), self.assertRaises(ValueError):
                pe_resources.section({key: b"x"})
        with self.assertRaises(TypeError):
            pe_resources.section({(3, 1, 0): "icon"})
        with self.assertRaises(ValueError):
            pe_resources.padding(-1)


if __name__ == "__main__":
    unittest.main()
