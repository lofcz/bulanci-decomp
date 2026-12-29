"""Audit complete VC8 RTTI graphs and vftables from verified full units."""

import argparse
import json
import struct
from collections import Counter

import verify_crt
from eh import bmp
from eh.coff import MetadataDefinitions, parse
from eh.owners import verify_owners
from eh.pe_rtti import build_index
from eh.rtti import verify_hierarchy, verify_rtti
from eh.throw_map import read, regions, word
from eh.vtables import extract
from verify_eh import engine_rows, need, number


def _purecall():
    rows = [r for r in verify_crt.load_records() if r["symbol"] == "__purecall"]
    need(len(rows) == 1, "missing or ambiguous CRT __purecall")
    sections = verify_crt.verify_all(records=rows)["sections"]
    need(
        len(sections) == 1
        and sections[0]["symbol"] == "__purecall"
        and sections[0]["kind"] == "code"
        and sections[0]["symbol_offset"] == 0,
        "invalid CRT __purecall entry",
    )
    return sections[0]["va"]


def _anchors(index):
    """Match the decorated hierarchy and vfptr displacement, never slot contents."""
    hierarchies = {}
    for va, record in index["hierarchies"].items():
        root = index["bases"][record["bases"][0]]
        name = index["types"][root["type"]]["name"]
        symbol = "??_R3" + name[4:] + "8"
        need(symbol not in hierarchies, "ambiguous hierarchy " + symbol)
        hierarchies[symbol] = va
    tables = {}
    for record in index["vtables"].values():
        key = record["hierarchy"], record["offset"]
        need(key not in tables, "ambiguous PE locator")
        tables[key] = record
    return hierarchies, tables


def _slots(coff, table, anchor, trusted, fallbacks, folded):
    """The PE supplies comparisons only. Never infer a slot binding from a pointer."""
    base = anchor["va"] - table.offset
    original = read(base, table.size)
    text, code = regions()[b".text"]

    def executable(address):
        return text <= address < text + len(code)

    fixed = bytearray(coff.sections[table.section].data)
    struct.pack_into("<I", fixed, 0, anchor["locator"])
    unknown = []
    conflicts = []
    weak_slots = {}
    folded_slots = {}
    for slot in table.slots:
        site = table.offset + slot.offset
        actual = word(original, site)
        target = slot.target
        if target in folded:
            peer = folded[target]
            default = "??_G" + target[4:] if peer.startswith("??_G") else None
            if slot.fallback == default:
                target = peer
                folded_slots[slot.offset] = peer
        if slot.fallback and fallbacks.get(target) == slot.fallback:
            target = slot.fallback
            weak_slots[slot.offset] = target
        if target not in trusted:
            unknown.append(slot.target)
            continue
        expected = trusted[target]
        if expected != actual or not executable(expected):
            conflicts.append(
                {
                    "offset": slot.offset,
                    "symbol": slot.target,
                    "expected": expected,
                    "actual": actual,
                }
            )
        struct.pack_into("<I", fixed, site, expected)
    # A pointer run can disqualify an extent, never authorize one.
    extent = all(executable(word(original, i)) for i in range(table.offset, table.size, 4))
    extent = extent and not executable(word(read(base + table.size, 4)))
    return {
        "complete": extent and not unknown and not conflicts and fixed == original,
        "unknown": unknown,
        "weak_slots": weak_slots,
        "folded_slots": folded_slots,
        "conflicts": conflicts,
        "extent": extent,
    }


def _unique(nodes, reserved):
    """Collapse identical metadata shared across TUs. Reject conflicting identities."""
    excluded = [(number(r["va"]), number(r["size"])) for r in reserved]
    by_name = {}
    for node in nodes:
        key = node["symbol"]
        entry = {k: node[k] for k in ("symbol", "kind", "va", "size")}
        need(node["verified"] and by_name.setdefault(key, entry) == entry, "inconsistent " + key)
    ordered = sorted(by_name.values(), key=lambda x: x["va"])
    prior = 0
    sections = []
    for entry in ordered:
        va = entry["va"]
        end = va + entry["size"]
        need(va >= prior and end > va, "overlapping RTTI records")
        prior = end
        if not any(start < end and va < start + size for start, size in excluded):
            sections.append(entry)
    return sections


