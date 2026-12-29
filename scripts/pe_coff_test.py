import struct
import unittest
from unittest.mock import patch

from eh.coff import Relocation, Section, Symbol
from eh.funcinfo import PEReader
import match_leaf
from pe_coff import relocate
import pe_sdk
import verify_crt


class LinkCOFF(unittest.TestCase):
    def setUp(self):
        symbol = Symbol(0, "_func", 0, 0, 32, 2, ())
        data = struct.pack("<II", 4, 8)
        self.section = Section(1, ".text", data, 0x60000020, len(data), [
            Relocation(4, 0, symbol, 20, 8), Relocation(0, 0, symbol, 6, 4)])

    def test_offsets_addends_and_pc(self):
        result = relocate(self.section, 0x401000, lambda r: 0x402000)
        self.assertEqual(struct.unpack("<II", result), (0x402004, 0x1000))
        self.assertEqual(struct.unpack("<II", self.section.data), (4, 8))

    def test_cannot_apply_a_site_twice(self):
        self.section.relocations.append(self.section.relocations[0])
        with self.assertRaisesRegex(ValueError, "invalid relocation"):
            relocate(self.section, 0x401000, lambda r: 0x402000)

    def test_requires_full_section_and_all_bindings(self):
        with self.assertRaisesRegex(ValueError, "invalid binding"):
            relocate(self.section, 0x401000, lambda r: None)
        self.section.data = b""
        with self.assertRaisesRegex(ValueError, "incomplete"):
            relocate(self.section, 0x401000, lambda r: 0x402000)

    def test_link_library_without_executable(self):
        with patch.object(match_leaf, "reference_image", side_effect=AssertionError):
            imports = {item["slot"]: name.removeprefix("_").split("@")[0]
                       for name, item in pe_sdk.import_tables().symbols.items()}
            linked = list(verify_crt.linked_sections(imports=imports))
        self.assertEqual(len(linked), len(verify_crt.load_records()))
        pe = PEReader(match_leaf.reference_image())
        for va, data, sec, row in linked:
            self.assertEqual(pe.read(va, sec.size, bool(sec.flags & 0x20)), data, row["member"])


if __name__ == "__main__":
    unittest.main()
