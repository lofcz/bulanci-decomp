"""CodeView source marker checks. Run PYTHONPATH=scripts python -m unittest eh.lines_test."""

import struct
import unittest
from unittest.mock import patch

import check_matches
from eh.coff import parse
from eh.lines import _records, _subsections, marker_address


class MarkerTest(unittest.TestCase):
    source = "src/bulanci/GameEntities.cpp"
    name = "?OnFrameMarker@CWeapon@@UAEXPAVIDSImage@@G@Z"
    other = "?CreateObject@CBitmap@@SAPAXXZ"

    @classmethod
    def setUpClass(cls):
        rows = {k: r for k, r in check_matches.submissions().items() if r["source"] == cls.source}
        objects = {}
        errors = check_matches.verify(rows, jobs=1, objects=objects)
        if errors:
            raise AssertionError(errors)
        cls.raw = objects[cls.source]

    def setUp(self):
        self.coff = parse(self.raw)
        self.owner = self.coff.symbol(self.name)
        self.handler = self.coff.symbol("__ehhandler$" + self.name)
        debug = [s for s in self.coff.sections.values() if s.name == ".debug$S"]
        self.module, = [s for s in debug if not s.comdat]
        self.local, = [s for s in debug if s.associative == self.owner.section]
        chunks = _subsections(self.local)
        records = _records(chunks)
        (self.frame, _), = chunks[0xF5]
        (self.lines, self.block), = chunks[0xF2]
        (self.proc, _), = records[0x1110]
        (self.fp, _), = records[0x1012]
        self.label, = [i for i, r in records[0x1105] if r[11:-1] == self.handler.name.encode()]

    def reject(self, section, offset, *, relocation=None, mask=1):
        raw = bytearray(self.raw)
        data, rel = struct.unpack_from("<II", raw, 20 + 40 * (section.index - 1) + 20)
        if relocation is None:
            raw[data + offset] ^= mask
        else:
            index, = [i for i, r in enumerate(section.relocations) if r.offset == offset]
            struct.pack_into("<I", raw, rel + 10 * index + 4, relocation.index)
        obj = parse(raw)
        with self.assertRaises(ValueError):
            marker_address(obj, self.source, self.name)

    def test_distinct_owners_and_wrong_source(self):
        self.assertEqual(marker_address(self.coff, self.source, self.name), 0x4212B0)
        self.assertEqual(marker_address(self.coff, self.source, self.other), 0x41A780)
        with self.assertRaises(ValueError):
            marker_address(self.coff, "src/bulanci/CWeapon.cpp", self.name)
        self.local.associative = self.coff.symbol(self.other).section
        with self.assertRaises(ValueError):
            marker_address(self.coff, self.source, self.name)

    def test_review_uses_whole_codeview_extent_and_rejects_unreviewed_x86(self):
        with patch.object(check_matches, "review_body", wraps=check_matches.review_body) as review:
            va = marker_address(self.coff, self.source, self.name)
        self.assertEqual(review.call_args.args[:3],
                         (self.source, va, self.coff.sections[self.owner.section].size))
        body = review.call_args.args[3]
        for invalid in ("__asm { lodsb }", "_emit 0x90", "volatile int x"):
            with self.subTest(invalid=invalid), patch.object(
                    check_matches, "source_bodies", return_value={va: [body + invalid]}), self.assertRaises(ValueError):
                marker_address(self.coff, self.source, self.name)

    def test_file_identity(self):
        chunks = _subsections(self.module)
        (sums, data), = chunks[0xF4]
        (strings, _), = chunks[0xF3]
        file, = struct.unpack_from("<I", self.block, 12)
        path, = struct.unpack_from("<I", data, file)
        for offset in (sums + file, sums + file + 5, sums + file + 6, strings + path):
            with self.subTest(offset=offset):
                self.reject(self.module, offset)

    def test_inconsistent_debug_records(self):
        self.reject(self.local, self.fp + 26, mask=0x10)
        for offset in (
            0, self.proc + 16, self.proc + 39, self.label + 11,
            self.frame + 8, self.lines + 8, self.lines + 12, self.lines + 16,
            self.lines + 24, self.lines + 29, self.lines + len(self.block) - 3,
        ):
            with self.subTest(offset=offset):
                self.reject(self.local, offset)

    def test_debug_addresses_require_both_relocations_and_no_addends(self):
        for offset in (
            self.frame, self.proc + 32, self.proc + 36, self.lines, self.lines + 4,
            self.fp + 20, self.fp + 24, self.label + 4, self.label + 8,
        ):
            with self.subTest(offset=offset):
                self.reject(self.local, offset)
                self.reject(self.local, offset, relocation=self.coff.symbol(self.other))
        self.local.relocations.append(self.local.relocations[0])
        with self.assertRaises(ValueError):
            marker_address(self.coff, self.source, self.name)