def _conflicts(units):
    """A differing COMDAT disqualifies every graph using it, in either TU order."""
    definitions = MetadataDefinitions("??_R", "??_7")
    for obj in units:
        definitions.collect(parse(obj))
    return definitions.conflicts


def verify_all(rows, objects, trusted=None, *, reserved=()):
    """Use checker-passed rows keyed by int VA and full object bytes by source.

    Optional trusted names are independently approved external functions.
    Pass earlier coverage (e.g. EH sections) in reserved to prevent double credit.
    Only entire exact hierarchy or locator graphs and their exact tables contribute.
    """
    rows = engine_rows(rows)
    sources = sorted({r["source"] for r in rows.values()})
    try:
        objects = {src: objects(src) if callable(objects) else objects[src] for src in sources}
    except (OSError, KeyError) as error:
        raise ValueError("missing compiled unit") from error
    approved = dict(trusted or {})
    purecall = _purecall()
    need(number(approved.setdefault("__purecall", purecall)) == purecall, "conflicting __purecall")
    index = build_index()
    chds, anchors = _anchors(index)
    results = {}
    graphs = {}
    conflicts = _conflicts(objects[src] for src in sources)

    def anchor_for(table):
        root = "??_R3" + table.name[4:].rsplit("6B", 1)[0] + "8"
        return anchors.get((chds.get(root), table.object_offset))

    def table_address(table):
        anchor = anchor_for(table)
        if anchor and table.name not in conflicts and table.locator not in conflicts:
            return anchor["va"]
        return None

    bindings, constraints, fallbacks, folded = verify_owners(
        rows, objects, approved, table_address=table_address
    )
    bmp_targets = {}
    if bmp.SOURCE in objects:
        bmp_targets = bmp.identify(parse(objects[bmp.SOURCE]), rows, bindings)
        for method, address in bmp_targets.items():
            need(bindings.get(method, address) == address, "conflicting BMP stream method")

    def check_graph(nodes):
        for node in nodes:
            if node["symbol"] in conflicts:
                raise ValueError("inconsistent metadata definitions " + node["symbol"])

    sections = []
    mapped = set()
    for source in sources:
        coff = parse(objects[source])
        for sym in coff.symbols.values():
            if sym.section <= 0 or not sym.name.startswith("??_R3"):
                continue
            proof = graphs.setdefault(sym.name, {"status": "blocked", "sources": []})
            proof["sources"].append(source)
            if sym.name not in chds:
                proof["reason"] = "no PE hierarchy"
                continue
            try:
                nodes = verify_hierarchy(coff, sym.name, chds[sym.name], constraints)
                check_graph(nodes)
            except ValueError as exc:
                need(proof["status"] != "exact", "inconsistent hierarchy " + sym.name)
                proof["reason"] = str(exc)
            else:
                need("reason" not in proof, "inconsistent hierarchy " + sym.name)
                proof.update(status="exact", va=chds[sym.name])
                sections.extend(nodes)
        for table in extract(coff):
            name = table.name
            if name in results:
                results[name]["sources"].append(source)
            else:
                results[name] = {"status": "blocked", "sources": [source]}
            proof = results[name]
            if name in conflicts:
                proof["reason"] = "inconsistent metadata definitions " + name
                continue
            anchor = anchor_for(table)
            if anchor is None:
                proof["reason"] = "no PE locator"
                continue
            va = anchor["va"]
            if constraints.get(name, va) != va:
                proof["reason"] = "parent vftable binding disagrees with PE locator"
                continue
            mapped.add(va)
            targets = bindings
            if name == bmp.TABLE and bmp_targets:
                # Local to this comparison. The method bodies remain open.
                proof["call_graph_targets"] = bmp_targets
                targets = bindings | bmp_targets
            detail = _slots(coff, table, anchor, targets, fallbacks, folded)
            need(proof.setdefault("slots", detail) == detail, "inconsistent slots " + name)
            proof["va"] = va
            try:
                nodes = verify_rtti(coff, table.locator, anchor["locator"], constraints)
                check_graph(nodes)
            except ValueError as exc:
                need("locator" not in proof, "inconsistent locator " + name)
                proof["reason"] = str(exc)
                continue
            need("reason" not in proof, "inconsistent locator " + name)
            proof["locator"] = anchor["locator"]
            sections.extend(nodes)
            if detail["complete"]:
                proof["status"] = "exact"
                sections.append(
                    {
                        "verified": True,
                        "va": va - table.offset,
                        "size": table.size,
                        "symbol": name,
                        "kind": "vftable",
                    }
                )
            else:
                proof["status"] = "locator_only"
    unique = _unique(sections, tuple(reserved))
    summary = {
        "units": len(sources),
        "owners": len(bindings.keys() - approved.keys()),
        "tables": len(results),
        "mapped": len(mapped),
        "statuses": Counter(r["status"] for r in results.values()),
        "hierarchies": Counter(r["status"] for r in graphs.values()),
        "conflicts": sum(len(r.get("slots", {}).get("conflicts", [])) for r in results.values()),
    }
    missing = {va: r["name"] for va, r in index["vtables"].items() if va not in mapped}
    return {
        "summary": summary,
        "conflicting_definitions": sorted(conflicts),
        "tables": results,
        "table_bindings": {
            entry["symbol"]: results[entry["symbol"]]["va"]
            for entry in unique if entry["kind"] == "vftable"
        },
        "hierarchies": graphs,
        "unmapped": missing,
        "sections": unique,
        "data_bytes": sum(r["size"] for r in unique),
    }


