"""Read the pinned Bulanci PE's VC8 x86 RTTI. Vtable entries denote starts only."""

import itertools
import re
from struct import unpack_from

import match_leaf


def _need(ok, reason):
    if not ok:
        raise ValueError(reason)


def _sections(image):
    _need(image[:2] == b"MZ" and len(image) >= 64, "DOS header")
    (nt,) = unpack_from("<I", image, 60)
    _need(nt + 24 <= len(image) and image[nt : nt + 4] == b"PE\0\0", "PE signature")
    machine, count, opt = unpack_from("<HH12xH", image, nt + 4)
    table = nt + 24 + opt
    _need(
        machine == 0x14C
        and opt >= 96
        and table + count * 40 <= len(image)
        and unpack_from("<H", image, nt + 24)[0] == 0x10B,
        "expected i386 PE32",
    )
    (base,) = unpack_from("<I", image, nt + 52)
    required = {b".text": 0x60000000, b".rdata": 0x40000000, b".data": 0xC0000000}
    sections = {}
    for i in range(count):
        tag, length, rva, raw, ptr, flags = unpack_from("<8s4I12xI", image, table + 40 * i)
        tag = tag.rstrip(b"\0")
        if tag not in required:
            continue
        size = min(length, raw)
        start = base + rva
        _need(
            tag not in sections
            and flags & 0xE0000000 == required[tag]
            and start % 4 == 0
            and size > 0
            and start + size <= 1 << 32
            and table + count * 40 <= ptr
            and ptr + raw <= len(image),
            "invalid PE section " + repr(tag),
        )
        sections[tag] = (start, image[ptr : ptr + size])
    _need(sections.keys() == required.keys(), "missing PE section")
    spans = sorted((start, start + len(data)) for start, data in sections.values())
    _need(all(x[1] <= y[0] for x, y in itertools.pairwise(spans)), "section overlap")
    return sections


