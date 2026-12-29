"""Run with python scripts/verify_sdk_test.py."""
import json
import unittest
from unittest.mock import patch

import verify_sdk as sdk


class SDKTest(unittest.TestCase):
    def test_complete_replay(self):
        report = sdk.verify_all()
        self.assertEqual(report["data_bytes"], 4328)
        self.assertEqual(report["thunk_bytes"], 18)
        self.assertEqual(report["summary"], {"relocations": 257, "excluded": 0})
        by_name = {s["symbol"]: s for s in report["sections"]}
        self.assertEqual(by_name["_GUID_NULL"]["library"], "Uuid.Lib")
        self.assertEqual(by_name["_GUID_NULL"]["size"], 16)
        self.assertEqual(by_name["_c_rgodfDIKeyboard"]["kind"], "data")
        self.assertEqual(by_name["_c_rgodfDIKeyboard"]["relocations"], 256)
        self.assertEqual(by_name[sdk.CREATE]["slot"], 0x47f020)
        self.assertEqual(by_name["_IID_IDirectPlay4A"]["section"], 262)
        self.assertEqual(report["import_bytes"], 3516)
        self.assertEqual(len(report["imports"]), 125)
        self.assertIn(dict(library="WinMM.Lib", member="WINMM.dll",
                           symbol="__imp__timeGetTime@0", slot=0x47f1fc), report["imports"])
        self.assertNotIn(0x43cceb, {r["va"] for r in report["sections"]})

    def test_overlapping_credit(self):
        result = sdk.verify_all([{"va": "0x0045679f", "size": 2}])
        self.assertEqual(result["summary"]["excluded"], 2)
        self.assertEqual(result["data_bytes"], 232)
        self.assertEqual(result["thunk_bytes"], 12)

    def test_import_metadata_is_counted_once(self):
        complete = sdk.verify_all()
        second = sdk.verify_all(complete["sections"])
        self.assertEqual(second["sections"], [])
        self.assertEqual(second["import_bytes"], 0)
        iat = sdk.verify_all([dict(va=0x47f1fc, size=4)])
        self.assertEqual(iat["import_bytes"], complete["import_bytes"] - 532)
        self.assertEqual(iat["summary"]["excluded"], 1)

    def test_independent_pe_mutations(self):
        pe = sdk.PEReader(sdk.leaf.reference_image())
        for va, error in ((0x49efd8, "_GUID_NULL"), (0x43aaea, "GUID_NULL reference"),
                          (0x43ab29, "GUID_NULL reference"),
                          (0x486cf0, "_DPAID_INet"), (0x486d60, "_IID_IDirectPlay4A"),
                          (0x42e772, "wrong WinMM call"), (0x42e790, "wrong WinMM call"),
                          (0x486d70, "_GUID_SysKeyboard"), (0x486d80, "_GUID_Key"),
                          (0x456790, "_c_rgodfDIKeyboard"), (0x48af68, "_c_dfDIKeyboard"),
                          (0x4567a0, "indirect"), (0x4567a2, "wrong SDK"),
                          (0x473f34, "wrong SDK"), (0x473f38, "indirect"),
                          (0x47f030, "address table"), (0x4acb24, "import directory"),
                          (0x4acedc, "import directory"), (0x486cd0, "_IID_IDirectSound")):
            with self.subTest(va=hex(va)):
                image = bytearray(pe.data)
                start, _, ptr, _ = next(s for s in pe.sections if s[0] <= va < s[1])
                image[ptr + va - start] ^= 1
                with patch.object(sdk.leaf, "reference_image", return_value=image):
                    with self.assertRaisesRegex(ValueError, error):
                        sdk.verify_all()

    def test_archive_identity_and_duplicate_import(self):
        with patch.dict(sdk.HASHES, {"dxguid.lib": "0" * 64}):
            with self.assertRaisesRegex(ValueError, "unexpected dxguid"):
                sdk.verify_all()
        layout = [json.loads(line) for line in sdk.IMPORTS.read_text().splitlines()]
        pe = sdk.PEReader(sdk.leaf.reference_image())
        layout[1]["slot"] = layout[0]["slot"]
        with self.assertRaisesRegex(ValueError, "duplicate SDK import"):
            sdk.verify_imports(pe, layout)

    def test_import_indexes_and_provider(self):
        raw = sdk.archive("dinput.lib")
        symbols = sdk.indexed_symbols(raw)
        symbols[b"__imp_" + sdk.CREATE.encode()] += 1
        with self.assertRaisesRegex(ValueError, "ambiguous SDK import"):
            sdk.code_import(raw, symbols, sdk.CREATE)
        changed = bytearray(raw)
        changed[75] ^= 1
        with self.assertRaisesRegex(ValueError, "inconsistent SDK linker indexes"):
            sdk.indexed_symbols(bytes(changed))


if __name__ == "__main__":
    unittest.main()
