"""Verify VC8 throw and catch descriptors. Run python scripts/verify_rtti_types_test.py."""

import struct
import unittest

import match_leaf
import verify_crt
from eh.coff import parse
from eh.throw_map import locate_catch, locate_throw


class ThrowTypesTest(unittest.TestCase):
    root = "__TI3PAVCDSException@@"
    descriptor = "??_R0PAVCDSException@@@8"

    @classmethod
    def setUpClass(cls):
        cls.obj = match_leaf.compile_unit(match_leaf.ROOT / "src/bulanci/CGame.cpp")
        cls.nodes = locate_throw(cls.obj, cls.root, {})

    def test_descriptor_is_shared_with_catch(self):
        (node,) = [n for n in self.nodes if n["symbol"] == self.descriptor]
        self.assertEqual(node["va"], locate_catch(self.obj, self.descriptor))
        self.assertEqual(node["size"], 27)

    def test_metadata_requires_correct_section_permissions(self):
        for node in self.nodes:
            for flag in (0x40000000, 0x80000000, 0x80):  # read, write, uninitialized data
                with self.subTest(symbol=node["symbol"], flag=flag):
                    raw = bytearray(self.obj)
                    offset = 20 + 40 * (node["section"] - 1) + 36
                    (flags,) = struct.unpack_from("<I", raw, offset)
                    struct.pack_into("<I", raw, offset, flags ^ flag)
                    with self.assertRaises(ValueError):
                        locate_throw(bytes(raw), self.root, {})
                    if node["symbol"] == self.descriptor:
                        with self.assertRaises(ValueError):
                            locate_catch(bytes(raw), self.descriptor)

    def test_catchable_symbol_must_encode_the_object_size(self):
        for node in self.nodes:
            if node["kind"] == "CatchableType":
                name = node["symbol"].encode()
                broken = self.obj.replace(name, name[:-1] + b"9")
                with self.subTest(symbol=name), self.assertRaises(ValueError):
                    locate_throw(broken, self.root, {})

    def test_copy_constructor_relocation_and_symbol_must_agree(self):
        # VC8's nontrivial CRT exceptions have a copy constructor and a
        # two-digit object size. Use only independently replayed archive VAs.
        root = "__TI2?AVbad_alloc@std@@"
        records = verify_crt.load_records()
        members = {r["member"] for r in records
                   if r["symbol"] in (root, "??0exception@std@@QAE@ABV01@@Z")}
        sections = verify_crt.verify_all(records=[r for r in records if r["member"] in members])["sections"]
        bindings = {r["symbol"]: r["va"] + r["symbol_offset"] for r in sections}
        (member,) = [s["member"] for s in sections if s["symbol"] == root]
        obj = verify_crt.archive_members(verify_crt.LIBRARY.read_bytes())[member]
        nodes = locate_throw(obj, root, bindings)
        coff = parse(obj)
        (symbols,) = struct.unpack_from("<I", obj, 8)
        for node in nodes:
            if node["kind"] != "CatchableType":
                continue
            name = node["symbol"]
            section = coff.sections[node["section"]]
            (ctor,) = [r.symbol for r in section.relocations if r.offset == 24]
            typo = name.replace(ctor.name, ctor.name[:-1] + "X")
            broken = obj.replace(name.encode(), typo.encode())
            with self.subTest(symbol=name, defect="suffix"), self.assertRaises(ValueError):
                locate_throw(broken, root, bindings)
            raw = bytearray(obj)
            struct.pack_into("<H", raw, symbols + 18 * ctor.index + 14, 0)
            with self.subTest(symbol=name, defect="data target"), self.assertRaises(ValueError):
                locate_throw(bytes(raw), root, bindings)


if __name__ == "__main__":
    unittest.main()
