import json
from pathlib import Path
import struct
import tempfile
import unittest

import bulanci_unpack as unpack


class AudioBankTest(unittest.TestCase):
    def index(self, raw):
        with tempfile.TemporaryDirectory() as work:
            path = Path(work) / "samples"
            meta = unpack._save_audio_bank_index(raw, path)
            saved = json.loads((path.parent / meta["friendlyFile"]).read_text())
            self.assertEqual(saved, meta["audioBank"])
            return saved

    def test_skip_precedes_first_sample(self):
        bank = self.index(struct.pack("<6I", 43, 14, 3, 10, 0, 6))
        self.assertEqual(bank["skipBytes"], 14)
        self.assertEqual([s["offsetInBank"] for s in bank["samples"]], [14, 24, 24])
        self.assertEqual(bank["totalBankBytes"], 30)

    def test_all_shipped_samples_cover_their_source(self):
        game = Path(__file__).resolve().parents[2] / "orig/bulanci.exe"
        if not game.is_file():
            self.skipTest("requires the reference executable")
        image = game.read_bytes()
        pack, _ = unpack.decompress_container(image, unpack.find_pe_overlay_start(image))
        entries, start, _ = unpack.parse_eap_bundle(pack)
        data = memoryview(pack)[start:]
        resources = {entry.id: entry for entry in entries}
        banks = [entry for entry in entries if entry.class_id == unpack.CLASS_AUDIO_BANK_INDEX]
        self.assertTrue(banks)
        for entry in banks:
            with self.subTest(resource=entry.id):
                bank = self.index(unpack._slice_resource(entry, data))
                source = resources[bank["bankResourceID"]]
                self.assertEqual(source.class_id, unpack.CLASS_AUDIO_BANK)
                size, _, _, rate = struct.unpack_from("<IHHI", data, source.position + 4)
                self.assertEqual(rate, 22050)
                self.assertEqual(source.size, size + 12)
                cursor = bank["skipBytes"]
                for sample in bank["samples"]:
                    self.assertEqual(sample["offsetInBank"], cursor)
                    cursor += sample["byteLen"]
                self.assertEqual((cursor, bank["totalBankBytes"]), (size, size))


if __name__ == "__main__":
    unittest.main()
