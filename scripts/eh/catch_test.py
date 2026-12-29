"""Run with PYTHONPATH=scripts python -m unittest eh.catch_test."""

import struct
import unittest
from unittest.mock import patch

import match_leaf
from eh import throw_map
from eh.coff import parse
from eh.funcinfo import iter_func_infos


class CatchDescriptorTest(unittest.TestCase):
    name = "??_R0PAVCDSException@@@8"

    @classmethod
    def setUpClass(cls):
        cls.obj = match_leaf.compile_unit(match_leaf.ROOT / "src/bulanci/CBulanci.cpp")
        symbol = parse(cls.obj).symbol(cls.name)
        header = 20 + 40 * (symbol.section - 1)
        cls.raw, cls.reloc = struct.unpack_from("<II", cls.obj, header + 20)

    def test_pointer_matches_typed_handler(self):
        address = throw_map.locate_catch(self.obj, self.name)
        types = {h["pType"] for info in iter_func_infos(match_leaf.reference_image())
                 for block in info["tryMap"] for h in block["handlers"]}
        self.assertIn(address, types)

    def test_wrong_type_or_missing_definition(self):
        for name in ("??_R0?AVCDSException@@@8", "??_R0PAVMissing@@@8"):
            with self.subTest(name=name), self.assertRaises(ValueError):
                throw_map.locate_catch(self.obj, name)

    def test_corrupt_definition(self):
        for offset in (self.raw, self.raw + 4, self.raw + 9, self.reloc, self.reloc + 8):
            obj = bytearray(self.obj)
            obj[offset] ^= 1
            with self.subTest(offset=offset), self.assertRaises(ValueError):
                throw_map.locate_catch(bytes(obj), self.name)

    def test_common_symbol_cannot_supply_type_info(self):
        symbol = parse(self.obj).symbol("??_7type_info@@6B@")
        table, = struct.unpack_from("<I", self.obj, 8)
        obj = bytearray(self.obj)
        struct.pack_into("<I", obj, table + symbol.index * 18 + 8, 4)
        with self.assertRaisesRegex(ValueError, "external type_info"):
            throw_map.locate_catch(bytes(obj), self.name)

    def test_missing_duplicate_or_unaligned_image_copy(self):
        base, data = throw_map.regions()[b".data"]
        vfptr = throw_map.type_info_vtable()
        for image in ((base, b""), (base, data + data), (base + 1, data)):
            with patch.object(throw_map, "regions", return_value={b".data": image}), \
                    patch.object(throw_map, "type_info_vtable", return_value=vfptr), \
                    self.assertRaises(ValueError):
                throw_map.locate_catch(self.obj, self.name)


if __name__ == "__main__":
    unittest.main()
