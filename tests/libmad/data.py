"""Rebuild and compare complete libmad VC8 read-only sections with the pinned PE."""

from pathlib import Path
import struct
import sys

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "scripts"))
import library_build
import match_leaf as leaf


# Reference layout, excluding alignment between distinct object files.
# Each entry gives the address, byte count and DIR32 relocation count.
SECTIONS = {
    "synth":   (0x48AF70,  2176,  0),
    "frame":   (0x48B7F0,   324,  3),
    "bit":     (0x48B938,   512,  0),
    "layer3":  (0x48BB38, 67288, 27),
    "layer12": (0x49C210,   828,  0),
    "timer":   (0x49C54C,     8,  0),
    "huffman": (0x49C558,  4672, 32),
}

# frame.c dispatches through the three decoder entry points. Their addresses
# are external bindings, independent of whether the code itself matches.
DECODERS = {"_mad_layer_I": 0x45C4E0, "_mad_layer_II": 0x45C8C0, "_mad_layer_III": 0x45C100}


def reference_data():
    image = leaf.reference_image()
    pe, = struct.unpack_from("<I", image, 60)
    count, optional = struct.unpack_from("<H12xH", image, pe + 6)
    base, = struct.unpack_from("<I", image, pe + 52)
    for i in range(count):
        pos = pe + 24 + optional + 40 * i
        name, length, rva, size, offset = struct.unpack_from("<8sIIII", image, pos)
        if name.rstrip(b"\0") == b".rdata":
            return base + rva, image[offset:offset + min(size, length)]
    raise ValueError("Missing PE .rdata section")


def relocated_data(unit, obj):
    va, size, expected = SECTIONS[unit]
    names, _, _ = leaf.coff_symbols(obj)
    count, symbols = struct.unpack_from("<H4xI", obj, 2)
    headers = [20 + i * 40 for i in range(count)]
    index, = [i for i, pos in enumerate(headers) if obj[pos:pos + 8] == b".rdata\0\0"]
    length, start, rel, n, flags = struct.unpack_from("<III4xH2xI", obj, headers[index] + 16)
    if (length, n) != (size, expected) or flags & 0xE1001040 != 0x40000040:
        raise ValueError(f"{unit} unexpected section size, relocations or flags")
    alignment = (flags >> 20) & 15
    if not 1 <= alignment <= 14 or va % (1 << (alignment - 1)):
        raise ValueError(f"{unit} invalid section alignment")
    if start < 20 + count * 40 or start + size > symbols or (n and not start + size <= rel <= symbols - 10*n):
        raise ValueError(f"{unit} invalid COFF section bounds")
    data = bytearray(obj[start:start + size])
    sites = set()
    callbacks = set()
    for i in range(n):
        site, symbol, kind = struct.unpack_from("<IIH", obj, rel + 10 * i)
        if kind != 6 or site % 4 or site > size - 4 or site in sites:
            raise ValueError(f"{unit} invalid DIR32 site {site:#x}")
        sites.add(site)
        name = names[symbol]
        value, section, _, storage = struct.unpack_from("<IhHB", obj, symbols + symbol * 18 + 8)
        if section == index + 1 and value < size and storage in (2, 3):
            target = va + value
        elif unit == "frame" and section == value == 0 and storage == 2 and name in DECODERS:
            callbacks.add(name)
            target = DECODERS[name]
        else:
            raise ValueError(f"{unit} unexpected target {name}")
        leaf.relocate(data, va, site, kind, target)
    if unit == "frame" and callbacks != DECODERS.keys():
        raise ValueError("Incomplete decoder dispatch table")
    return data


def main():
    base, reference = reference_data()
    previous_end = base
    total = pointers = 0
    for unit, (va, size, n) in SECTIONS.items():
        if not previous_end <= va <= base + len(reference) - size:
            raise ValueError(f"{unit} overlapping or out of range")
        previous_end = va + size
        obj = leaf.compile_unit(library_build.VENDOR / library_build.MAD / (unit + ".c"))
        actual = relocated_data(unit, obj)
        expected = reference[va - base:va - base + size]
        if actual != expected:
            offset = next(i for i, (a, b) in enumerate(zip(actual, expected)) if a != b)
            raise AssertionError(f"{unit} differs at {va + offset:#x}")
        total += size
        pointers += n
    print(f"PASS {len(SECTIONS)} sections, {total} bytes, {pointers} relocations")


if __name__ == "__main__":
    main()
