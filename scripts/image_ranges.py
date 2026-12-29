"""Reviewed PE ranges for the C++ equivalents of image routines with assembly.

These are labels for open work. They never supply bindings or matching credit.
"""
import re

from check_matches import ROOT
from verify_engine_data_raster import kernel_layout


FORMATS = ("Indexed1", "Indexed2", "Indexed4", "Indexed8", "RGB565", "BGR24", "BGRA32")

# Entry points whose containing methods include handwritten loops. The other
# two families have explicit template instantiations and fill entry points.
CODECS = {0x431b70, 0x431e50, 0x4320c0, 0x432440, 0x432740, 0x432780, 0x432800}
METHOD = re.compile(
    r"// !FUNC (0x[\da-fA-F]+) BEGIN\s+"
    r"/\* ([\da-fA-F]+)-([\da-fA-F]+) ([\da-fA-F]+)[^*]*\*/\s+"
    r"(?:template )?(?:void|uint) (\w+::\w+(?:<\d+>)?)\(")

# Each range spans the cleanup funclets and its SafeSEH entry. The JPEG
# catches live in their parents' COMDATs, not here.
HANDLERS = ((0x479a90, 0x479ab8, 0x431b70),
            (0x479b10, 0x479b46, 0x431e50),
            (0x479bd0, 0x479c09, 0x432440))


def reviewed():
    bodies = {}
    for (method, src, dst), (start, end) in kernel_layout():
        name = f"Blit<{FORMATS[src]}, {FORMATS[dst]}>::{method}"
        bodies[start] = end, "CDSRasterBlit", name
    for unit in ("CDSJpegImage", "CDSBmpImage", "CDSFlxFile", "CDSImage", "CDSBlit"):
        source = (ROOT / "src/bulanci" / (unit + ".cpp")).read_text()
        for marker, start, end, size, name in METHOD.findall(source):
            va = int(marker, 16)
            if va not in CODECS and not name.startswith(("PixelOps::", "CDSBlit::Fill")):
                continue
            if va != int(start, 16) or va + int(size, 16) != int(end, 16):
                raise ValueError(f"Inconsistent range for {name} at {va:#x}")
            if va in bodies:
                raise ValueError(f"Duplicate image method at {va:#x}")
            bodies[va] = int(end, 16), unit, name
    for start, end, parent in HANDLERS:
        _, unit, name = bodies[parent]
        bodies[start] = end, unit, "Unwind " + name
    previous = 0
    for start, (end, unit, name) in sorted(bodies.items()):
        if not previous <= start < end:
            raise ValueError(f"Overlapping or empty image range for {name} at {start:#x}")
        previous = end
    return bodies
