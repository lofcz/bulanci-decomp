"""Run with python scripts/verify_sdk_test.py."""
import unittest
from unittest.mock import patch

import verify_sdk as sdk


class SDKTest(unittest.TestCase):
    def test_complete_replay(self):
        report = sdk.verify_all()
        self.assertEqual(report["data_bytes"], 4280)
        self.assertEqual(report["thunk_bytes"], 6)
        self.assertEqual(report["summary"], {"relocations": 257, "excluded": 0})
        by_name = {s["symbol"]: s for s in report["sections"]}
        self.assertEqual(by_name["_c_rgodfDIKeyboard"]["kind"], "data")
        self.assertEqual(by_name["_c_rgodfDIKeyboard"]["relocations"], 256)
        self.assertEqual(by_name[sdk.CREATE]["slot"], 0x47f020)
        self.assertEqual(by_name["_IID_IDirectPlay4A"]["section"], 262)
        self.assertEqual(report["imports"], [dict(library="WinMM.Lib", member="WINMM.dll",
                                                  symbol="__imp__timeGetTime@0", slot=0x47f1fc)])

    def test_overlapping_credit(self):
        result = sdk.verify_all([{"va": "0x0045679f", "size": 2}])
        self.assertEqual(result["summary"]["excluded"], 2)
        self.assertEqual(result["data_bytes"], 184)
        self.assertEqual(result["thunk_bytes"], 0)

    def test_independent_pe_mutations(self):
        pe = sdk.PEReader(sdk.leaf.reference_image())
        for va, error in ((0x486cf0, "_DPAID_INet"), (0x486d60, "_IID_IDirectPlay4A"),
                          (0x42e772, "wrong WinMM call"), (0x42e790, "wrong WinMM call"),
                          (0x486d70, "_GUID_SysKeyboard"), (0x486d80, "_GUID_Key"),
                          (0x456790, "_c_rgodfDIKeyboard"), (0x48af68, "_c_dfDIKeyboard"),
                          (0x4567a0, "indirect"), (0x4567a2, "wrong DirectInput")):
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
        members = sdk.library("dinput.lib")
        with self.assertRaisesRegex(ValueError, "ambiguous SDK import"):
            sdk.verify_thunk(sdk.PEReader(sdk.leaf.reference_image()), members * 2)


if __name__ == "__main__":
    unittest.main()
