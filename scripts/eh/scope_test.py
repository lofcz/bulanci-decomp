"""Run with PYTHONPATH=scripts python -m unittest eh.scope_test."""

import struct
import unittest

import check_matches
import match_leaf
from eh.coff import parse
from verify_eh import verify_all


class ScopeTest(unittest.TestCase):
    def test_static_cleanup_cannot_authorize_another_unit(self):
        caller = "??1CDSFileFind@@QAE@XZ"
        cleanup = "??1CDsString@@QAE@XZ"
        rows = {
            va: row
            for va, row in check_matches.submissions().items()
            if row["symbol"] in (caller, cleanup)
        }
        owner = {row["symbol"]: va for va, row in rows.items()}
        source = rows[owner[cleanup]]["source"]
        self.assertNotEqual(source, rows[owner[caller]]["source"])
        objects = {
            row["source"]: match_leaf.compile_unit(match_leaf.ROOT / row["source"])
            for row in rows.values()
        }
        before = verify_all(rows, objects)["rows"]
        self.assertEqual(before[owner[caller]]["status"], "exact")

        # Keep the verified function bytes intact and change only its COFF linkage.
        raw = bytearray(objects[source])
        symbol = parse(raw).symbol(cleanup)
        self.assertEqual(symbol.storage, 2)
        (table,) = struct.unpack_from("<I", raw, 8)
        raw[table + 18 * symbol.index + 16] = 3  # IMAGE_SYM_CLASS_STATIC
        objects[source] = bytes(raw)
        after = verify_all(rows, objects)["rows"]
        self.assertEqual(after[owner[cleanup]]["status"], "none")
        self.assertEqual(after[owner[caller]]["status"], "blocked")
        self.assertEqual(after[owner[caller]]["sections"], [])
