"""Read VC8 LINK symbols, retaining object identity for file-local names."""

import re
import struct
from collections import defaultdict


SYMBOL = re.compile(r"^\s*([\da-f]{4}):([\da-f]{8})\s+(\S+)\s+([\da-f]{8})\s+(.+)$", re.I)


def read_map(pe, map_file):
    text = map_file.read_text(encoding="latin1")
    nt, = struct.unpack_from("<I", pe.data, 60)
    count, timestamp, optional = struct.unpack_from("<HI8xH", pe.data, nt + 6)
    base, = struct.unpack_from("<I", pe.data, nt + 24 + 28)
    for label, value in (("Timestamp is", timestamp), ("Preferred load address is", base)):
        match = re.search(label + r"\s+([0-9a-fA-F]+)", text)
        if not match or int(match[1], 16) != value:
            raise ValueError(f"{map_file} does not match the executable ({label} {value:x})")

    # PEReader.read excludes zero-filled storage. LINK also lists BSS globals,
    # so validate map addresses against the virtual extents in section order.
    sections = {}
    for i in range(count):
        size, rva, raw = struct.unpack_from("<III", pe.data, nt + 24 + optional + i * 40 + 8)
        sections[i + 1] = base + rva, size or raw
    names = defaultdict(set)
    for line in text.splitlines():
        match = SYMBOL.match(line)
        if not match or match[1] == "0000":
            continue
        section, offset, va = (int(match[i], 16) for i in (1, 2, 4))
        start, size = sections.get(section, (0, 0))
        if offset >= size or start + offset != va:
            raise ValueError(f"Invalid LINK address for {match[3]} at {va:#x}")
        owner = match[5].split()[-1].split(":")[-1].replace("\\", "/").split("/")[-1]
        names[match[3]].add((owner, va))
    return dict(names)
