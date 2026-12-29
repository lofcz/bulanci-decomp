"""Build the game's PE32 .rsrc section from numeric icon and manifest records."""

import struct


RVA = 0xbb000
DIRECTORY = struct.Struct("<IIHHHH")
ENTRY = struct.Struct("<II")
DATA_ENTRY = struct.Struct("<IIII")
SUBDIRECTORY = 0x80000000


def padding(size: int) -> bytes:
    """Win32's resource updater restarts the fill pattern for each alignment gap."""
    if size < 0:
        raise ValueError("negative resource padding")
    pattern = b"PADDINGXXPADDING"
    blocks, remainder = divmod(size, len(pattern))
    return pattern * blocks + pattern[:remainder]


def section(items: dict) -> bytes:
    """Encode (type, ID, language) -> bytes, leaving file alignment to the PE writer."""
    children = {(): set()}
    for key, data in items.items():
        if (not isinstance(key, tuple) or len(key) != 3 or
                any(not isinstance(n, int) or not 0 <= n <= 0xffff for n in key) or
                key[0] not in (3, 14, 24)):
            raise ValueError(f"invalid icon or manifest resource ID {key!r}")
        if not isinstance(data, bytes):
            raise TypeError(f"expected resource bytes for {key}")
        for depth, number in enumerate(key):
            children.setdefault(key[:depth], set()).add(number)

    # The version 4.0 directories precede all data entries, one level at a
    # time. Directory links use offsets from the start of this section.
    out = bytearray()
    offsets = {}
    for path in sorted(children, key=lambda p: (len(p), p)):
        offsets[path] = len(out)
        count = len(children[path])
        out.extend(DIRECTORY.pack(0, 0, 4, 0, 0, count))
        out.extend(bytes(count * ENTRY.size))
    keys = sorted(items)
    for key in keys:
        offsets[key] = len(out)
        out.extend(bytes(DATA_ENTRY.size))

    for path, numbers in children.items():
        pos = offsets[path] + DIRECTORY.size
        for number in sorted(numbers):
            child = path + (number,)
            target = offsets[child]
            if child in children:
                target |= SUBDIRECTORY
            ENTRY.pack_into(out, pos, number, target)
            pos += ENTRY.size

    # Data entries hold image RVAs and unpadded lengths. The resource
    # updater writes code page 1252 and aligns each payload to a DWORD.
    for key in keys:
        data = items[key]
        DATA_ENTRY.pack_into(out, offsets[key], RVA + len(out), len(data), 1252, 0)
        out.extend(data)
        out.extend(padding(-len(data) % 4))
    return bytes(out)
