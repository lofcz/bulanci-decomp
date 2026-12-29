"""Check JPEG catches and reserve independent .text$x credit for unsubmitted parents."""

import argparse
import json
from pathlib import Path
import struct

import check_matches
from eh.funcinfo import PEReader, iter_func_infos
from eh.funclets import _caller_address
from eh.handlers import checked_handler, read_handlers
import image_ranges
import match_leaf as leaf
import verify_eh as eh
from verify_eh import need


SOURCE = "src/bulanci/CDSJpegImage.cpp"
DESTRUCTOR = "??1CDSImage@@UAE@XZ"
EXCEPTION = "??_R0PAVCDSException@@@8"
CALLERS = {
    "?DecompressToImage@CDSJpegImage@@SAXPAVIDSStream@@HPAVIDSImage@@@Z":
        "?Deserialize@CDSJpegImage@@UAEXPAVIDSStream@@@Z",
    "?CompressFromImage@CDSJpegImage@@SAXPAVIDSStream@@PAVIDSImage@@H@Z":
        "?Serialize@CDSJpegImage@@UAEXPAVIDSStream@@@Z",
}


def _prologue(pe, coff, primary, va, handler, address, trusted):
    """Check the parent through installation of the VC8 exception frame."""
    refs = list(eh.sites(primary))
    cookie = coff.symbol("___security_cookie")
    need(len(refs) >= 3 and refs[0].symbol == handler and refs[1].symbol == cookie
         and all(r.type == 6 and not r.addend for r in refs[:2])
         and sum(r.symbol.name.startswith("__ehhandler$") for r in refs) == 1
         and cookie.storage == 2 and not cookie.type and not cookie.aux
         and not cookie.section and not cookie.value, "Invalid JPEG prologue relocations")
    # mov fs:[0],eax / mov [ebp-10h],esp ends the common installation prefix.
    install = b"\x64\xa3\0\0\0\0\x89\x65\xf0"
    site = primary.data.find(install, refs[1].offset + 4, refs[2].offset)
    need(site >= 0, "Missing JPEG exception frame installation")
    prefix = bytearray(primary.data[:site + len(install)])
    for ref, target in zip(refs[:2], (address, trusted[cookie.name])):
        leaf.relocate(prefix, va, ref.offset, ref.type, target)
    need(pe.read(va, len(prefix), True) == prefix, f"JPEG prologue mismatch at {va:#x}")


def _catch(coff, primary, data, name, va, base, record):
    """Report the real COFF catch label. Never bind it to the PE's catch address."""
    ref, = [r for r in eh.sites(data) if r.symbol.name.startswith("__catch$")]
    label = coff.symbol("__catch$" + name + "$0")
    need(ref.symbol == label and ref.type == 6 and not ref.addend
         and label.section == primary.index and label.storage == 3 and label.type == 32
         and not label.aux and 0 < label.value < primary.size
         and base + ref.offset == record["va"] + 12, "Invalid JPEG catch relocation")
    return dict(catch_site=base + ref.offset, catch_rebuilt=va + label.value,
                catch_retail=record["addressOfHandler"])


def _section(pe, infos, coff, name, va, ranges, trusted):
    owner = coff.symbol(name)
    primary = coff.sections[owner.section]
    h = coff.symbol("__ehhandler$" + name)
    x = coff.symbol("__ehfuncinfo$" + name)
    code = coff.sections[h.section]
    data = coff.sections[x.section]
    children = {s.index for s in coff.sections.values()
                if s.associative == primary.index and not s.name.startswith(".debug")}
    need(owner.type == 32 and owner.storage == 2 and not owner.value and not owner.aux
         and primary.name == ".text" and primary.selection == 1
         and primary.flags & 0xE0000020 == 0x60000020
         and children == {code.index, data.index}
         and code.name == ".text$x" and data.name == ".xdata$x"
         and code.selection == data.selection == 5
         and data.flags & 0xE0000040 == 0x40000040
         and x.storage == 3 and not x.aux and not x.type and x.value + 36 == data.size,
         "Invalid JPEG handler association")

    # Select independent table entries before comparing any handler bytes.
    (start, end), = [(lo, hi) for lo, hi, parent in image_ranges.HANDLERS if parent == va]
    address, = [a for a in read_handlers(pe) if start <= a < end]
    need(address == start + h.value and end == start + code.size,
         "JPEG handler does not cover the whole reviewed code range")
    checked_handler(coff, h, pe, address)
    _prologue(pe, coff, primary, va, h, address, trusted)
    stop, unit, method = ranges[va]
    need(unit == "CDSJpegImage" and name.startswith("?" + method.split("::")[-1] + "@"),
         "Wrong JPEG parent range")
    fi, = [f for f in infos if any(va <= c["addressOfHandler"] < stop
                                   for t in f["tryMap"] for c in t["handlers"])]
    block, = fi["tryMap"]
    record, = block["handlers"]
    need(record["pType"] == trusted[EXCEPTION], "Wrong JPEG catch type")
    base = fi["va"] - x.value
    diagnostic = _catch(coff, primary, data, name, va, base, record)

    eh.prove_cleanups(code, h, data)
    refs = list(eh.sites(code))
    need(sum(r.symbol == x for r in refs) == 1
         and all(r.symbol == coff.symbol(r.symbol.name) for r in refs)
         and all(s.storage == 2 and s.type == 32 and not s.aux and not s.value
                 and (s.section > 0 if s.name == DESTRUCTOR else s.section == 0)
                 for s in (r.symbol for r in refs) if s != x),
         "Invalid JPEG FuncInfo relocation")
    actions = [s for s in code.symbols if s.name.startswith("__unwindfunclet$")]
    edges = [r for r in data.relocations if r.symbol in actions]
    need([(base + r.offset, start + r.symbol.value) for r in edges] ==
         [(u["va"] + 4, u["action"]) for u in fi["unwindMap"] if u["action"]]
         and all(r.type == 6 and not r.addend for r in edges)
         and all(s.name.startswith("__unwindfunclet$" + name + "$")
                 and s.storage == 3 and s.type == 32 and not s.aux for s in actions)
         and [r.symbol.name for r in refs if r.offset < h.value] == [DESTRUCTOR] * len(actions),
         "Wrong JPEG cleanup action")
    eh.route_handler(code, h, x, address, pe, [fi], trusted)
    text, _ = eh.exact(code, start, {data.index: base}, trusted)
    need(text == pe.read(start, code.size, True), "JPEG handler code mismatch")
    return dict(owner=name, handler=address, code_va=start, code_size=code.size,
                funcinfo=fi["va"], **diagnostic)


