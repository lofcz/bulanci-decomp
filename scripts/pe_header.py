"""Generate the fixed VC8 PE32 layout. Checksum the linked PE before adding the pack."""

import json
from pathlib import Path
import struct
from typing import NamedTuple


CONFIG = Path(__file__).resolve().parents[1] / "config/bulanci"
IMAGE_BASE = 0x400000
PAGE = 0x1000  # /ALIGN:4096 /FILEALIGN:4096
HEADER_SIZE = PAGE
TIMESTAMP = 0x44a4d775  # 2006-06-30 07:49:09 UTC
IMPORT_RVA = 0xacb24

# Historical LINK input inventory in record order. Product IDs follow
# scripts/internal/pelib_rich_product_names.py. Repartitioning the game into
# today's translation units changes counts in a fresh link.
VC71 = 4035
VC8 = 50727
TOOLS = (
    (0x7d, VC8, 24),   # MASM 8
    (0x6d, VC8, 139),  # VC8 C
    (0x60, VC71, 1),   # VC7.1 C++
    (0x5f, VC71, 4),   # VC7.1 C
    (0x5d, VC71, 17),  # VC7.1 import library
    (0x01, 0, 158),    # Import
    (0x6e, VC8, 159),  # VC8 C++
    (0x7c, VC8, 1),    # CVTRES 8
    (0x78, VC8, 1),    # LINK 8
)
DOS_SIZE = 0x80
# DanS prologue, tool/count pairs, Rich trailer and one spare pair in this link.
PE_OFFSET = DOS_SIZE + 16 + 8 * len(TOOLS) + 8 + 8
CHECKSUM_OFFSET = PE_OFFSET + 24 + 64


class Section(NamedTuple):
    name: bytes
    size: int
    rva: int
    raw_size: int
    offset: int
    flags: int


def _align(n):
    return (n + PAGE - 1) & -PAGE


def _sections():
    # LINK merges .bss into .data. Only six pages of .data are file-backed.
    code, initialized = 0x20, 0x40
    execute, read, write = 0x20000000, 0x40000000, 0x80000000
    rva = offset = HEADER_SIZE
    for name, size, flags in (
        (b".text", 0x7dea5, code | read | execute),
        (b".rdata", 0x2e6cc, initialized | read),
        (b".data", 0xc1fc, initialized | read | write),
        (b".rsrc", 0x1c08, initialized | read),
    ):
        raw_size = 6 * PAGE if name == b".data" else _align(size)
        yield Section(name, size, rva, raw_size, offset, flags)
        rva += _align(size)
        offset += raw_size


SECTIONS = tuple(_sections())
TEXT, RDATA, DATA, RSRC = SECTIONS
FILE_SIZE = RSRC.offset + RSRC.raw_size
IMAGE_SIZE = RSRC.rva + _align(RSRC.size)


def _rol32(value, count):
    shift = count % 32
    return ((value << shift) | (value >> (32 - shift))) & 0xffffffff


def _rich(dos):
    # LINK excludes e_lfanew and rotates each product/build by its object count.
    key = len(dos) + sum(_rol32(b, i) for i, b in enumerate(dos) if not 60 <= i < 64)
    words = [int.from_bytes(b"DanS", "little"), 0, 0, 0]
    for product, build, count in TOOLS:
        tool = product << 16 | build
        key += _rol32(tool, count)
        words.extend((tool, count))
    key &= 0xffffffff
    return (b"".join(struct.pack("<I", word ^ key) for word in words)
            + struct.pack("<4sI", b"Rich", key))


def _optional_header():
    def rows(name):
        return [json.loads(line) for line in (CONFIG / name).read_text().splitlines() if line.strip()]

    crt = {row["symbol"]: int(row["va"], 0) - IMAGE_BASE for row in rows("crt.jsonl")}
    imports = rows("sdk_imports.jsonl")
    libraries = {row["lib"] for row in imports}
    directories = [(0, 0)] * 16
    directories[1] = IMPORT_RVA, 20 * (len(libraries) + 1)  # Null descriptor terminates the list.
    directories[2] = RSRC.rva, RSRC.size
    # VC8 advertises the 64-byte load config prefix, excluding its two SafeSEH fields.
    directories[10] = crt["__load_config_used"], 64
    directories[12] = RDATA.rva, 4 * len(imports)  # Includes the per-DLL null thunks.

    # IMAGE_OPTIONAL_HEADER32 in the supplied PlatformSDK/Include/WinNT.h.
    initialized = RDATA.raw_size + DATA.raw_size + RSRC.raw_size
    out = bytearray(struct.pack("<HBB6I", 0x10b, 8, 0, TEXT.raw_size, initialized, 0,
                                crt["_WinMainCRTStartup"], TEXT.rva, RDATA.rva))
    out += struct.pack("<3I6H", IMAGE_BASE, PAGE, PAGE, 4, 0, 0, 0, 4, 0)
    out += struct.pack("<4I2H", 0, IMAGE_SIZE, HEADER_SIZE, 0, 2, 0)  # Windows GUI
    reserve = 1 << 20
    out += struct.pack("<6I", reserve, PAGE, reserve, PAGE, 0, len(directories))
    for rva, size in directories:
        out += struct.pack("<II", rva, size)
    return out


def header(engine: bytes) -> bytes:
    """Use only the stock DOS stub from the VC8 link. Leave CheckSum zero for finalization."""
    dos = bytearray(engine[:DOS_SIZE])
    if len(dos) != DOS_SIZE or dos[:2] != b"MZ" or b"cannot be run in DOS mode" not in dos:
        raise ValueError("expected the standard VC8 DOS stub")
    struct.pack_into("<I", dos, 60, PE_OFFSET)
    out = (dos + _rich(dos)).ljust(PE_OFFSET, b"\0")
    optional = _optional_header()
    # i386, 32-bit executable, relocations stripped.
    out += struct.pack("<4sHHIIIHH", b"PE\0\0", 0x14c, len(SECTIONS), TIMESTAMP,
                       0, 0, len(optional), 0x100 | 0x02 | 0x01)
    out += optional
    for s in SECTIONS:
        out += struct.pack("<8s4I12xI", s.name, s.size, s.rva, s.raw_size, s.offset, s.flags)
    return bytes(out).ljust(HEADER_SIZE, b"\0")


def checksum(image: bytes) -> int:
    """PE checksum over the supplied file, ignoring the existing CheckSum DWORD."""
    if len(image) < 64 or image[:2] != b"MZ":
        raise ValueError("expected a DOS header")
    pe, = struct.unpack_from("<I", image, 60)
    field = pe + 24 + 64
    if field + 4 > len(image) or pe % 2 or image[pe:pe + 4] != b"PE\0\0":
        raise ValueError("expected a PE header with a checksum field")
    words = struct.iter_unpack("<H", memoryview(image)[:len(image) & ~1])
    total = sum(word for word, in words) - sum(struct.unpack_from("<HH", image, field))
    if len(image) % 2:
        total += image[-1]
    while total >> 16:
        total = (total & 0xffff) + (total >> 16)
    return total + len(image)
