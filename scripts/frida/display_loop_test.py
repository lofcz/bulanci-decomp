import argparse
import json
from pathlib import Path
import sys
import tempfile
import unittest
from unittest.mock import patch

import display_loop


class DisplayLoopTest(unittest.TestCase):
    def test_skip_idle_render_before_later_present(self):
        area = [[346, 394, 424, 468]]
        frame = dict(frame=2, sha256="test", pending=[], dirty=[], presented=area)
        with tempfile.TemporaryDirectory() as tmp:
            work = Path(tmp)
            trace = work / "trace.json"
            trace.write_text(json.dumps([frame]))
            with self.assertRaisesRegex(ValueError, "no corresponding redraw"):
                display_loop.timeline(work)
            for source in ("pending", "dirty"):
                captured = dict(frame, **{source: area})
                trace.write_text(json.dumps([captured]))
                self.assertEqual(display_loop.timeline(work), [captured])
                trace.write_text(json.dumps([dict(captured, presented=[])]))
                with self.assertRaisesRegex(ValueError, "no corresponding redraw"):
                    display_loop.timeline(work)

    def test_release_paths_and_overrides(self):
        for suffix in ("", "-1.82"):
            with self.subTest(suffix=suffix), patch.object(sys, "path", sys.path.copy()), \
                    patch.dict(sys.modules, release=argparse.Namespace(SUFFIX=suffix)):
                with patch.object(sys, "argv", ["map_previews"]):
                    args = display_loop.parse_build_args(argparse.ArgumentParser(), "map-previews")
                    self.assertEqual(args.native, display_loop.ROOT / ("build/native" + suffix) / "bulanci.exe")
                    self.assertEqual(args.output, display_loop.ROOT / ("build/verify/map-previews" + suffix))
                with patch.object(sys, "argv", ["display", "--native", "other.exe", "--output", "capture"]):
                    args = display_loop.parse_build_args(argparse.ArgumentParser())
                    self.assertEqual(args.native, Path("other.exe"))
                    self.assertEqual(args.output, Path("capture"))


if __name__ == "__main__":
    unittest.main()
