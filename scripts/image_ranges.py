"""Independent retail extents for the reviewed handwritten image routines."""

import release
from verify_engine_data_raster import kernel_layout


FORMATS = ("Indexed1", "Indexed2", "Indexed4", "Indexed8", "RGB565", "BGR24", "BGRA32")

METHODS = (
    (0x431b70, 0x431cbf, "CDSJpegImage", "CDSJpegImage::DecompressToImage"),
    (0x431e50, 0x432027, "CDSJpegImage", "CDSJpegImage::CompressFromImage"),
    (0x4320c0, 0x432230, "CDSBmpImage", "CDSBmpImage::Deserialize"),
    (0x432440, 0x4326d7, "CDSBmpImage", "CDSBmpImage::Serialize"),
    (0x432740, 0x432778, "CDSFlxFile", "CDSFlxFile::DecodeRleColor"),
    (0x432780, 0x4327d5, "CDSFlxFile", "CDSFlxFile::DecodeDeltaColor"),
    (0x432800, 0x432839, "CDSFlxFile", "CDSFlxFile::DecodePaletteBgr"),
    (0x435d00, 0x435d30, "CDSImage", "PixelOps::ReadPacked<1>"),
    (0x435d30, 0x435d62, "CDSImage", "PixelOps::ReadPacked<2>"),
    (0x435d70, 0x435da2, "CDSImage", "PixelOps::ReadPacked<4>"),
    (0x435db0, 0x435dca, "CDSImage", "PixelOps::ReadBytes<1>"),
    (0x435dd0, 0x435def, "CDSImage", "PixelOps::ReadBytes<2>"),
    (0x435df0, 0x435e19, "CDSImage", "PixelOps::ReadBytes<3>"),
    (0x435e20, 0x435e3d, "CDSImage", "PixelOps::ReadBytes<4>"),
    (0x435e40, 0x435e85, "CDSImage", "PixelOps::WritePacked<1>"),
    (0x435e90, 0x435ed7, "CDSImage", "PixelOps::WritePacked<2>"),
    (0x435ee0, 0x435f27, "CDSImage", "PixelOps::WritePacked<4>"),
    (0x435f30, 0x435f4c, "CDSImage", "PixelOps::WriteBytes<1>"),
    (0x435f50, 0x435f71, "CDSImage", "PixelOps::WriteBytes<2>"),
    (0x435f80, 0x435fab, "CDSImage", "PixelOps::WriteBytes<3>"),
    (0x435fb0, 0x435fd1, "CDSImage", "PixelOps::WriteBytes<4>"),
    (0x445740, 0x445900, "CDSBlit", "CDSBlit::FillColumn16"),
    (0x445900, 0x445a6e, "CDSBlit", "CDSBlit::FillColumn24"),
    (0x445a70, 0x445bc5, "CDSBlit", "CDSBlit::FillColumn32"),
    (0x445bd0, 0x445d9a, "CDSBlit", "CDSBlit::FillSpan16"),
    (0x445da0, 0x445f0a, "CDSBlit", "CDSBlit::FillSpan24"),
    (0x445f10, 0x446059, "CDSBlit", "CDSBlit::FillSpan32"),
    (0x446060, 0x446250, "CDSBlit", "CDSBlit::FillRect16"),
    (0x446250, 0x4463de, "CDSBlit", "CDSBlit::FillRect24"),
    (0x4463e0, 0x44654f, "CDSBlit", "CDSBlit::FillRect32"),
)

# Each range spans the cleanup funclets and its SafeSEH entry. The JPEG
# catches live in their parents' COMDATs, not here.
HANDLERS = ((0x479a90, 0x479ab8, 0x431b70),
            (0x479b10, 0x479b46, 0x431e50),
            (0x479bd0, 0x479c09, 0x432440))

METHODS = tuple((release.address(va), release.address(va) + end - va, unit, name)
                for va, end, unit, name in METHODS)
HANDLERS = tuple((release.address(va), release.address(va) + end - va, release.address(parent))
                 for va, end, parent in HANDLERS)


def reviewed():
    bodies = {}
    for (method, src, dst), (start, end) in kernel_layout():
        name = f"Blit<{FORMATS[src]}, {FORMATS[dst]}>::{method}"
        bodies[start] = end, "CDSRasterBlit", name
    for va, end, unit, name in METHODS:
        if va in bodies:
            raise ValueError(f"Duplicate image method at {va:#x}")
        bodies[va] = end, unit, name
    for start, end, parent in HANDLERS:
        _, unit, name = bodies[parent]
        bodies[start] = end, unit, "Unwind " + name
    previous = 0
    for start, (end, unit, name) in sorted(bodies.items()):
        if not previous <= start < end:
            raise ValueError(f"Overlapping or empty image range for {name} at {start:#x}")
        previous = end
    return bodies
