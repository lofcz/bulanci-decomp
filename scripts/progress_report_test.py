"""Check release reporting, including negative cases for the upload gate."""
from contextlib import redirect_stdout
from io import StringIO
import json
import unittest

from eh.coff import parse
from eh.funcinfo import PEReader
import match_leaf
import oracle
import pe_link
import progress_report as progress


class ReportTest(unittest.TestCase):
    def setUp(self):
        self.report = json.loads(progress.OUTPUT.read_text(encoding="utf-8"))

    def test_default_oracle_unit_is_in_the_release(self):
        output = StringIO()
        with redirect_stdout(output):
            status = oracle.main(["--score"])
        score = json.loads(output.getvalue())
        self.assertEqual(status, 0, score)
        self.assertTrue(score["matched"], score)
        self.assertGreater(score["total_bytes"], 0)
        self.assertEqual(score["exact_bytes"], score["total_bytes"])

    def test_release(self):
        progress.validate(self.report)
        # Reporting counts real COFF symbols. The generated unwind labels
        # remain in .text even when Objdiff hides them from its function list.
        text = sum(int(s["size"]) for unit in self.report["units"]
                   for s in unit["sections"] if s["name"] == ".text")
        self.assertEqual(text, 479764)
        self.assertEqual(text - int(self.report["measures"]["total_code"]), 11892)

    def test_changed_address_or_size_fails_even_with_a_perfect_percentage(self):
        fn = self.report["units"][0]["functions"][0]
        fn["metadata"]["virtual_address"] = str(int(fn["metadata"]["virtual_address"]) + 1)
        with self.assertRaisesRegex(ValueError, "source ledger"):
            progress.validate(self.report)

    def test_incomplete_or_inconsistent_reporting_fails(self):
        for field in ("matched_code", "matched_data", "matched_functions", "complete_units"):
            with self.subTest(field=field):
                counts = self.report["measures"]
                old = counts[field]
                counts[field] = 0
                with self.assertRaisesRegex(ValueError, field):
                    progress.validate(self.report)
                counts[field] = old
        self.report["categories"][0]["measures"]["matched_functions"] = 0
        with self.assertRaisesRegex(ValueError, "Game code"):
            progress.validate(self.report)

    def test_projection_reads_each_image_independently(self):
        reference = match_leaf.reference_image()
        changed = bytearray(reference)
        changed[0x1002] ^= 1
        spans = [progress.Span(0x401000, 24, "TestFunction", ".text", 0x401000)]
        left, right = [parse(progress.coff(spans, PEReader(image))) for image in (reference, changed)]
        self.assertEqual(left.sections[1].data, reference[0x1000:0x1018])
        self.assertEqual(right.sections[1].data, changed[0x1000:0x1018])
        self.assertNotEqual(left.sections[1].data, right.sections[1].data)

    def test_keyboard_table_is_data_and_import_jump_is_code(self):
        table = pe_link.Contribution(0x4557a0, bytes(4096), "sdk", "_c_rgodfDIKeyboard")
        jump = pe_link.Contribution(0x4567a0, bytes(6), "sdk", "_DirectInputCreateW@16")
        self.assertEqual(next(progress.split(table, {})).section, ".rdata")
        self.assertEqual(next(progress.split(jump, {})).section, ".text")

    def test_data_only_units_have_comparable_symbols(self):
        image = PEReader(match_leaf.reference_image())
        spans = [progress.Span(va, size, name, section, va) for va, size, name, section in (
            (0x4af9b0, 4, "empty", ".data"),
            (0x4af9b4, 4, "lineBreak", ".data"),
            (0x483bfc, 6, "crlf", ".rdata"))]
        obj = parse(progress.coff(spans, image))
        for span in spans:
            sym = obj.symbol(span.symbol)
            sec = obj.sections[sym.section]
            self.assertEqual((sec.name, sym.type), (span.section, 0))
            self.assertEqual(sec.data[sym.value:sym.value + span.size], image(span.va, span.size))

    def test_coff_prefix_and_entry_are_distinct(self):
        block = pe_link.Contribution(0x44ea50, bytes(206), "crt", "strchr.obj _strchr")
        span, = progress.split(block, {block.va: [(16, "_strchr")]})
        self.assertEqual((span.va, span.entry, span.size), (block.va, 0x44ea60, 206))


if __name__ == "__main__":
    unittest.main()
