"""Check progress accounting without starting the local HTTP server."""

import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import progress_server
from progress_server import byte_counts, covered_ranges, display_name, executable_coverage, source_counts


class CoverageTest(unittest.TestCase):
    def test_saved_executable_is_checked_again_after_replacement(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "bulanci.exe"
            self.assertIsNone(progress_server.saved_build(path))
            path.write_bytes(b"abc")
            digest = progress_server.hashlib.sha256(b"abc").hexdigest()
            with patch.object(progress_server.build_game, "RELEASE_SHA256", digest):
                result = progress_server.saved_build(path)
                self.assertTrue(result["exact"])
                self.assertEqual(result["bytes"], 3)
                other = path.with_suffix(".tmp")
                other.write_bytes(b"abd")
                other.replace(path)
                self.assertFalse(progress_server.saved_build(path)["exact"])
                path.unlink()
                self.assertIsNone(progress_server.saved_build(path))

    def test_hourly_net_includes_rechecks_and_idle_hours(self):
        readings = [dict(time=t, matched=n, bytes=b) for t, n, b in (
            (100, 8, 24), (240, 2, 6), (3599, 10, 28), (3600, 9, 23),
            (10802, 12, 42))]
        self.assertEqual(progress_server.hourly_changes(readings, 10802), [
            dict(start=10800, end=10802, matched=3, bytes=19),
            dict(start=7200, end=10800, matched=0, bytes=0),
            dict(start=3600, end=7200, matched=-1, bytes=-5),
            dict(start=100, end=3600, matched=2, bytes=4)])
        self.assertEqual(progress_server.hourly_changes(readings, 10812, 3)[-1],
                         dict(start=3600, end=7200, matched=-1, bytes=-5))
        self.assertEqual(progress_server.hourly_changes([], 2000), [])

    def test_image_catalog_includes_packed_writers_and_groups_local_handlers(self):
        with tempfile.TemporaryDirectory() as directory:
            queue = Path(directory) / "functions.csv"
            queue.write_text("entry,name_hint,size,status,source\n"
                             "0x431ca9,catch,12,,unknown.cpp\n"
                             "0x479bd8,cleanup,11,,unknown.cpp\n"
                             "0x479c09,neighbor,1,,other.cpp\n")
            with patch.object(progress_server, "QUEUE", queue):
                rows = progress_server.catalog()
        self.assertNotIn(0x431ca9, rows)
        self.assertNotIn(0x479bd8, rows)
        self.assertEqual(rows.pop(0x479c09)["name"], "neighbor")
        self.assertEqual(rows[0x479bd0]["name"], "Unwind CDSBmpImage::Serialize")
        self.assertEqual(rows[0x435e40]["name"], "PixelOps::WritePacked<1>")
        self.assertEqual(rows[0x43ce50]["name"], "Blit<Indexed1, Indexed8>::Copy")
        self.assertEqual(len(rows), 145)
        self.assertEqual(byte_counts(rows.values())["open"], 40558)

    def test_split_body_can_start_before_entry_or_extend_past_summed_size(self):
        rows = {
            19: dict(va=19, size=6, status="open", ranges=[(15, 21)]),
            24: dict(va=24, size=6, status="open", ranges=[(24, 27), (32, 35)]),
            28: dict(va=28, size=3, status="matched"),
        }
        covered_ranges(rows, [(10, 21, "CRT"), (24, 30, "CRT")])
        self.assertEqual(rows[19]["status"], "covered")
        self.assertEqual(rows[24]["status"], "open")
        self.assertEqual(byte_counts(rows.values()), dict(matched=3, covered=6,
                                                         pending=0, failed=0, open=6))

    def test_old_proposal_cannot_replace_verified_archive_code(self):
        catalog = {16: dict(va=16, size=6, status="open", leaf=False, name="runtime")}
        def proposals(verified, rows):
            rows[16] = dict(source="src/bulanci/Old.cpp", size=5)
            return []
        with patch.object(progress_server, "catalog", return_value=catalog), \
                patch.object(progress_server, "team_progress", proposals), \
                patch.object(progress_server, "commits", return_value=[dict(hash="test")]):
            data = progress_server.snapshot({}, {}, 0, [], dict(proofs=[(16, 22, "CRT")]))
        self.assertEqual(data["matched"], 0)
        self.assertEqual(data["pending"], 0)
        self.assertEqual(data["byte_counts"]["covered"], 6)
        self.assertEqual(data["functions"][0]["name"], "runtime")

    def test_separate_proofs_require_complete_containment(self):
        rows = {va: dict(va=va, size=size, status=status) for va, size, status in (
            (9, 2, "open"), (10, 4, "open"), (14, 2, "failed"), (16, 5, "open"),
            (20, 1, "open"), (21, 1, "matched"), (32, 1, "pending"), (40, 4, "open"))}
        covered_ranges(rows, [(20, 33, "SDK"), (10, 20, "EH")])
        self.assertEqual([(va, r["reason"]) for va, r in rows.items() if r["status"] == "covered"],
                         [(10, "EH"), (20, "SDK")])
        self.assertEqual(byte_counts(rows.values()), dict(matched=1, covered=5, failed=2,
                                                         pending=1, open=9))

    def test_only_covered_ranges_get_compiler_symbols(self):
        rows = {va: dict(va=va, name="cleanup", size=size, status="open", unit="old")
                for va, size in ((40, 8), (48, 12), (60, 10))}
        labels = {40: ("CGame", {
            0: "__unwindfunclet$?FindLevelByGuid@CGame@@QAE@XZ$1",
            8: "__ehhandler$?FindLevelByGuid@CGame@@QAE@XZ",
            20: "__ehhandler$?Other@CGame@@QAE@XZ",
        })}
        covered_ranges(rows, [(40, 64, "EH")], labels)
        self.assertEqual(rows[40]["unit"], "CGame")
        self.assertEqual(rows[40]["name"], "Unwind CGame::FindLevelByGuid [1]")
        self.assertEqual(rows[48]["name"], "Exception handler for CGame::FindLevelByGuid")
        self.assertEqual(rows[60]["unit"], "old")
        self.assertEqual(rows[60]["name"], "cleanup")
        self.assertEqual(rows[60]["status"], "open")

    def test_intersecting_functions(self):
        counts = byte_counts([
            dict(va="0x10", size=16, status="open"),
            dict(va="0x12", size=10, status="failed"),
            dict(va="0x14", size=12, status="pending"),
            dict(va="0x16", size=8, status="matched"),
            dict(va="0x17", size=2, status="matched"),
        ])
        self.assertEqual(counts, {"open": 2, "failed": 4, "pending": 2, "matched": 8, "covered": 0})

    def test_executable_intervals_clip_and_deduplicate(self):
        sections = [(16, 32, 0, 0x60000020), (32, 96, 0, 0x40000040),
                    (128, 144, 0, 0x60000020)]
        intervals = [(12, 21), (18, 30), (18, 22), (60, 63), (90, 130), (140, 148)]
        self.assertEqual(executable_coverage(sections, intervals), {"verified": 20, "total": 32})

    def test_sources_separate_engine_and_vendor(self):
        passed = {1: dict(source="src/bulanci/CGame.cpp", size=8),
                  10: dict(source="third_party/jpeg-6b/jquant2.c", size=18)}
        self.assertEqual(source_counts(passed), {
            "Game and engine": {"bytes": 8, "functions": 1},
            "jpeg-6b": {"bytes": 18, "functions": 1}})

    def test_vc8_names(self):
        self.assertEqual(display_name("??0?$CDsWideConverter@$0IA@@@QAE@PBD@Z"),
                         "CDsWideConverter<128>::CDsWideConverter")
        self.assertEqual(display_name("??1?$CDSReference@VIDSStream@@@@QAE@XZ"),
                         "CDSReference<IDSStream>::~CDSReference")
        self.assertEqual(display_name("??$ReadPacked@$03@PixelOps@@SAIHHHPBX@Z"),
                         "PixelOps::ReadPacked<4>")
        self.assertEqual(display_name("??__EradioClass@@YAXXZ"), "Initialize radioClass")
        self.assertEqual(display_name("??__FradioClass@@YAXXZ"), "Destroy radioClass")
        self.assertEqual(display_name("??__E?classInfo@CRadio@@2UClassRegEntry@@A@@YAXXZ"),
                         "Initialize CRadio::classInfo")
        self.assertEqual(display_name("??__F?interfaceInfo@IDSStream@@2UCDSClassRegistry@@A@@YAXXZ"),
                         "Destroy IDSStream::interfaceInfo")
        self.assertEqual(display_name("??4CDsString@@QAEAAV0@ABV0@@Z"), "CDsString::operator=")
        self.assertEqual(display_name("??$EnsureCapacity@_W@ATL@@SAXPAPA_WHPA_WH@Z"),
                         "ATL::EnsureCapacity")
        self.assertEqual(display_name("??$CastClassInterface@VCAnim@@VIDSUpdated@@@@YAPAVIDSInterface@@PAVCDSObject@@@Z"),
                         "CastClassInterface<CAnim, IDSUpdated>")


if __name__ == "__main__":
    unittest.main()
