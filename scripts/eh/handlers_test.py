"""SafeSEH provenance checks. Run PYTHONPATH=scripts python -m unittest eh.handlers_test."""

import struct
import unittest
from unittest.mock import patch

import match_leaf
import verify_crt
from eh.coff import parse
from eh.funcinfo import PEReader
from eh.handlers import audit, checked_handler, read_handlers, registered_symbols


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

    def test_archive_only_cannot_complete_the_table(self):
        report = {"sections": [], "rows": {}, "associated": {}}
        result = audit(self.reader, report, {})
        self.assertEqual(result["safe_seh_count"], self.count)
        self.assertEqual(result["safe_seh_crt"], 6)
        self.assertEqual(result["safe_seh_engine"], 0)
        self.assertFalse(result["safe_seh_complete"])
        self.assertNotIn("sections", result)
        self.assertEqual(len(result["safe_seh_missing"]), self.count - 6)
        self.assertNotIn(self.va, result["safe_seh_missing"])
        for va in (self.table, self.table + self.count * 4 - 1):
            with self.assertRaisesRegex(ValueError, "overlapping SafeSEH table"):
                audit(self.reader, report, {va: {"va": va, "size": 1}})

    def test_undefined_registration_requires_both_sides(self):
        report = {"sections": [], "rows": {}, "associated": {}}

        def defined_only(obj):
            return tuple(s for s in registered_symbols(obj) if s.section)

        with patch("eh.handlers.registered_symbols", side_effect=defined_only):
            with self.assertRaisesRegex(ValueError, "inconsistent CRT SafeSEH"):
                audit(self.reader, report, {})
        rows = verify_crt.load_records()
        for missing in ("__except_handler4", "__SEH_prolog4", "__load_config_used"):
            subset = [r for r in rows if r["symbol"] != missing]
            with patch.object(verify_crt, "load_records", return_value=subset):
                with self.assertRaisesRegex(ValueError, "missing SafeSEH archive evidence"):
                    audit(self.reader, report, {})

    def test_interior_handler_cannot_slide_within_exact_code(self):
        report = {"sections": [], "rows": {}, "associated": {}}
        row, = [r for r in verify_crt.load_records() if r["symbol"] == "__global_unwind2"]
        handler, = registered_symbols(self.unwind)
        va = verify_crt.address(row["va"]) + handler.value
        index = read_handlers(self.reader).index(va)
        raw = bytearray(self.reader.data)
        struct.pack_into("<I", raw, self.offset(self.table) + index * 4, va + 1 - self.base)
        changed = PEReader(raw)
        self.assertEqual(read_handlers(changed)[index], va + 1)
        with self.assertRaisesRegex(ValueError, "requires the verified image"):
            audit(changed, report, {})
        with patch.object(match_leaf, "reference_image", return_value=changed.data):
            with self.assertRaisesRegex(ValueError, "inconsistent CRT SafeSEH"):
                audit(changed, report, {})


if __name__ == "__main__":
    unittest.main()
