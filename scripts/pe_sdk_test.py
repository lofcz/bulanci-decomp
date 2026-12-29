"""Static checks for the fixed image's SDK contributions."""
import json
from pathlib import Path
import struct
import unittest
from unittest.mock import patch

import match_leaf
import pe_sdk
import verify_crt
import verify_sdk
from eh.funcinfo import PEReader


class SDKLinkTest(unittest.TestCase):
    def test_only_sdk_inputs(self):
        inputs = {pe_sdk.IMPORTS}
        for name in pe_sdk.HASHES:
            root = pe_sdk.PLATFORM if name.endswith(".Lib") else pe_sdk.SDK
            inputs.add(root / name)
        seen = set()
        open_file = Path.open

        def checked_open(path, *args, **kwargs):
            self.assertIn(path, inputs)
            seen.add(path)
            return open_file(path, *args, **kwargs)

        with patch.object(Path, "open", checked_open), patch.object(
                match_leaf, "reference_image", side_effect=AssertionError("reference read")):
            spans = list(pe_sdk.contributions())
        self.assertEqual(inputs, seen)
        self.assertEqual(len(spans), 20)
        self.assertEqual(sum(len(data) for _, data, _ in spans), 7862)

    def test_every_span_matches_and_is_disjoint(self):
        spans = list(pe_sdk.contributions())
        pe = PEReader(match_leaf.reference_image())
        sections = verify_sdk.verify_all(verify_crt.load_records())["sections"]
        self.assertEqual([(va, len(data), name) for va, data, name in spans],
                         [(s["va"], s["size"], s["symbol"]) for s in sections])
        end = 0
        for (va, data, name), section in zip(spans, sections):
            with self.subTest(symbol=name):
                self.assertIsInstance(data, bytes)
                self.assertGreaterEqual(va, end)
                end = va + len(data)
                code = section["kind"] == "thunk" or name == "_c_rgodfDIKeyboard"
                self.assertEqual(data, pe.read(va, len(data), code))

    def test_slot_order_drives_thunk_and_lookup_table(self):
        layout = [json.loads(row) for row in pe_sdk.IMPORTS.read_text().splitlines()]
        by_name = {row["symbol"]: row for row in layout}
        unwind, error = by_name["_RtlUnwind@16"], by_name["_GetLastError@0"]
        tables = pe_sdk.import_tables(layout)
        unwind["slot"], error["slot"] = error["slot"], unwind["slot"]
        with patch.object(pe_sdk, "IMPORTS") as imports:
            imports.read_text.return_value = "\n".join(map(json.dumps, layout))
            spans = {va: data for va, data, _ in pe_sdk.contributions()}
        new_slot = tables.symbols[error["symbol"]]["slot"]
        self.assertEqual(spans[0x473f32], struct.pack("<BBI", 0xff, 0x25, new_slot))
        old_offset = tables.symbols[unwind["symbol"]]["slot"] - pe_sdk.IAT_VA
        new_offset = new_slot - pe_sdk.IAT_VA
        hint_rva = tables.iat[old_offset:old_offset + 4]
        self.assertEqual(spans[pe_sdk.IAT_VA][new_offset:new_offset + 4], hint_rva)
        lookup = tables.descriptor_size + new_offset
        self.assertEqual(spans[pe_sdk.DIRECTORY_VA][lookup:lookup + 4], hint_rva)

    def test_missing_import_cannot_leave_a_dangling_thunk(self):
        layout = pe_sdk.IMPORTS.read_text().splitlines()
        with patch.object(pe_sdk, "IMPORTS") as imports:
            imports.read_text.return_value = "\n".join(
                line for line in layout if json.loads(line)["lib"] != "ddraw.lib")
            with self.assertRaisesRegex(ValueError, "missing SDK thunk import _DirectDrawCreate"):
                list(pe_sdk.contributions())


if __name__ == "__main__":
    unittest.main()
