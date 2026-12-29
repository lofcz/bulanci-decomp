"""Replay VC8 archive sections independently of source-rebuilt matches.

crt.jsonl identifies whole i386 COFF sections in the pinned static library.
The object supplies the relocation sites, kinds, symbols and addends. Bindings
give symbol addresses before addends, never bytes extracted from the PE.
"""
import argparse
import hashlib
import json
import struct

import match_leaf as leaf
from eh.coff import parse
from eh.funcinfo import PEReader


MANIFEST = leaf.ROOT / "config/bulanci/crt.jsonl"
LIBRARY = leaf.TOOLS / "msvc8/Lib/libcmt.lib"
LIBRARY_SHA256 = "b20711704d94d164b53000be4be4819b42c6025609adc1429c6949d2fd62714a"
RTC_BOUNDARIES = (".rtc$IAA", ".rtc$IZZ", ".rtc$TAA", ".rtc$TZZ")


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def address(value):
    n = int(value, 0) if isinstance(value, str) else value
    require(type(n) is int and 0 < n <= 0xffffffff, "invalid CRT address")
    return n


def iter_members(raw):
    """Keep repeated DLL names in VC8 import archives as separate members."""
    require(raw.startswith(b"!<arch>\n"), "invalid VC8 library")
    pos = 8
    names = b""
    while pos < len(raw):
        header = raw[pos:pos + 60]
        require(header[58:] == b"\x60\n", "invalid library header")
        key = header[:16].rstrip()
        size = int(header[48:58])
        pos += 60
        require(0 <= size <= len(raw) - pos, "truncated library member")
        body = raw[pos:pos + size]
        pos += size + (size & 1)
        if key == b"/":
            continue
        if key == b"//":
            require(not names, "duplicate long-name table")
            names = body
            continue
        if key.startswith(b"/"):
            start = int(key[1:])
            require(0 <= start < len(names) and (not start or not names[start - 1]),
                    "invalid long-name offset")
            key = names[start:names.index(b"\0", start)]
        name = key.rstrip(b"/").decode("ascii")
        require(name, "empty library member name")
        yield name, body
    require(pos == len(raw), "truncated library padding")


def archive_members(raw):
    objects = {}
    for name, body in iter_members(raw):
        require(name and name not in objects, "ambiguous library member " + name)
        objects[name] = body
    return objects


def load_records():
    return [json.loads(line) for line in MANIFEST.read_text().splitlines() if line.strip()]


def named_imports(pe):
    """Map named PE32 import slots to their DLL and exported name."""
    def string(start):
        end = start
        while pe.read(end, 1) != b"\0":
            end += 1
        return pe.read(start, end - start).decode("ascii")

    header, = struct.unpack_from("<I", pe.data, 60)
    optional = header + 24
    base, = struct.unpack_from("<I", pe.data, optional + 28)
    directory, size = struct.unpack_from("<II", pe.data, optional + 104)
    names = {}
    for offset in range(0, size - 19, 20):
        desc = pe.read(base + directory + offset, 20)
        if not any(desc):
            return names
        lookup, library, iat = struct.unpack("<I8xII", desc)
        dll = string(base + library)
        index = 0
        while True:
            entry, = struct.unpack("<I", pe.read(base + (lookup or iat) + index, 4))
            if not entry:
                break
            if not entry & 0x80000000:
                slot = base + iat + index
                require(slot not in names, "duplicate PE import slot")
                names[slot] = (dll, string(base + entry + 2))
            index += 4
    raise ValueError("unterminated PE import directory")


def import_names(pe):
    return {slot: name for slot, (_, name) in named_imports(pe).items()}


def verify_contribution_order(ordered):
    """VC8 keeps input order within each named section in this image."""
    # Use the first ordinary code contribution as an independent ordering
    # for members that also emit data. Some members contribute only data.
    code = {}
    for va, sec, row in ordered:
        if sec.name == ".text":
            code.setdefault(row["member"], va)
    last = {}
    for _, sec, row in ordered:
        member = row["member"]
        if member in code:
            position = (code[member], sec.index)
            require(sec.name not in last or last[sec.name] < position,
                    "out of order CRT contribution " + member)
            last[sec.name] = position


