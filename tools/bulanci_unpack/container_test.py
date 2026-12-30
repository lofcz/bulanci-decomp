from pathlib import Path
import struct
import tempfile
import unittest
import zlib

import bulanci_unpack as unpack


def archive(size, *chunks):
    data = b"".join(chunks)
    offsets = [12]
    for chunk in chunks:
        offsets.append(offsets[-1] + len(chunk))
    directory = zlib.compress(b"".join(struct.pack("<Q", n) for n in offsets))
    return (struct.pack("<4sQ", b"GZIP", offsets[-1]) + data
            + struct.pack("<QI", size, len(directory)) + directory)


class ContainerTest(unittest.TestCase):
    def test_external_level_with_default_directory_growth(self):
        sign = struct.pack("<IiiB", 2002 << 11 | 3 << 6 | 19, 0, 0, 2)
        directory = struct.pack("<iiIIIqI", 1, 32, 90, 69632, unpack.CLASS_SIGN, 0, len(sign))
        payload = directory + struct.pack("<I", unpack.CLASS_SIGN) + sign
        with tempfile.TemporaryDirectory() as output:
            manifest = unpack.unpack(archive(len(payload), payload), 0, Path(output), "level2.eap", "eap")
        self.assertEqual(manifest.eap_format_tag, 32)
        self.assertEqual(manifest.resources[0]["id"], 69632)
        self.assertNotIn("master pack", " ".join(manifest.notes))

    def test_partial_raw_block_after_deflated_block(self):
        full = bytes(unpack.CHUNK_SIZE)
        for tail in (b"x", bytes(range(251)), zlib.compress(b"a" * 100)):
            with self.subTest(length=len(tail)):
                stream = archive(len(full) + len(tail), zlib.compress(full), tail)
                data, info = unpack.decompress_container(b"prefix" + stream, 6)
                self.assertEqual(data, full + tail)
                self.assertEqual(info.container_total_bytes, len(stream))
                self.assertEqual(info.n_chunks, 2)

    def test_partial_deflated_block_after_raw_block(self):
        full = bytes(range(256)) * (unpack.CHUNK_SIZE // 256)
        tail = b"end" * 200
        stream = archive(len(full) + len(tail), full, zlib.compress(tail))
        data, _ = unpack.decompress_container(stream, 0)
        self.assertEqual(data, full + tail)

    def test_each_block_must_have_its_recorded_length(self):
        first = bytes(unpack.CHUNK_SIZE - 1)
        second = bytes(61)
        stream = archive(len(first) + len(second), zlib.compress(first), zlib.compress(second))
        with self.assertRaisesRegex(ValueError, "chunk 0"):
            unpack.decompress_container(stream, 0)


if __name__ == "__main__":
    unittest.main()
