"""SafeSEH provenance checks. Run PYTHONPATH=scripts python -m unittest eh.handlers_test."""

import struct
import unittest

import match_leaf
import verify_crt
from eh.coff import parse
from eh.funcinfo import PEReader
from eh.handlers import checked_handler, read_handlers, registered_symbols


class HandlerTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.reader = PEReader(match_leaf.reference_image())
        raw = cls.reader.data
        cls.opt = struct.unpack_from("<I", raw, 60)[0] + 24
        cls.base, = struct.unpack_from("<I", raw, cls.opt + 28)
        cls.directory = cls.opt + 96 + 10 * 8
        cls.config = cls.base + struct.unpack_from("<I", raw, cls.directory)[0]
        cls.table, cls.count = struct.unpack("<II", cls.reader.read(cls.config + 64, 8))
        members = verify_crt.archive_members(verify_crt.LIBRARY.read_bytes())
        name = "__ehhandler$?CallUnexpected@@YAXPBU_s_ESTypeList@@@Z"
        row, = [r for r in verify_crt.load_records() if r["symbol"] == name]
        cls.obj = members[row["member"]]
        cls.coff = parse(cls.obj)
        cls.handler = cls.coff.symbol(row["symbol"])
        cls.va = int(row["va"], 0) + cls.handler.value
        cls.unwind = parse(members[r"build\intel\mt_obj\exsup.obj"])

    def offset(self, va):
        return next(ptr + va - start for start, end, ptr, _ in self.reader.sections
                    if start <= va < end)

    def test_registered_handlers(self):
        addresses = read_handlers(self.reader)
        self.assertEqual(len(addresses), 473)
        self.assertEqual(tuple(sorted(set(addresses))), addresses)
        self.assertEqual(
            set(registered_symbols(self.coff)),
            {self.handler, self.coff.symbol("__except_handler4")},
        )
        checked_handler(self.coff, self.handler, self.reader, self.va)
        with self.assertRaisesRegex(ValueError, "absent from PE"):
            checked_handler(self.coff, self.handler, self.reader, self.va + 1)

    def test_assembler_duplicate_is_one_interior_symbol(self):
        # exsup.obj carries the same local handler in two .sxdata sections.
        self.assertEqual(sum(s.name == ".sxdata" for s in self.unwind.sections.values()), 2)
        sym, = registered_symbols(self.unwind)
        self.assertEqual(sym.name, "__unwind_handler")
        self.assertGreater(sym.value, 0)

    def test_invalid_load_configuration_or_table(self):
        config, table = self.offset(self.config), self.offset(self.table)
        first, second = struct.unpack_from("<II", self.reader.data, table)
        for field, value in (
            (self.opt + 92, 10), (self.directory + 4, 56), (config, 64),
            (config + 64, self.config), (config + 64, self.table + 1),
            (config + 68, 0), (config + 68, 0xFFFFFFFF),
            (table, second), (table + 4, first - 1),
            (table + 4 * (self.count - 1), self.table - self.base),
        ):
            with self.subTest(field=hex(field), value=hex(value)):
                raw = bytearray(self.reader.data)
                struct.pack_into("<I", raw, field, value)
                with self.assertRaises(ValueError):
                    read_handlers(PEReader(raw))

    def test_corrupt_registration_keeps_code_intact(self):
        sec, = [s for s in self.coff.sections.values() if s.name == ".sxdata"]
        header = 20 + 40 * (sec.index - 1)
        ptr, = struct.unpack_from("<I", self.obj, header + 20)
        symbols, = struct.unpack_from("<I", self.obj, 8)
        feature = self.coff.symbol("@feat.00")
        for field, value in (
            (symbols + 18 * feature.index + 8, 0),
            (header + 36, sec.flags & ~0x200),
            (ptr, 0xFFFFFFFF), (ptr, feature.index),
            (ptr, self.coff.symbol("__except_handler4").index),
            (ptr, self.coff.symbol("___CxxFrameHandler3").index),
        ):
            with self.subTest(field=field, value=value):
                raw = bytearray(self.obj)
                struct.pack_into("<I", raw, field, value)
                changed = parse(raw)
                with self.assertRaises(ValueError):
                    checked_handler(changed, self.handler, self.reader, self.va)


if __name__ == "__main__":
    unittest.main()
