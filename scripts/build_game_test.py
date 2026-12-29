"""Verify build inputs and the two types of data reused from the retail PE."""

import struct
import unittest

import build_game as game


class GameBuild(unittest.TestCase):
    def test_objects_and_initializer_order(self):
        units = game.sources()
        self.assertEqual({p for p in units if p.suffix == ".cpp"},
                         set((game.ROOT / "src/bulanci").glob("*.cpp")))
        self.assertTrue(all(path.is_file() for path in units))
        order = game.object_order(units)
        startup = game.check_startup.ORDER.read_text().splitlines()
        self.assertEqual(order[:len(startup)], startup)
        libs = game.codec_archives(units)
        self.assertEqual(list(libs), ["libmad.lib", "jpeg.lib", "zlib.lib"])
        self.assertIn("layer12.obj", libs["libmad.lib"])
        self.assertIn("jcparam.obj", libs["jpeg.lib"])
        self.assertIn("inftrees.obj", libs["zlib.lib"])
        members = [name for files in libs.values() for name in files]
        self.assertCountEqual(order + members, [p.with_suffix(".obj").name for p in units])
        self.assertNotIn("minimad.obj", members)

    def test_icon_and_manifest_records(self):
        items = game.resources(game.leaf.reference_image())
        self.assertCountEqual([kind for kind, _, _ in items], [3, 3, 3, 14, 24])
        records = game.resource_file(items)
        pos = 0
        decoded = {}
        while pos < len(records):
            size, head, t, kind, n, name = struct.unpack_from("<II4H", records, pos)
            self.assertEqual((head, t, n), (32, 0xffff, 0xffff))
            lang, = struct.unpack_from("<H", records, pos + 22)
            if pos:
                decoded[kind, name, lang] = records[pos + head:pos + head + size]
            else:
                self.assertEqual((kind, name, lang, size), (0, 0, 0, 0))
            pos += head + ((size + 3) & ~3)
        self.assertEqual(pos, len(records))
        self.assertEqual(decoded, items)

    def test_pack_is_page_aligned_and_separate_from_code(self):
        reference = b"original executable".ljust(4096, b"\0") + b"GZIPpayload"
        for size in (1, 4095, 4096, 4097, 8192):
            image = b"x" * size
            packed = game.append_pack(image, reference)
            offset = game.pack_offset(packed)
            self.assertEqual(packed[:size], image)
            self.assertEqual(packed[size:offset], bytes(-size % 4096))
            self.assertEqual(packed[offset:], b"GZIPpayload")
        self.assertEqual(game.pack_offset(game.leaf.reference_image()), 0xb6000)

    def test_reject_ambiguous_or_unreachable_pack(self):
        with self.assertRaises(ValueError):
            game.append_pack(b"GZIP", b"GZIP")
        with self.assertRaises(ValueError):
            game.append_pack(bytes(4000000), b"GZIP")
        with self.assertRaises(ValueError):
            game.pack_offset(b"unalignedGZIP")


if __name__ == "__main__":
    unittest.main()
