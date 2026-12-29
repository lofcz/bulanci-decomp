"""Verify VC8 registration sites independently of address order and code credit."""

from collections import defaultdict
from pathlib import Path, PureWindowsPath
import unittest
from unittest.mock import patch

import check_linked_handlers as linked
import check_matches
from eh import bmp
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

    def test_bmp_marker_reviews_the_retail_method_when_the_frame_differs(self):
        va = 0x432440
        obj = self.objects["CDSBmpImage.obj"]
        body, = check_matches.source_bodies(leaf.ROOT / bmp.SOURCE)[va]
        body += " __asm { lodsw }"
        with patch.object(check_matches, "source_bodies", return_value={va: [body]}), patch.object(
                check_matches, "review_body", wraps=check_matches.review_body) as review:
            self.assertEqual(linked.marker_address(obj, bmp.SOURCE, bmp.SAVE), va)
        review.assert_called_once_with(bmp.SOURCE, va, image_ranges.reviewed()[va][0] - va, body)
        with patch.object(check_matches, "source_bodies", return_value={va: [body + " _emit 0x90"]}), \
                self.assertRaises(ValueError):
            linked.marker_address(obj, bmp.SOURCE, bmp.SAVE)

    def test_submitted_image_owners_replace_only_their_own_fallback(self):
        image_vas = {va for _, _, va in image_ranges.HANDLERS}
        rows = {k: v for k, v in self.rows.items() if k not in image_vas}

        def fallback(entries):
            return dict(linked._image_parents(self.reference, self.listed, entries, self.objects))

        remaining = fallback(rows)
        self.assertTrue({0x431b70, 0x431e50} <= self.rows.keys())
        for va in sorted(image_vas & self.rows.keys()):
            row = self.rows[va]
            name = row["symbol"]
            handler = linked.PREFIX + name
            address = remaining.pop(name)
            self.assertEqual(row["bindings"][handler], address)
            obj = self.objects[Path(row["source"]).with_suffix(".obj").name]
            linked._prologue(self.reference, obj, name, va, address, None)
            rows[va] = row
            self.assertEqual(fallback(rows), remaining)
            for change in (dict(symbol=name + "X"), dict(source="src/bulanci/GameEntities.cpp"),
                           dict(size=row["size"] - 1), dict(bindings={handler: address + 1})):
                with self.subTest(va=hex(va), change=change), self.assertRaises(ValueError):
                    fallback(rows | {va: row | change})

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
