"""Run with PYTHONPATH=scripts python -m unittest eh.funcinfo_test."""

import struct
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import check_matches
from eh.coff import parse
from verify_eh import verify_all, verify_owner


class TableOwnershipTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        # OpenPackStream has two typed catches, several cleanup functions, and
        # two unwind entries legitimately pointing at the same cleanup.
        cls.va = 0x401D80
        manifest = check_matches.submissions()
        owners = {
            "??1CDsString@@QAE@XZ",
            "??1CDSHeapBuffer@@QAE@XZ",
            "??1?$CDSStreamReference@VIDSStream@@@@QAE@XZ",
        }
        rows = {va: r for va, r in manifest.items() if va == cls.va or r["symbol"] in owners}
        sources = {r["source"] for r in rows.values()}
        units = {va: r for va, r in manifest.items() if r["source"] in sources}
        objects = {}
        with tempfile.TemporaryDirectory() as work, patch.object(check_matches, "BUILD", Path(work)):
            errors = check_matches.verify(units, jobs=2, objects=objects)
        if errors:
            raise AssertionError(errors)
        cls.row = rows[cls.va]
        cls.obj = objects[cls.row["source"]]
        cls.proof = verify_all(rows, objects)["rows"][cls.va]
        if cls.proof["status"] != "exact":
            raise AssertionError(cls.proof)
        cls.trusted = next(s["externals"] for s in cls.proof["sections"] if s["kind"] == ".text$x")
        coff = parse(cls.obj)
        cls.table, = struct.unpack_from("<I", cls.obj, 8)
        cls.owner = coff.symbol(cls.row["symbol"])
        cls.catches = [s for s in coff.sections[cls.owner.section].symbols
                       if s.name.startswith("__catch$")]
        cls.bases = {s["section"]: s["va"] for s in cls.proof["sections"]}
        info = coff.symbol("__ehfuncinfo$" + cls.row["symbol"])
        cls.refs = {r.symbol.name.split("$")[0]: r.symbol
                    for r in coff.sections[info.section].relocations}

    def reject(self, obj):
        result = verify_owner(bytes(obj), self.row, self.trusted)
        self.assertEqual(result["status"], "blocked", result)
        self.assertEqual(result["sections"], [])

    def change_symbol(self, sym, value, section, kind, storage):
        obj = bytearray(self.obj)
        struct.pack_into("<IhHB", obj, self.table + 18 * sym.index + 8, value, section, kind, storage)
        self.reject(obj)

    def test_multiple_catches_and_shared_action(self):
        self.assertEqual(len(self.proof["tries"]), 2)
        actions = [u["action"] for u in self.proof["actions"] if u["action"]]
        self.assertLess(len(set(actions)), len(actions))

    def test_same_address_in_wrong_section(self):
        for role in ("__catchsym", "__unwindtable", "__tryblocktable", "__unwindfunclet"):
            with self.subTest(role=role):
                sym = self.refs[role]
                # Preserve the resolved pointer and all bytes. A static label
                # outside the parent is not a definition in the EH section.
                value = self.bases[sym.section] + sym.value - self.va
                self.assertGreaterEqual(value, self.row["size"])
                self.change_symbol(sym, value, self.owner.section, 0, 3)

    def test_inline_catch_requires_static_function(self):
        sym = self.refs["__catch"]
        for kind, storage in ((0, 3), (32, 6)):
            with self.subTest(kind=kind, storage=storage):
                self.change_symbol(sym, sym.value, sym.section, kind, storage)

    def test_duplicate_catch_label(self):
        first, second = (self.table + 18 * s.index for s in self.catches)
        obj = bytearray(self.obj)
        obj[first:first + 8] = obj[second:second + 8]
        self.reject(obj)


if __name__ == "__main__":
    unittest.main()