def _index(image):
    sections = _sections(image)
    ro, r = sections[b".rdata"]
    rw, d = sections[b".data"]
    code, text = sections[b".text"]

    def read(va, fmt):
        _need(
            va % 4 == 0 and ro <= va and va + 4 * len(fmt) <= ro + len(r),
            f"invalid .rdata reference {va:#x}",
        )
        return unpack_from("<" + fmt, r, va - ro)

    def executable(va):
        return code <= va < code + len(text)

    # Bootstrap the common type_info vptr from its own named class descriptor.
    tag = b".?AVtype_info@@\0"
    start = d.find(tag)
    _need(start >= 8 and start % 4 == 0 and d.count(tag) == 1, "type_info descriptor")
    type_info = rw + start - 8
    (vf,) = unpack_from("<I", d, start - 8)
    self_col, first = read(vf - 4, "II")
    _need(
        executable(first) and read(self_col, "IIIII")[:4] == (0, 0, 0, type_info),
        "type_info vftable/locator cycle",
    )
    types = {}
    for i in range(0, len(d) - 8, 4):
        ptr, spare = unpack_from("<II", d, i)
        if ptr != vf:
            continue
        end = d.find(b"\0", i + 8)
        _need(not spare and end > i + 8, "invalid TypeDescriptor header")
        name = d[i + 8 : end]
        _need(
            re.fullmatch(rb"\.(?:(?:\?AV|PAV)\w+(?:@\w+)*@@|PAX)", name),
            "invalid TypeDescriptor name",
        )
        va = rw + i
        types[va] = {"va": va, "name": name.decode("ascii"), "vftable": vf}
    _need(len({v["name"] for v in types.values()}) == len(types), "duplicate type name")

    bases = {}
    hierarchies = {}
    locators = {}
    for i in range(0, len(r) - 19, 4):
        sig, offset, cd, td, ch = unpack_from("<IIIII", r, i)
        # Catch records can have this prefix with a pointer type (.PAV).
        if sig or cd or td not in types or not types[td]["name"].startswith(".?AV"):
            continue
        va = ro + i
        _need(not offset % 4, "misaligned locator offset")
        locators[va] = {"va": va, "offset": offset, "cd_offset": cd, "type": td, "hierarchy": ch}

    pending = {v["hierarchy"] for v in locators.values()}
    spans = []
    while pending:
        h = pending.pop()
        if h in hierarchies:
            continue
        sig, attrs, count, array = read(h, "IIII")
        _need(
            sig == 0 and attrs in (0, 1, 5) and 0 < count < len(r) // 4, "invalid class hierarchy"
        )
        refs = read(array, "I" * (count + 1))
        _need(not refs[-1] and len(set(refs[:-1])) == count, "invalid base array")
        refs = list(refs[:-1])
        spans.extend([(h, h + 16), (array, array + (count + 1) * 4)])
        hierarchies[h] = {"va": h, "attributes": attrs, "array": array, "bases": refs}
        for k, b in enumerate(refs):
            td, n, m, p, v, a, sub = read(b, "IIiiiII")
            _need(
                td in types
                and types[td]["name"].startswith(".?AV")
                and n < count - k
                and m >= 0
                and m % 4 == 0
                and p == -1
                and v == 0
                and a in (64, 66),
                "invalid base descriptor",
            )
            if k == 0:
                _need(m == 0 and n == count - 1 and sub == h, "invalid hierarchy root")
            if b not in bases:
                spans.append((b, b + 28))
                bases[b] = {
                    "va": b,
                    "type": td,
                    "contained": n,
                    "mdisp": m,
                    "pdisp": p,
                    "vdisp": v,
                    "attributes": a,
                    "hierarchy": sub,
                }
                pending.add(sub)
    for h, entry in hierarchies.items():
        seq = [bases[b] for b in entry["bases"]]
        for i, base in enumerate(seq):
            children = hierarchies[base["hierarchy"]]["bases"]
            expected = [(bases[b]["type"], bases[b]["mdisp"]) for b in children]
            actual = [
                (b["type"], b["mdisp"] - base["mdisp"]) for b in seq[i : i + 1 + base["contained"]]
            ]
            _need(actual == expected, f"invalid embedded base hierarchy at {h:#x}")
    roots = {bases[h["bases"][0]]["type"] for h in hierarchies.values()}
    _need(len(roots) == len(hierarchies), "duplicate class hierarchy")
    primary = set()
    slots = set()
    for va, col in locators.items():
        seq = hierarchies[col["hierarchy"]]["bases"]
        _need(
            bases[seq[0]]["type"] == col["type"]
            and any(bases[b]["mdisp"] == col["offset"] for b in seq),
            "inconsistent locator",
        )
        slot = col["type"], col["offset"]
        _need(slot not in slots, "duplicate locator offset")
        slots.add(slot)
        if not col["offset"]:
            primary.add(col["type"])
        spans.append((va, va + 20))
    _need(primary == {c["type"] for c in locators.values()}, "missing primary locator")
    spans.sort()
    _need(all(a[1] <= b[0] for a, b in itertools.pairwise(spans)), "overlapping RTTI records")

    vtables = {}
    referenced = set()
    for i in range(0, len(r) - 7, 4):
        locator, first = unpack_from("<II", r, i)
        # A word in a literal can equal a locator VA. Identify table starts by
        # the pair, then require exactly one table for every locator below.
        if not executable(first):
            continue
        if ro <= locator <= ro + len(r) - 20 and locator % 4 == 0:
            sig, _, cd, td, ch = read(locator, "IIIII")
            if ch in hierarchies and (not sig and not cd or td in types):
                _need(locator in locators, "invalid referenced locator")
        if locator not in locators:
            continue
        col = locators[locator]
        va = ro + i + 4
        _need(locator not in referenced, "duplicate vtable reference")
        _need(not any(a < va + 4 and va - 4 < b for a, b in spans), "vtable overlaps RTTI")
        referenced.add(locator)
        vtables[va] = {
            "va": va,
            "locator": locator,
            "type": col["type"],
            "offset": col["offset"],
            "name": types[col["type"]]["name"],
            "hierarchy": col["hierarchy"],
            "first": first,
        }
    _need(referenced == locators.keys() and vf in vtables, "unreferenced locator")
    return {
        "types": types,
        "bases": bases,
        "hierarchies": hierarchies,
        "locators": locators,
        "vtables": vtables,
    }


def build_index():
    """Return integer VA maps. Only the pinned local image is accepted."""
    return _index(match_leaf.reference_image())


if __name__ == "__main__":
    print({k: len(v) for k, v in build_index().items()})
