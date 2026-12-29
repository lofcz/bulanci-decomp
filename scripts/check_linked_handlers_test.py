"""Verify VC8 registration sites independently of address order and code credit."""

from collections import defaultdict
from pathlib import Path, PureWindowsPath
import unittest

import check_linked_handlers as linked
import check_matches
from eh.coff import parse
from eh.funcinfo import PEReader
from eh.handlers import read_handlers
import image_ranges
import match_leaf as leaf
import verify_crt


class LinkedHandlersTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.reference = PEReader(leaf.reference_image())
        cls.listed = set(read_handlers(cls.reference))
        cls.rows = check_matches.submissions()
        sources = {"CDSJpegImage", "CDSBmpImage"}
        selected = {va: r for va, r in cls.rows.items()
                    if va in (0x4212b0, 0x41d2e0) or Path(r["source"]).stem in sources}
        objects = {}
        errors = check_matches.verify(selected, objects=objects)
        if errors:
            raise AssertionError(errors)
        cls.objects = {Path(p).with_suffix(".obj").name: parse(blob) for p, blob in objects.items()}

    def changed(self, va):
        start, _, raw, _ = self.reference.sections[0]
        data = bytearray(self.reference.data)
        data[raw + va - start] ^= 1
        return PEReader(data)

    def test_handler_push_and_preceding_stack_probe(self):
        for va in (0x4212b0, 0x41d2e0):
            row = self.rows[va]
            obj = self.objects[Path(row["source"]).with_suffix(".obj").name]
            name, bindings = row["symbol"], row["bindings"]
            handler = linked.PREFIX + name
            section = obj.sections[obj.symbol(name).section]
            args = obj, name, va, bindings[handler], bindings.get("__chkstk")
            linked._prologue(self.reference, *args)
            for ref in section.relocations:
                if ref.symbol.name in (handler, "__chkstk"):
                    with self.subTest(name=name, site=ref.offset), self.assertRaisesRegex(ValueError, "prologue"):
                        linked._prologue(self.changed(va + ref.offset), *args)

    def test_unmatched_images_use_the_retail_frame(self):
        images = {va for _, _, va in image_ranges.HANDLERS}
        rows = {k: v for k, v in self.rows.items() if k not in images}

        def parents(pe):
            return dict(linked._image_parents(pe, self.listed, rows, self.objects))

        self.assertEqual(len(parents(self.reference)), len(image_ranges.HANDLERS))
        for _, _, va in image_ranges.HANDLERS:
            with self.subTest(va=hex(va)), self.assertRaisesRegex(ValueError, "retail image prologue"):
                parents(self.changed(va + 4))

    def test_crt_interior_and_cross_member_registrations(self):
        members = verify_crt.archive_members(verify_crt.LIBRARY.read_bytes())
        units, scoped = {}, defaultdict(dict)
        for row in verify_crt.load_records():
            member = row["member"]
            if member not in units:
                units[member] = parse(members[member])
            section = units[member].sections[row["section"]]
            for sym in section.symbols:
                if sym.type == 32:
                    scoped[PureWindowsPath(member).name][sym.name] = verify_crt.address(row["va"]) + sym.value
        args = self.reference, self.listed
        pairs = linked._crt(*args, self.reference, scoped)
        self.assertEqual(len(pairs), 6)
        self.assertIn(("exsup4.obj", "__unwind_handler4"), pairs)
        self.assertIn(("chandler4.obj", "__except_handler4"), pairs)
        for offset in (0, 1):
            with self.subTest(offset=offset), self.assertRaisesRegex(ValueError, "Wrong CRT handler installation"):
                linked._crt(*args, self.changed(scoped["sehprolg4.obj"]["__SEH_prolog4"] + offset), scoped)

    def test_reordering_allowed_but_no_merging_or_substitution(self):
        self.assertEqual(linked._registrations([(1, 4), (2, 3)], {1, 2}, {3, 4}), 2)
        with self.assertRaisesRegex(ValueError, "Merged linked"):
            linked._registrations([(1, 4), (2, 4)], {1, 2}, {4})
        with self.assertRaisesRegex(ValueError, "unexpected linked"):
            linked._registrations([(1, 4), (2, 3)], {1, 2}, {4, 5})


if __name__ == "__main__":
    unittest.main()
