"""Static checks for the fixed VC8 PE header and its pre-pack checksum."""

import struct
import unittest

import match_leaf as leaf
import pe_header as pe


class PEHeaderTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        # LINK itself has the stock VC8 stub and a different Rich inventory.
        # This also exercises generation before a local game build exists.
        cls.linker = (leaf.MAIN_REPO_ROOT / "tools/msvc8/Bin/link.exe").read_bytes()
        cls.original = leaf.reference_image()

    def test_complete_header_and_checksum_stage(self):
        out = bytearray(pe.header(self.linker))
        self.assertEqual(len(out), 4096)
        self.assertEqual(struct.unpack_from("<I", out, pe.CHECKSUM_OFFSET), (0,))
        self.assertEqual(self.original[pe.FILE_SIZE:pe.FILE_SIZE + 4], b"GZIP")
        # Check the stage against the known file independently of header generation.
        value = pe.checksum(self.original[:pe.FILE_SIZE])
        self.assertNotEqual(pe.checksum(self.original), value)
        struct.pack_into("<I", out, pe.CHECKSUM_OFFSET, value)
        self.assertEqual(bytes(out), self.original[:4096])

    def test_only_the_stock_dos_prefix_is_used(self):
        stub = bytearray(self.linker[:128])
        struct.pack_into("<I", stub, 60, 0)  # Supplied e_lfanew depends on that link.
        out = pe.header(stub)
        self.assertEqual(out, pe.header(self.linker))
        self.assertEqual(struct.unpack_from("<I", out, 60), (pe.PE_OFFSET,))
        rich = out.index(b"Rich", 128, pe.PE_OFFSET)
        key, = struct.unpack_from("<I", out, rich + 4)
        words = [value ^ key for value, in struct.iter_unpack("<I", out[128:rich])]
        self.assertEqual(words[:4], [int.from_bytes(b"DanS", "little"), 0, 0, 0])
        records = tuple((tool >> 16, tool & 0xffff, n)
                        for tool, n in zip(words[4::2], words[5::2], strict=True))
        self.assertEqual(records, pe.TOOLS)

    def test_mapped_and_file_section_lengths(self):
        out = pe.header(self.linker)
        opt = pe.PE_OFFSET + 24
        self.assertEqual(struct.unpack_from("<II", out, opt + 56), (pe.IMAGE_SIZE, len(out)))
        self.assertEqual(pe.FILE_SIZE, 0xb6000)
        self.assertEqual(pe.IMAGE_SIZE, 0xbd000)
        self.assertEqual(pe.RSRC.rva - pe.RSRC.offset, 7 * pe.PAGE)
        self.assertEqual(struct.unpack_from("<II", out, opt + 112), (pe.RSRC.rva, pe.RSRC.size))
        for section in pe.SECTIONS:
            self.assertEqual(section.rva % pe.PAGE, 0)
            self.assertEqual(section.offset % pe.PAGE, 0)
            self.assertEqual(section.raw_size % pe.PAGE, 0)

    def test_checksum_ignores_its_field_and_folds_odd_byte(self):
        image = bytearray(pe.header(self.linker))
        base = pe.checksum(image)
        struct.pack_into("<I", image, pe.CHECKSUM_OFFSET, 0x1234abcd)
        self.assertEqual(pe.checksum(image), base)
        image += struct.pack("<HHB", 0xffff, 0xfffe, 1)
        self.assertEqual(pe.checksum(image), base + 5)
        image[-1] += 1
        self.assertEqual(pe.checksum(image), base + 6)

    def test_checksum_follows_the_supplied_pe_offset(self):
        offset, = struct.unpack_from("<I", self.linker, 60)
        self.assertNotEqual(offset, pe.PE_OFFSET)
        stored, = struct.unpack_from("<I", self.linker, offset + 24 + 64)
        self.assertEqual(pe.checksum(self.linker), stored)

    def test_reject_invalid_stub_and_truncated_pe(self):
        for data in (b"", b"MZ" + bytes(126), self.linker[:120]):
            with self.assertRaises(ValueError):
                pe.header(data)
        for data in (b"", b"MZ" + bytes(512), pe.header(self.linker)[:pe.CHECKSUM_OFFSET + 3]):
            with self.assertRaises(ValueError):
                pe.checksum(data)


if __name__ == "__main__":
    unittest.main()
