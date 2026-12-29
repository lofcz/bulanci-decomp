"""Run python scripts/verify_crt_test.py with the bundled VC8 tools installed."""
import copy
import unittest
from unittest.mock import patch

import verify_crt as crt


class ArchiveTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rows = crt.load_records()
        cls.report = crt.verify_all()

    def test_complete_replay_and_accounting(self):
        sections = self.report["sections"]
        self.assertEqual(len(sections), len(self.rows))
        for kind in ("code", "data"):
            group = [s for s in sections if s["kind"] == kind]
            self.assertTrue(group)
            self.assertEqual(len(group), self.report["summary"][kind + "_sections"])
            self.assertEqual(sum(s["size"] for s in group), self.report[kind + "_bytes"])
        by_va = {s["va"]: s for s in sections}
        self.assertEqual(by_va[0x4483b0]["symbol"], "_qsort")
        self.assertIn((0, "_qsort"), by_va[0x4483b0]["functions"])
        self.assertEqual(by_va[0x448657]["size"], 101)
        self.assertNotIn(0x4486a4, by_va)
        self.assertEqual(by_va[0x4ac5f0]["kind"], "data")

    def test_existing_credit_excludes_entire_sections(self):
        prior = [{"va": "0x004486a4", "size": 1}, {"va": 0x4ac5f0, "size": 28}]
        result = crt.verify_all(prior)
        self.assertEqual(result["summary"]["excluded"], 2)
        self.assertEqual(result["code_bytes"], self.report["code_bytes"] - 101)
        self.assertEqual(result["data_bytes"], self.report["data_bytes"] - 28)

    def test_runtime_gaps_are_alignment_only(self):
        pe = crt.PEReader(crt.leaf.reference_image())
        cursor = 0x4472fe
        # DirectInput keyboard data and its import thunk follow the CRT.
        limit = 0x4557a0
        for section in self.report["sections"]:
            va = section["va"]
            if va < 0x4472fe or va >= 0x4567b0:
                continue
            self.assertLess(va, limit)
            self.assertEqual(section["kind"], "code")
            if cursor < va:
                self.assertLess(va - cursor, 16)
                self.assertEqual(pe.read(cursor, va - cursor, True), b"\xcc" * (va - cursor))
            cursor = va + section["size"]
        self.assertEqual(cursor, limit - 4)
        self.assertEqual(pe.read(cursor, 4, True), b"\xcc" * 4)

    def test_incomplete_or_duplicate_sections(self):
        row = next(r for r in self.rows if r["symbol"] == "_swap")
        for records in ([row, row], [dict(row, size=row["size"] - 1)],
                        [dict(row, symbol="_shortsort")], [dict(row, section=9999)],
                        [dict(row, bindings={"unused": 123})]):
            with self.assertRaises(ValueError):
                crt.verify_all(records=records)

    def test_external_relocations(self):
        rows = copy.deepcopy(self.rows)
        bindings = next(r["bindings"] for r in rows if r["symbol"] == "_qsort")
        del bindings["__errno"]
        with self.assertRaisesRegex(ValueError, "missing binding"):
            crt.verify_all(records=rows)
        bindings["__errno"] = 0x401000
        with self.assertRaises(ValueError):
            crt.verify_all(records=rows)

    def test_import_identity_is_independent_of_call_bytes(self):
        image = crt.PEReader(crt.leaf.reference_image()).data
        self.assertIn(b"RaiseException\0", image)
        changed = image.replace(b"RaiseException\0", b"RaiseExceptioX\0")
        with patch.object(crt.leaf, "reference_image", return_value=changed):
            with self.assertRaisesRegex(ValueError, "wrong import slot"):
                crt.verify_all()

    def test_malformed_records(self):
        for row in (None, {}, dict(self.rows[0], bindings=[]), dict(self.rows[0], size=True)):
            with self.assertRaisesRegex(ValueError, "invalid CRT record"):
                crt.verify_all(records=[row])

    def test_initializer_boundaries_and_load_config(self):
        rows = copy.deepcopy(self.rows)
        first = next(r for r in rows if r["symbol"] == "___xc_a")
        last = next(r for r in rows if r["symbol"] == "___xc_z")
        first["va"], last["va"] = last["va"], first["va"]
        with self.assertRaisesRegex(ValueError, "inconsistent external"):
            crt.verify_all(records=rows)
        config = next(r for r in rows if r["symbol"] == "__load_config_used")
        config["bindings"]["___safe_se_handler_count"] = 1
        with self.assertRaisesRegex(ValueError, "CRT mismatch"):
            crt.verify_all(records=[config])

    def test_moved_exception_table_breaks_local_relocation(self):
        rows = copy.deepcopy(self.rows)
        table = next(r for r in rows if crt.address(r["va"]) == 0x4ac5f0)
        table["va"] = 0x4ac600
        with self.assertRaisesRegex(ValueError, "CRT mismatch at 0x448657"):
            crt.verify_all(records=rows)

    def test_rtc_boundaries_need_their_callers(self):
        rows = [r for r in self.rows if r["member"].endswith("\\initsect.obj")]
        self.assertEqual(crt.verify_all(records=rows)["data_bytes"], 16)
        for start, stop in (("___rtc_iaa", "___rtc_izz"), ("___rtc_taa", "___rtc_tzz")):
            changed = copy.deepcopy(rows)
            first = next(r for r in changed if r["symbol"] == start)
            last = next(r for r in changed if r["symbol"] == stop)
            with self.assertRaisesRegex(ValueError, "unreferenced RTC boundary"):
                crt.verify_all(records=[first])
            first["va"], last["va"] = last["va"], first["va"]
            with self.assertRaisesRegex(ValueError, "CRT mismatch"):
                crt.verify_all(records=changed)

    def test_timezone_names_are_local_pointers(self):
        row = next(r for r in self.rows if r["symbol"] == "__timezone")
        self.assertEqual(row["bindings"], {})
        report = crt.verify_all(records=[row])
        self.assertEqual(report["data_bytes"], 152)
        self.assertEqual(report["summary"]["relocations"], 2)
        pe = crt.PEReader(crt.leaf.reference_image())
        va = crt.address(row["va"])
        # Swapping the pointers leaves both timezone strings intact.
        original = pe.read(va, row["size"])
        changed = original[:-8] + original[-4:] + original[-8:-4]
        with patch.object(crt.leaf, "reference_image", return_value=pe.data.replace(original, changed)):
            with self.assertRaisesRegex(ValueError, "CRT mismatch"):
                crt.verify_all(records=[row])

    def test_writable_initializer_cannot_match_read_only_bytes(self):
        # This unlinked initializer also occurs in the PE's read-only data.
        row = dict(va=0x49e2a8, member=r"build\intel\mt_obj\rmtmp.obj",
                   symbol="__tmpoff", name=".data", section=4, size=8, bindings={})
        with self.assertRaisesRegex(ValueError, "wrong CRT section permissions"):
            crt.verify_all(records=[row])

    def test_identical_private_pointers_follow_member_order(self):
        rows = copy.deepcopy(self.rows)
        pointers = [r for r in rows if r["symbol"] == "__bad_alloc_Message" and r["size"] == 4]
        self.assertEqual(len(pointers), 4)
        # new.obj's copy is already constrained by operator new. These two
        # private copies are retained even though no code reads them.
        first = next(r for r in pointers if r["member"].endswith("\\typinfo.obj"))
        second = next(r for r in pointers if r["member"].endswith("\\typname.obj"))
        first["va"], second["va"] = second["va"], first["va"]
        with self.assertRaisesRegex(ValueError, "out of order CRT contribution"):
            crt.verify_all(records=rows)

    def test_initialized_data_gaps_are_alignment_only(self):
        pe = crt.PEReader(crt.leaf.reference_image())
        cursor = 0x4b0e24
        # Some VC8 assembler members contribute empty 16-aligned .data.
        for row in sorted(self.rows, key=lambda r: crt.address(r["va"])):
            if row["name"] != ".data":
                continue
            va = crt.address(row["va"])
            if cursor < va:
                self.assertLess(va - cursor, 16)
                self.assertIn(va, ((cursor + 7) & -8, (cursor + 15) & -16))
                self.assertEqual(pe.read(cursor, va - cursor), bytes(va - cursor))
            cursor = va + row["size"]
        self.assertEqual(cursor, 0x4b2134)

    def test_alignment_and_associative_parent(self):
        table = next(r for r in self.rows if crt.address(r["va"]) == 0x4ac5f0)
        with self.assertRaisesRegex(ValueError, "misaligned CRT section"):
            crt.verify_all(records=[dict(table, va=0x4ac5f1)])
        with self.assertRaisesRegex(ValueError, "missing associative parent"):
            crt.verify_all(records=[table])

    def test_interior_symbol_preserves_leading_data(self):
        rows = copy.deepcopy(self.rows)
        table = next(r for r in rows if r["symbol"] == "??_7bad_alloc@std@@6B@")
        self.assertEqual(table["symbol_offset"], 4)
        del table["symbol_offset"]
        with self.assertRaisesRegex(ValueError, "missing section symbol"):
            crt.verify_all(records=rows)

    def test_single_byte_entry_is_constrained_by_fpinit(self):
        rows = copy.deepcopy(self.rows)
        clear = next(r for r in rows if r["symbol"] == "__fpclear")
        pe = crt.PEReader(crt.leaf.reference_image())
        self.assertEqual(clear["size"], 1)
        self.assertEqual(pe.read(crt.address(clear["va"]), 1, True),
                         pe.read(0x401056, 1, True))
        clear["va"] = 0x401056
        with self.assertRaisesRegex(ValueError, "CRT mismatch at 0x4895c8"):
            crt.verify_all(records=rows)

    def test_identical_copy_sections_are_constrained_by_callers(self):
        rows = copy.deepcopy(self.rows)
        copy_row = next(r for r in rows if r["symbol"] == "_memcpy")
        move_row = next(r for r in rows if r["symbol"] == "_memmove")
        copy_row["va"], move_row["va"] = move_row["va"], copy_row["va"]
        with self.assertRaisesRegex(ValueError, "inconsistent external"):
            crt.verify_all(records=rows)

    def test_archive_identity_and_member_bounds(self):
        with patch.object(crt, "LIBRARY_SHA256", "0" * 64):
            with self.assertRaisesRegex(ValueError, "unexpected libcmt"):
                crt.verify_all()
        with self.assertRaisesRegex(ValueError, "truncated library member"):
            crt.archive_members(crt.LIBRARY.read_bytes()[:128])


if __name__ == "__main__":
    unittest.main()
