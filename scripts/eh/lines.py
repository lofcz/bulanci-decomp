"""Corroborate a source marker with VC8 /Z7 CodeView records for an EH owner."""

import hashlib
import re
import struct
from collections import defaultdict

import check_matches
import match_leaf as leaf


def _need(ok, reason):
    if not ok:
        raise ValueError(reason)


def _subsections(section):
    data = section.data
    _need(
        section.flags & 0xE2000040 == 0x42000040 and section.size == len(data)
        and data[:4] == struct.pack("<I", 4),
        "invalid C13 section",
    )
    chunks = defaultdict(list)
    pos = 4
    while pos < len(data):
        kind, size = struct.unpack_from("<II", data, pos)
        start = pos + 8
        pos = (start + size + 3) & ~3
        _need(pos <= len(data), "truncated C13 subsection")
        chunks[kind].append((start, data[start:start + size]))
    return chunks


def _records(chunks):
    symbols = defaultdict(list)
    for base, records in chunks[0xF1]:  # DEBUG_S_SYMBOLS
        pos = 0
        while pos < len(records):
            size, kind = struct.unpack_from("<HH", records, pos)
            end = pos + 2 + size
            _need(size >= 2 and end <= len(records), "invalid CodeView symbol length")
            _need(kind != 0x110F, "unexpected local procedure")
            symbols[kind].append((base + pos, records[pos:end]))
            pos = end
    return symbols


def _location(debug, owner, handler, size):
    chunks = _subsections(debug)
    symbols = _records(chunks)
    (proc, record), = symbols[0x1110]  # S_GPROC32
    (fp, frameproc), = symbols[0x1012]  # S_FRAMEPROC
    label, = [off for off, r in symbols[0x1105] if r[11:] == handler.name.encode() + b"\0"]
    _need(len(record) >= 41 and not record[-1] and len(frameproc) == 30
          and struct.unpack_from("<I", frameproc, 26)[0] & 0x10, "missing VC8 EH frame")
    (lines, block), = chunks[0xF2]  # DEBUG_S_LINES
    (frame, fpo), = chunks[0xF5]  # DEBUG_S_FRAMEDATA
    # DIR32NB for frame data. SECREL + SECTION for each address pair.
    refs = {}
    end = 0
    for r in sorted(debug.relocations, key=lambda r: r.offset):
        _need(r.type in (7, 10, 11) and r.offset >= end, "invalid debug relocations")
        end = r.offset + (2 if r.type == 10 else 4)
        refs[r.offset] = r.type, r.symbol, r.addend
    _need(refs.get(frame) == (7, owner, 0), "foreign frame")
    for off, target in ((proc + 32, owner), (lines, owner), (fp + 20, handler), (label + 4, handler)):
        _need(refs.get(off) == (11, target, 0) and refs.get(off + 4) == (10, target, 0),
              "foreign CodeView relocation")
    flags, length, file, count, extent = struct.unpack_from("<H4I", block, 6)
    _need(
        not flags and count and extent == 12 + count * 8 == len(block) - 12
        and length == size == struct.unpack_from("<I", record, 16)[0]
        and len(fpo) % 32 == 4 and struct.unpack_from("<II", fpo, 4) == (0, size),
        "inconsistent CodeView extent",
    )
    entries = list(struct.iter_unpack("<II", block[24:]))
    _need(
        entries[0][0] == 0 and all(off < size and line >> 24 == 0x80 for off, line in entries)
        and all(a[0] <= b[0] for a, b in zip(entries, entries[1:])),
        "invalid statement offsets",
    )
    return file, record[39:-1].decode("ascii"), [line & 0xFFFFFF for _, line in entries]


def _source(module, file, path):
    chunks = _subsections(module)
    (_, strings), = chunks[0xF3]  # DEBUG_S_STRINGTABLE
    (_, sums), = chunks[0xF4]  # DEBUG_S_FILECHKSMS
    _need(not file % 24 and not len(sums) % 24, "invalid VC8 checksum offset")
    start, size, kind, digest = struct.unpack_from("<IBB16s", sums, file)
    _need(size == 16 and kind == 1 and 0 < start < len(strings) and not strings[start - 1],
          "invalid VC8 source record")
    recorded = strings[start:strings.index(0, start)].decode("latin1")
    _need(recorded.casefold() == leaf.winpath(path).casefold(), "wrong source path")
    raw = path.read_bytes()
    _need(hashlib.md5(raw).digest() == digest, "stale source checksum")
    return raw.decode("latin1").split("\n")


def marker_address(coff, source, name):
    """Return a reviewed VA for prologue checking only. Never supply a binding."""
    path = leaf.ROOT / source
    owner = coff.symbol(name)
    handler = coff.symbol("__ehhandler$" + name)
    primary = coff.sections.get(owner.section)
    child = coff.sections.get(handler.section)
    _need(
        path.parent == leaf.ROOT / "src/bulanci" and path.suffix == ".cpp"
        and primary and primary.name == ".text" and primary.selection == 1
        and primary.flags & 0xE0000020 == 0x60000020
        and owner.type == 32 and owner.storage == 2 and not owner.value and not owner.aux
        and child and child.name == ".text$x" and child.associative == owner.section
        and handler.type == 32 and handler.storage == 3 and handler.value < child.size
        and [s for s in primary.symbols if s.type == 32] == [owner],
        "expected one external engine definition",
    )
    debug = [s for s in coff.sections.values() if s.name == ".debug$S"]
    module, = [s for s in debug if not s.comdat]
    local, = [s for s in debug if s.selection == 5 and s.associative == owner.section]
    try:
        file, display, lines = _location(local, owner, handler, primary.size)
        content = _source(module, file, path)
    except (OSError, struct.error) as error:
        raise ValueError("unreadable VC8 source evidence") from error
    first, last = min(lines), max(lines)
    _need(
        0 < first <= last <= len(content) and first == lines[0]
        and re.fullmatch(r"\w+(?:::\w+)+", display)
        and name.startswith("?" + "@".join(reversed(display.split("::"))) + "@@")
        and re.search(r"\b" + re.escape(display) + r"\s*\(", content[first - 1]),
        "procedure does not match its source definition",
    )
    markers = []
    for i, line in enumerate(content, 1):
        match = re.fullmatch(r"\s*//\s*!FUNC\s+(0x[\da-f]+)\s+(BEGIN|END)\s*", line, re.I)
        if match:
            markers.append((i, int(match[1], 16), match[2].upper()))
    va, = [a for (i, a, start), (j, b, end) in zip(markers, markers[1:])
           if i < first <= last < j and a == b and start == "BEGIN" and end == "END"]
    body, = check_matches.markers(path).get(va, ())
    _need(0 < va < 1 << 32 and display in body, "invalid source marker")
    size = primary.size
    if "__asm" in body:
        # A marker identifies the retail method even when the rebuilt frame
        # differs. Only a full COFF comparison can credit the rebuilt code.
        import image_ranges
        target = image_ranges.reviewed().get(va)
        _need(target and target[2] == display, "unreviewed image method")
        size = target[0] - va
    check_matches.review_body(source, va, size, body)
    return va
