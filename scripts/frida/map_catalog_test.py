import json
from pathlib import Path
import struct
import tempfile
import unittest

import gzip_stream
import map_catalog as catalog
from map_catalog import pack


def script(title, version, guid):
    def literal(slot, text):
        return bytes([11, slot, 27]) + text.encode("utf-16-le") + b"\0\0"

    code = (b"\0" + literal(0, title) + struct.pack("<BBBi", 11, 1, 0, version)
            + literal(2, guid) + struct.pack("<BBi", 17, 0, 0))
    return struct.pack("<III", len(code), 1, 3) + code + bytes(4)


def sign(day):
    return struct.pack("<IIIB", 2006 << 11 | 1 << 6 | day, 0, 0, 0)


def bundle(*resources):
    headers = bytearray(struct.pack("<II", len(resources), pack.FORMAT_TAG_EDITOR))
    data = bytearray()
    for key, kind, body in resources:
        headers.extend(struct.pack("<IIIQI", pack.MARKER_HEADER, key, kind, len(data), len(body)))
        data.extend(struct.pack("<I", kind) + body)
    return gzip_stream.encode(bytes(headers + data))


class MapCatalogTest(unittest.TestCase):
    def test_drag_reaches_bottom_with_or_without_a_horizontal_bar(self):
        replay = catalog.scroll_levels()
        press, release = replay["clicks"][-2:]
        self.assertEqual((press[1], release[1]), (0x201, 0x202))
        drag = [point[1] for point in replay["positions"][press[0] - 1:release[0]]]
        for bottom in (474, 487):
            with self.subTest(bottom=bottom):
                self.assertGreaterEqual(drag[-1], bottom)
                self.assertTrue(set(range(337, bottom + 1)).issubset(drag))

    def test_row_visibility_uses_the_rendered_viewport(self):
        level = dict(key=3, title="Last", version=1, guid="test")
        packs = {"map.eap": dict(eligible=True, levels=[level])}
        table = dict(event="catalog", opened=[dict(file="map.eap", accepted=True)],
                     levels=[dict(level, file="map.eap")])
        bounds = dict(frame=1, top=472, bottom=487)
        lobby = dict(event="lobby", added=[0], viewport=[263, 323, 444, 487], painted=[[0, bounds]])
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp)
            trace = work / "trace.json"
            frame = bytearray(800 * 600 * 2)
            frame[2 * (480 * 800 + 270)] = 31
            (work / "menu-01.raw").write_bytes(frame)
            trace.write_text(json.dumps([table, lobby]))
            self.assertEqual(catalog.verify_lobby(work, packs)["rows"], 1)
            lobby["viewport"][3] = 474
            trace.write_text(json.dumps([table, lobby]))
            with self.assertRaisesRegex(ValueError, "clipped"):
                catalog.verify_lobby(work, packs)

    def test_only_the_last_sign_controls_admission(self):
        for day, eligible in ((15, False), (16, True)):
            raw = bundle((1, pack.CLASS_SIGN, sign(17)), (2, pack.CLASS_SIGN, sign(day)))
            self.assertEqual(catalog.inspect(raw)["eligible"], eligible)
        self.assertFalse(catalog.inspect(bundle())["eligible"])

    def test_damage_in_an_unrelated_resource_does_not_hide_the_script(self):
        raw = bundle((1, pack.CLASS_SIGN, sign(16)),
                     (2, pack.CLASS_BITMAP_SPECIAL, bytes(2 * pack.CHUNK_SIZE)),
                     (3, pack.CLASS_SCRIPT, script("Dvě věže", 7, "same")))
        info, offsets = pack.container_directory(raw, 0)
        raw[offsets[2] - 1] ^= 1
        with self.assertRaisesRegex(ValueError, "chunk 1"):
            pack.decompress_container(raw, 0)
        result = catalog.inspect(raw)
        self.assertEqual(result["graphics"], [2])
        self.assertEqual(result["music"], [])
        self.assertEqual(result["decoded"], info.uncompressed_size - pack.CHUNK_SIZE)
        error, = result["errors"]
        self.assertEqual(error["block"], 1)
        self.assertEqual(error["resources"], [dict(key=2, classId=pack.CLASS_BITMAP_SPECIAL)])
        self.assertEqual(result["levels"], [dict(key=3, title="Dvě věže", version=7, guid="same")])

    def test_music_and_images_keep_their_own_keys(self):
        raw = bundle((12, pack.CLASS_BITMAP_JPEG, b""), (13, pack.CLASS_MP3, b""),
                     (17, pack.CLASS_BITMAP_BMP, b""), (26, pack.CLASS_BITMAP_SPECIAL, b""))
        result = catalog.inspect(raw)
        self.assertEqual(result["music"], [13])
        self.assertEqual(result["graphics"], [12, 17, 26])

    def test_invalid_boundaries(self):
        record = (1, pack.CLASS_SIGN, sign(16))
        with self.assertRaisesRegex(ValueError, "duplicate key"):
            catalog.inspect(bundle(record, record))
        with self.assertRaisesRegex(ValueError, "trailing bytes"):
            catalog.inspect(bundle(record) + b"x")

    def test_lobby_resolves_duplicate_guids_from_the_end(self):
        packs, levels, opened = {}, [], []
        for name, version in (("a.eap", 1), ("b.eap", 2)):
            row = dict(key=3, version=version, title=name, guid="shared")
            levels.append(dict(file=name, **row))
            packs[name] = dict(eligible=True, levels=[row])
            opened.append(dict(file=name, accepted=True))
        table = dict(opened=opened, levels=levels)
        self.assertEqual(catalog.verify_table(packs, table, [1, 1]), {"a.eap": "b.eap"})
        with self.assertRaisesRegex(ValueError, "last occurrence"):
            catalog.verify_table(packs, table, [0, 1])
        with self.assertRaisesRegex(ValueError, "out of order"):
            catalog.verify_table(packs, dict(table, levels=levels[::-1]), [1, 1])
        with self.assertRaisesRegex(ValueError, "descriptions"):
            catalog.verify_table(packs, dict(table, levels=levels[:1]), [0])


if __name__ == "__main__":
    unittest.main()
