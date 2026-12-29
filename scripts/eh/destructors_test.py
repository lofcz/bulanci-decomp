"""Run with PYTHONPATH=scripts python -m unittest eh.destructors_test."""

import unittest
from struct import unpack_from

import check_matches
import match_leaf
from eh.coff import parse
from eh.destructors import folds
from verify_eh import verified_parent, verify_all

RASTER = "??1RasterRef@CDSImage@@QAE@XZ"
STREAM = "??1?$CDSReference@VIDSStream@@@@QAE@XZ"
PAGES = "??1?$PageList@VCHelpScript@@@PageNavigation@@QAE@XZ"
ARRAY = "??1CDynPtrArray@@QAE@XZ"
RESIZE = "?Resize@CDSPtrSlotVec@@QAEXH@Z"
SPLASH = "?LoadSplashImage@CAdvertising@@QAEXII@Z"


class DestructorTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        rows = check_matches.submissions()
        helper = next(r["symbol"] for r in rows.values() if r["source"].endswith("/CHelpDlg.cpp"))
        cls.rows = {
            va: r for va, r in rows.items() if r["symbol"] in (STREAM, ARRAY, RESIZE, helper, SPLASH)
        }
        cls.units = {
            src: match_leaf.compile_unit(match_leaf.ROOT / src)
            for src in {r["source"] for r in cls.rows.values()}
        }
        for r in cls.rows.values():
            verified_parent(cls.units[r["source"]], r)

    def setUp(self):
        self.trust = {r["symbol"]: va for va, r in self.rows.items()}

    def test_exact_peers(self):
        aliases = folds(self.rows, self.units.__getitem__, self.trust)
        self.assertEqual(aliases[RASTER], STREAM)
        self.assertEqual(aliases[PAGES], ARRAY)
        self.assertNotIn(PAGES, self.trust)
        self.assertNotIn(ARRAY, aliases)

    def test_untrusted_call(self):
        del self.trust[RESIZE]
        self.assertNotIn(PAGES, folds(self.rows, self.units, self.trust))

    def test_handler_needs_independent_owner(self):
        va = self.trust[SPLASH]
        result = verify_all(self.rows, self.units)
        self.assertEqual(result["rows"][va]["status"], "exact")
        self.assertEqual(result["rows"][va]["folded"], {RASTER: STREAM})
        self.assertEqual(result["rows"].keys(), self.rows.keys())
        rows = dict(self.rows)
        del rows[self.trust[STREAM]]
        rejected = verify_all(rows, self.units)["rows"][va]
        self.assertEqual(rejected["status"], "blocked")
        self.assertEqual(rejected["sections"], [])

    def test_wrong_call(self):
        self.trust[RESIZE] += 1
        self.assertNotIn(PAGES, folds(self.rows, self.units, self.trust))

    def test_conflicting_reference(self):
        va = self.trust[STREAM]
        rows = dict(self.rows)
        rows[va] = dict(rows[va], bindings={RASTER: va + 1})
        self.assertNotIn(RASTER, folds(rows, self.units, self.trust))

    def test_changed_copy(self):
        units = dict(self.units)
        src = "src/bulanci/CGame.cpp"
        obj = units[src]
        coff = parse(obj)
        sec = coff.sections[coff.symbol(STREAM).section]
        (offset,) = unpack_from("<I", obj, 20 + 40 * (sec.index - 1) + 20)
        self.assertEqual(obj[offset : offset + sec.size], sec.data)
        units[src] = obj[:offset] + bytes([obj[offset] ^ 1]) + obj[offset + 1 :]
        self.assertNotIn(RASTER, folds(self.rows, units, self.trust))


if __name__ == "__main__":
    unittest.main()