def link_layout(report):
    """Export section addresses only. The linker resolves fresh COFF relocations."""
    need(report["sections"] and not report["conflicting_definitions"] and
         all(item["status"] == "exact" for group in ("tables", "hierarchies")
             for item in report[group].values()),
         "incomplete RTTI proof")
    return [dict(va=f"{r['va']:#010x}", symbol=r["symbol"]) for r in report["sections"]]


def main():
    import check_matches

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--live", action="store_true", help="include local ledgers")
    parser.add_argument("--jobs", type=int, default=4)
    parser.add_argument("--json", action="store_true", help="print graph and slot diagnostics")
    parser.add_argument("--write-link-layout", action="store_true",
                        help="record verified VC8 RTTI and vftable section placements")
    args = parser.parse_args()
    rows = engine_rows(check_matches.submissions(args.live))
    objects = {}
    errors = check_matches.verify(rows, args.jobs, objects=objects)
    passed = {va: r for va, r in rows.items() if va not in errors}
    result = verify_all(passed, objects)
    if args.write_link_layout:
        from pe_rtti import LAYOUT

        need(not args.live and not errors, "export requires a clean RTTI verification")
        records = link_layout(result)
        check_matches.atomic_write(LAYOUT, "".join(json.dumps(r, separators=(",", ":")) + "\n" for r in records))
    if args.json:
        print(json.dumps(result))
    else:
        s = result["summary"]
        print(
            f"{len(passed)}/{len(rows)} parents passed, {s['mapped']}/{s['tables']} tables located, "
            f"{s['statuses']['exact']} exact, {s['conflicts']} slot conflicts"
        )
        print(
            f"{s['hierarchies']['exact']} exact hierarchies, {len(result['sections'])} unique sections, "
            f"{result['data_bytes']} data bytes"
        )
    return int(bool(errors))


if __name__ == "__main__":
    raise SystemExit(main())