def verify(rows, objects, pe=None):
    """Use source-keyed COFF bytes or a source callback and the pinned retail PE."""
    pe = PEReader(leaf.reference_image()) if pe is None else pe
    need(pe.data == leaf.reference_image(), "Expected the retail image")
    infos = list(iter_func_infos(pe))
    ranges = image_ranges.reviewed()
    rows = eh.engine_rows(rows)
    wanted = {va: r for va, r in rows.items()
              if r["symbol"] == DESTRUCTOR or CALLERS.keys() & r["bindings"].keys()}
    need(all(eh.number(r["va"]) == va for va, r in wanted.items()), "Wrong JPEG input address")
    try:
        sources = {SOURCE} | {r["source"] for r in wanted.values()}
        units = {s: objects(s) if callable(objects) else objects[s] for s in sources}
        need(all(units.values()), "Missing JPEG object evidence")
        raw = units[SOURCE]
        coff = eh.parsed(raw)
        trusted = eh.verified_bindings()
        trusted[EXCEPTION] = eh.locate_catch(raw, EXCEPTION)
        dtor, = [r for r in wanted.values() if r["symbol"] == DESTRUCTOR]
        eh.verified_parent(units[dtor["source"]], dtor)
        eh.verified_parent(raw, dtor)  # The cleanup calls a local inline copy.
        trusted[DESTRUCTOR] = eh.number(dtor["va"])
        results = {}
        for name, caller in CALLERS.items():
            callers = [r for r in wanted.values() if name in r["bindings"]]
            need(sum(r["symbol"] == caller and r["source"] == SOURCE for r in callers) == 1,
                 "Missing JPEG caller " + caller)
            va = _caller_address(name, SOURCE, callers, units)
            need(va not in results, "Duplicate JPEG parent")
            proof = _section(pe, infos, coff, name, va, ranges, trusted)
            if va in rows:
                row = rows[va]
                need(eh.number(row["va"]) == va and row["source"] == SOURCE
                     and row["symbol"] == name and va + row["size"] == ranges[va][0],
                     "Wrong JPEG parent " + name)
                # The inline catch now belongs to a verified parent. Resolve
                # its actual COFF label through the entire associated EH pair.
                pair = eh.verify_owner(raw, row, trusted)
                need(pair["status"] == "exact", f"JPEG EH mismatch at {va:#x}: {pair['reason']}")
                need(proof["catch_rebuilt"] == proof["catch_retail"], "Wrong JPEG catch " + name)
            results[va] = proof
        return results
    except (KeyError, IndexError, struct.error) as error:
        raise ValueError(f"Incomplete JPEG handler evidence: {error}") from error


def code_sections(rows, objects, reserved):
    """Return only independent code, giving full EH pairs precedence."""
    proofs = verify(rows, objects)
    sections = []
    for parent, proof in proofs.items():
        start, size = proof["code_va"], proof["code_size"]
        paired = parent in rows
        for item in reserved:
            lo = check_matches.number(item["va"])
            if lo < start + size and start < lo + item["size"]:
                need(item.get("kind") == ".text$x" and lo == start and item["size"] == size,
                     f"Overlapping JPEG proof at {start:#x}")
                paired = True
        if not paired:
            sections.append(dict(va=start, size=size, kind=".text$x", parent=parent,
                                 catch_rebuilt=proof["catch_rebuilt"], catch_retail=proof["catch_retail"]))
    return sections


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--build-dir", type=Path, default=leaf.ROOT / "build/native")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args()

    def object_bytes(source):
        return (args.build_dir / Path(source).with_suffix(".obj").name).read_bytes()

    report = verify(check_matches.submissions(), object_bytes)
    if args.json:
        print(json.dumps(report))
    else:
        for va, proof in report.items():
            print(f"{va:#x} .text$x {proof['code_va']:#x} exact ({proof['code_size']} bytes), "
                  f"catch at {proof['catch_site']:#x} rebuilt {proof['catch_rebuilt']:#x}, "
                  f"retail {proof['catch_retail']:#x}")
