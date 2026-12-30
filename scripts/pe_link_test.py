"""Rebuild in an empty directory with no reference executable or previous objects."""

import csv
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import unittest
from unittest.mock import patch

import build_game as game
import pe_header as pe
import pe_link
import verify_crt


class FixedLink(unittest.TestCase):
    def test_handler_table_uses_the_archive_and_the_parents(self):
        with patch.object(game.leaf, "reference_image", side_effect=AssertionError):
            records = verify_crt.load_records()
            table = pe_link.safe_seh(records)
            self.assertEqual(len(table.data), 473 * 4)
            config, = [r for r in records if r["symbol"] == "__load_config_used"]
            config["bindings"]["___safe_se_handler_count"] = 472
            with self.assertRaisesRegex(ValueError, "SafeSEH has"):
                pe_link.safe_seh(records)
        reference = game.PEReader(game.leaf.reference_image())
        self.assertEqual(table.data, reference(table.va, len(table.data)))

    def test_reject_overlaps_and_long_code_holes(self):
        va = pe.IMAGE_BASE + pe.TEXT.rva
        image = bytearray(pe.FILE_SIZE)
        item = pe_link.Contribution(va, b"abc", "source", "first")
        with self.assertRaisesRegex(ValueError, "overlapping"):
            pe_link.place(image, [item, item])
        with self.assertRaisesRegex(ValueError, "missing executable"):
            pe_link.place(image, [item, item._replace(va=va + 19)])
        with self.assertRaisesRegex(ValueError, "incomplete"):
            pe_link.place(image, [item])
        with self.assertRaisesRegex(ValueError, "outside file-backed"):
            pe_link.place(image, [item._replace(va=pe.IMAGE_BASE + pe.DATA.rva + pe.DATA.raw_size)])

    def test_clean_build_and_changed_source(self):
        with tempfile.TemporaryDirectory() as work:
            root = Path(work)
            for name in ("config/bulanci", "src/bulanci", "include", "third_party", "scripts"):
                shutil.copytree(game.ROOT / name, root / name,
                                ignore=shutil.ignore_patterns("__pycache__", "*.pyc"))
            for name in ("msvc8", "dxsdk_feb2007"):
                shutil.copytree(game.TOOLS / name, root / "tools" / name)
            game.extract_assets(root / "assets")
            self.assertFalse((root / "orig").exists())
            self.assertFalse((root / "build").exists())
            self.assertFalse(list(root.rglob("bulanci.exe")))

            def build(*options):
                return subprocess.run(
                    [sys.executable, "-B", "scripts/build_game.py", "--exact", "--assets", "assets", *options],
                    cwd=root, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                    errors="replace", env=game.build_environment())

            # The later release is the default and shares the ledgers and assets.
            result = build()
            self.assertEqual(result.returncode, 0, result.stdout[-3000:])
            latest = json.loads((game.ROOT / "config/bulanci/1.82.json").read_text())
            digest = hashlib.sha256((root / "build/exact-1.82/bulanci.exe").read_bytes()).hexdigest()
            self.assertEqual(digest, latest["sha256"])

            result = build("--release", "1.80")
            self.assertEqual(result.returncode, 0, result.stdout[-3000:])
            out = root / "build/exact"
            binary = out / "bulanci.exe"
            reference = game.leaf.reference_image()
            self.assertTrue(binary.read_bytes() == reference, "full executable differs")
            with (out / "bulanci.layout.tsv").open(encoding="utf-8") as file:
                layout = list(csv.DictReader(file, delimiter="\t"))
            sources = [row for row in layout if row["group"] == "source"]
            self.assertEqual(len(sources), len(game.check_matches.submissions()))
            self.assertEqual(sum(int(row["size"]) for row in sources), 396668)

            source = root / "src/bulanci/ATL.cpp"
            code = source.read_bytes()
            self.assertIn(b"AtlThrow(E_OUTOFMEMORY)", code)
            source.write_bytes(code.replace(b"AtlThrow(E_OUTOFMEMORY)", b"AtlThrow(E_FAIL)"))
            result = build("--release", "1.80")
            self.assertNotEqual(result.returncode, 0)
            self.assertIn("whole-file SHA-256 mismatch", result.stdout, result.stdout[-3000:])
            self.assertTrue(binary.read_bytes() == reference, "overwrote verified build")


if __name__ == "__main__":
    unittest.main()
