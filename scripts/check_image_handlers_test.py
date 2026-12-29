"""Mutation tests for the independent JPEG .text$x proof."""

import struct
import unittest
from unittest.mock import patch

import check_image_handlers as image
import check_matches
from eh.coff import parse
from eh.funcinfo import PEReader
import match_leaf as leaf


def _raw_offset(section):
    return 20 + 40 * (section - 1) + 20


def _change(raw, offset, fmt="B", value=None):
    data = bytearray(raw)
    struct.pack_into("<" + fmt, data, offset, raw[offset] ^ 1 if value is None else value)
    return bytes(data)


class ImageHandlerTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        manifest = check_matches.submissions()
        cls.rows = {k: manifest[k] for k in (0x4256c0, 0x428c40, 0x431cc0, 0x432030)}
        cls.objects = {}
        errors = check_matches.verify(cls.rows, objects=cls.objects)
        if errors:
            raise AssertionError(errors)
        cls.raw = cls.objects[image.SOURCE]
        cls.coff = parse(cls.raw)
        cls.symbols, = struct.unpack_from("<I", cls.raw, 8)
        cls.pe = PEReader(leaf.reference_image())
        cls.report = image.verify(cls.rows, cls.objects, cls.pe)

    def check(self, raw):
        return image.verify(self.rows, self.objects | {image.SOURCE: raw}, self.pe)

    def test_code_coverage_excludes_parent_metadata_and_existing_pairs(self):
        sections = image.code_sections(self.rows, self.objects, list(self.rows.values()))
        self.assertEqual([(s["va"], s["size"]) for s in sections],
                         [(0x479a90, 40), (0x479b10, 54)])
        self.assertTrue(all(s["kind"] == ".text$x" for s in sections))
        self.assertEqual(image.code_sections(self.rows, self.objects, sections), [])
        self.assertEqual(image.code_sections(self.rows, self.objects, sections[:1]), sections[1:])
        for claim in (dict(va=0x479a90, size=40), dict(va=0x479a91, size=39, kind=".text$x")):
            with self.assertRaisesRegex(ValueError, "Overlapping"):
                image.code_sections(self.rows, self.objects, [claim])

    def test_whole_code_and_actual_catch_labels(self):
        self.assertEqual(self.report, image.verify(self.rows, self.objects.__getitem__))
        self.assertEqual(set(self.report), {0x431b70, 0x431e50})
        for va, start, size, catch in ((0x431b70, 0x479a90, 40, 0x431ca9),
                                        (0x431e50, 0x479b10, 54, 0x431f98)):
            proof = self.report[va]
            self.assertEqual((proof["code_va"], proof["code_size"]), (start, size))
            self.assertEqual(proof["catch_retail"], catch)
            self.assertEqual(self.pe.read(proof["catch_site"], 4), struct.pack("<I", catch))
            label = self.coff.symbol("__catch$" + proof["owner"] + "$0")
            self.assertEqual(proof["catch_rebuilt"], va + label.value)
            # A different inline label can change the diagnostic, never the
            # independently verified cleanup or the retail catch address.
            raw = _change(self.raw, self.symbols + 18 * label.index + 8, "I", label.value + 1)
            self.assertEqual(self.check(raw)[va], proof | {"catch_rebuilt": va + label.value + 1})

    def test_caller_and_both_destructor_copies_must_replay(self):
        for va, row in self.rows.items():
            sources = {row["source"]}
            if row["symbol"] == image.DESTRUCTOR:
                sources.add(image.SOURCE)
            for source in sources:
                raw = self.objects[source]
                owner = parse(raw).symbol(row["symbol"])
                start, = struct.unpack_from("<I", raw, _raw_offset(owner.section))
                with self.subTest(va=hex(va), source=source), self.assertRaises(ValueError):
                    image.verify(self.rows, self.objects | {source: _change(raw, start)})
        for va in (0x431cc0, 0x432030, 0x4256c0):
            with self.subTest(missing=hex(va)), self.assertRaises(ValueError):
                image.verify({k: r for k, r in self.rows.items() if k != va}, self.objects)

    def test_prologue_cleanup_and_final_branch(self):
        for va, result in self.report.items():
            name = result["owner"]
            primary = self.coff.symbol(name)
            handler = self.coff.symbol("__ehhandler$" + name)
            code = self.coff.sections[handler.section]
            parent, = struct.unpack_from("<I", self.raw, _raw_offset(primary.section))
            body, relocs = struct.unpack_from("<II", self.raw, _raw_offset(handler.section))
            offsets = [parent, body, body + handler.value + 1, body + code.size - 1]
            offsets += [relocs + 10 * i + 8 for i in range(len(code.relocations))]
            for offset in offsets:
                with self.subTest(va=hex(va), offset=offset), self.assertRaises(ValueError):
                    self.check(_change(self.raw, offset))

    def test_wrong_association_and_missing_registration(self):
        sxdata, = [s for s in self.coff.sections.values() if s.name == ".sxdata"]
        start, = struct.unpack_from("<I", self.raw, _raw_offset(sxdata.index))
        for result in self.report.values():
            name = result["owner"]
            handler = self.coff.symbol("__ehhandler$" + name)
            info = self.coff.symbol("__ehfuncinfo$" + name)
            label = self.coff.symbol("__catch$" + name + "$0")
            pos = sxdata.data.index(struct.pack("<I", handler.index))
            with self.assertRaises(ValueError):
                self.check(_change(self.raw, start + pos, "I", self.coff.symbol(name).index))
            for sym in (handler, info, label):
                with self.subTest(symbol=sym.name), self.assertRaises(ValueError):
                    self.check(_change(self.raw, self.symbols + 18 * sym.index + 12, "H", sxdata.index))

    def test_handler_and_prologue_need_independent_runtime_targets(self):
        trusted = image.eh.verified_bindings()
        for symbol, address in trusted.items():
            changed = trusted | {symbol: address + 1}
            with self.subTest(symbol=symbol), patch.object(image.eh, "verified_bindings", return_value=changed):
                with self.assertRaises(ValueError):
                    self.check(self.raw)

    def test_even_an_identical_duplicate_funcinfo_is_ambiguous(self):
        infos = list(image.iter_func_infos(self.pe))
        with patch.object(image, "iter_func_infos", return_value=infos * 2), self.assertRaises(ValueError):
            self.check(self.raw)


if __name__ == "__main__":
    unittest.main()