def linked_sections(*, records=None, imports=None):
    """Resolve the selected archive members without requiring a reference image."""
    raw = LIBRARY.read_bytes()
    require(hashlib.sha256(raw).hexdigest() == LIBRARY_SHA256, "unexpected libcmt.lib")
    members = archive_members(raw)
    parsed = {}
    bases = {}
    externals = {}
    referenced = {}
    pending = []
    for row in load_records() if records is None else records:
        require(isinstance(row, dict) and
                {"member", "section", "symbol", "va", "name", "size", "bindings"} <= row.keys()
                and isinstance(row["bindings"], dict) and type(row["size"]) is int
                and isinstance(row["symbol"], str) and isinstance(row["member"], str),
                "invalid CRT record")
        member = row["member"]
        require(member in members, "missing member " + member)
        if member not in parsed:
            parsed[member] = parse(members[member])
        obj = parsed[member]
        index = row["section"]
        require(type(index) is int and index in obj.sections, "missing COFF section")
        sec = obj.sections[index]
        va = address(row["va"])
        alignment = (sec.flags >> 20) & 15
        if alignment:
            require(va % (1 << (alignment - 1)) == 0, "misaligned CRT section")
        require((member, index) not in bases, "duplicate archive section")
        bases[member, index] = va
        require(sec.data and sec.size == row["size"] == len(sec.data), "incomplete section")
        require(sec.name == row["name"] and
                (sec.name.startswith((".text", ".xdata", ".rdata", ".data", ".CRT$X"))
                 or sec.name in RTC_BOUNDARIES),
                "unexpected section name")
        # A vtable can follow a COL pointer. Some CRT entries follow alignment
        # bytes within the same section. Always verify the entire section.
        offset = row.get("symbol_offset", 0)
        require(type(offset) is int and 0 <= offset < sec.size, "invalid CRT symbol offset")
        require(any(s.name == row["symbol"] and s.value == offset and s.name != sec.name
                    for s in sec.symbols), "missing section symbol " + row["symbol"])
        for sym in sec.symbols:
            if sym.storage == 2:
                require(externals.setdefault(sym.name, va + sym.value) == va + sym.value,
                        "conflicting definition " + sym.name)
        pending.append((va, sec, row))

    end = 0
    pending.sort(key=lambda p: p[0])
    for va, sec, row in pending:
        member = row["member"]
        require(va >= end, "overlapping CRT sections")
        end = va + sec.size
        if sec.associative:
            require((member, sec.associative) in bases, "missing associative parent")
        code = bool(sec.flags & 0x20)
        require(code == sec.name.startswith(".text"), "invalid code flags")
        data = bytearray(sec.data)
        used = set()
        previous = 0
        for rel in sorted(sec.relocations, key=lambda r: r.offset):
            sym = rel.symbol
            require(rel.type in (6, 20) and rel.offset >= previous, "invalid CRT relocation")
            previous = rel.offset + 4
            local = bases.get((member, sym.section))
            if local is not None:
                target = local + sym.value
            else:
                require(sym.name in row["bindings"], "missing binding " + sym.name)
                target = address(row["bindings"][sym.name])
                used.add(sym.name)
                if imports is not None and sym.name.startswith("__imp__"):
                    name = sym.name[len("__imp__"):].split("@")[0]
                    require(imports.get(target) == name, "wrong import slot " + sym.name)
            if sym.section > 0:
                base = target - sym.value
                require(referenced.setdefault((member, sym.section), base) == base,
                        "inconsistent section base " + sym.name)
            if sym.storage == 2:
                require(externals.setdefault(sym.name, target) == target,
                        "inconsistent external " + sym.name)
            leaf.relocate(data, va, rel.offset, rel.type, target)
        require(used == set(row["bindings"]), "unused CRT binding")
        yield va, bytes(data), sec, row
    verify_contribution_order(pending)
    # Each zero sentinel is placed by a DIR32 in its own initsect.obj caller.
    for _, sec, row in pending:
        if sec.name in RTC_BOUNDARIES:
            require((row["member"], sec.index) in referenced, "unreferenced RTC boundary")


def verify_all(reserved=(), *, records=None):
    """Return unique archived sections. Exclude whole sections touching prior credit."""
    pe = PEReader(leaf.reference_image())
    prior = sorted((address(r["va"]), r["size"]) for r in reserved)
    cursor = excluded = relocations = 0
    sections = []
    for va, data, sec, row in linked_sections(records=records, imports=import_names(pe)):
        member = row["member"]
        end = va + sec.size
        code = bool(sec.flags & 0x20)
        # A writable initializer can also occur verbatim in read-only tables.
        require(any(lo <= va and end <= hi and (flags ^ sec.flags) & 0xe0000000 == 0
                    for lo, hi, _, flags in pe.sections), "wrong CRT section permissions")
        require(data == pe.read(va, sec.size, code), f"CRT mismatch at {va:#x} in {member}")
        while cursor < len(prior) and prior[cursor][0] + prior[cursor][1] <= va:
            cursor += 1
        if cursor < len(prior) and prior[cursor][0] < end:
            excluded += 1
            continue
        relocations += len(sec.relocations)
        sections.append(dict(va=va, size=sec.size, symbol=row["symbol"], member=member,
                             symbol_offset=row.get("symbol_offset", 0), kind="code" if code else "data"))
        if code:
            sections[-1]["functions"] = sec.function_symbols()
    counts = {kind: [s["size"] for s in sections if s["kind"] == kind]
              for kind in ("code", "data")}
    return {
        "sections": sections,
        "code_bytes": sum(counts["code"]),
        "data_bytes": sum(counts["data"]),
        "summary": dict(code_sections=len(counts["code"]), data_sections=len(counts["data"]),
                        relocations=relocations, excluded=excluded),
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()
    result = verify_all()
    if args.json:
        print(json.dumps(result))
    else:
        print(f"VC8 archive: {len(result['sections'])} sections, "
              f"{result['code_bytes']} code bytes, {result['data_bytes']} data bytes, "
              f"{result['summary']['relocations']} relocations")
