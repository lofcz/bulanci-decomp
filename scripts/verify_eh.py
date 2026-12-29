"""VC8 verifier. No opcode decoding or target extraction from PE code."""

import argparse
import json
import re
import struct
from collections import Counter, defaultdict
from functools import lru_cache

import match_leaf as leaf
from eh.coff import MetadataDefinitions, parse
from eh.destructors import folds
from eh.funcinfo import PEReader, iter_func_infos
from eh.handlers import audit, checked_handler
from eh.runtime import archive_helpers, verified_bindings
from eh.throw_map import locate_catch, locate_throw


def need(ok, reason):
    if not ok:
        raise ValueError(reason)


def number(v):
    n = int(v, 0) if isinstance(v, str) else v
    need(type(n) is int and 0 < n <= 0xFFFFFFFF, "invalid address")
    return n


@lru_cache(maxsize=1)
def image():
    reader = PEReader(leaf.reference_image())
    return reader, list(iter_func_infos(reader))


@lru_cache(maxsize=2)
def parsed(obj):
    return parse(obj)


def owner_symbol(c, name):
    # VC8 emits an undefined scalar dtor as a weak external's fallback
    # as well as a single definition. The definition alone owns a section.
    symbols = c.find(name)
    if len(symbols) == 1:
        return symbols[0]
    definitions = [s for s in symbols if s.section > 0]
    need(len(symbols) == 2 and len(definitions) == 1 and name.startswith("??_G"), "ambiguous owner")
    decl = next(s for s in symbols if s.section <= 0)
    weak = c.symbol("??_E" + name[4:])
    need(
        decl.storage == 2
        and decl.section == 0
        and decl.type == 32
        and not decl.value
        and weak.section == 0
        and weak.storage == 105
        and len(weak.aux) == 1
        and struct.unpack_from("<II", weak.aux[0]) == (decl.index, 2),
        "invalid weak fallback",
    )
    return definitions[0]


def sites(sec):
    need(sec.size == len(sec.data) and sec.size > 0 and sec.comdat, "not a complete COMDAT")
    decl = [a for a in sec.symbols if a.name == sec.name and a.storage == 3 and a.aux]
    need(
        len(decl) == 1
        and len(decl[0].aux) == 1
        and struct.unpack_from("<IH", decl[0].aux[0]) == (sec.size, len(sec.relocations)),
        "invalid section aux",
    )
    prev = -4
    for r in sorted(sec.relocations, key=lambda r: r.offset):
        need(
            r.offset >= prev + 4 and r.offset + 4 <= sec.size, "overlapping or truncated relocation"
        )
        need(r.type in (6, 20), "unsupported relocation")
        prev = r.offset
        yield r


def exact(sec, base, bases, trusted):
    out = bytearray(sec.data)
    externals = {}
    for rel in sites(sec):
        s = rel.symbol
        if s.section in bases:
            target = bases[s.section] + s.value
            if s.name in trusted:
                need(trusted[s.name] == target, "conflicting local " + s.name)
        else:
            need(s.storage == 2 and s.name in trusted, "untrusted " + s.name)
            target = externals[s.name] = number(trusted[s.name])
        leaf.relocate(out, base, rel.offset, rel.type, target)
    return bytes(out), externals


def table_edges(fi):
    """Pointer-bearing fields only. An xdata reloc must describe each non-null pointer."""
    v = fi["va"]
    need(not fi["ipMap"] and not fi["esTypeList"], "unsupported IP or ES table")
    fields = {}
    spans = [(v, 36)]

    def edge(site, name, target):
        if target:
            fields[site] = (name, target)

    edge(v + 8, "__unwindtable$", fi["pUnwindMap"])
    edge(v + 16, "__tryblocktable$", fi["pTryBlockMap"])
    for u in fi["unwindMap"]:
        spans.append((u["va"], 8))
        edge(u["va"] + 4, "__unwindfunclet$", u["action"])
    for t in fi["tryMap"]:
        spans.append((t["va"], 20))
        edge(t["va"] + 16, "__catchsym$", t["pHandlerArray"])
        for h in t["handlers"]:
            spans.append((h["va"], 16))
            edge(h["va"] + 4, "??_R0", h["pType"])
            edge(h["va"] + 12, "__catch$", h["addressOfHandler"])
    return fields, spans


def prove_tables(fi, off, sec, owner, primary, code, bases, trusted):
    base = fi["va"] - off
    fields, spans = table_edges(fi)
    cursor = base
    for start, length in sorted(set(spans)):
        need(start == cursor, "non-contiguous or foreign FuncInfo fields")
        cursor += length
    need(cursor == base + sec.size, "partial FuncInfo section")
    for r in sites(sec):
        need(r.type == 6 and not r.addend, "invalid xdata relocation")
        kind, ptr = fields.pop(base + r.offset, ("", 0))
        need(kind and r.symbol.name.startswith(kind), "invalid xdata pointer role")
        if kind != "??_R0":
            tag = kind + owner
            suffix = r.symbol.name[len(tag) :]
            indexed = kind in ("__unwindfunclet$", "__catchsym$", "__catch$")
            need(
                r.symbol.name.startswith(tag)
                and (re.fullmatch(r"\$[0-9]+", suffix) if indexed else not suffix),
                "foreign EH child",
            )
            # A matching relocated VA alone cannot distinguish a real child
            # from an out-of-range label in a different associated section.
            target = {"__catch$": primary, "__unwindfunclet$": code}.get(kind, sec)
            sym = r.symbol
            need(
                sym.section == target.index
                and sym.storage == 3 and not sym.aux
                and sym.type == (0 if target is sec else 32)
                and sym.value < target.size
                and bases[sym.section] + sym.value == ptr,
                "invalid EH child section",
            )
        else:
            need(trusted.get(r.symbol.name) == ptr, "untrusted " + r.symbol.name)
    need(not fields, "missing xdata relocation")


def prove_cleanups(code, handler, data):
    """Require one complete call per VC8 unwind action, including array cleanup."""
    actions = [s for s in code.symbols if s.name.startswith("__unwindfunclet$")]
    referenced = {r.symbol for r in data.relocations if r.symbol.name.startswith("__unwindfunclet$")}
    need(set(actions) == referenced, "orphan or missing unwind action")
    starts = sorted(s.value for s in actions) + [handler.value]
    need(starts[0] == 0, "unowned EH code prefix")
    calls = [r for r in sites(code) if r.offset < handler.value]
    for start, end in zip(starts, starts[1:]):
        refs = [r for r in calls if start <= r.offset < end]
        need(
            [r.type for r in refs] in ([20], [6, 20])
            and all(r.symbol.storage == 2 and not r.addend and r.offset + 4 <= end for r in refs),
            "invalid cleanup relocation",
        )
        if len(refs) == 2:
            need(
                refs[0].symbol.name.startswith("??1")
                and refs[1].symbol.name == "??_M@YGXPAXIHP6EX0@Z@Z",
                "invalid array destructor callback",
            )


def verify_owner(obj, row, trusted, *, conflicts=()):
    """Use one normalized, previously verified row. Only caller-approved external VAs."""
    ans = {"status": "blocked", "sections": [], "reason": "", "owner": row["symbol"], "va": row["va"]}
    try:
        _verify(obj, row, trusted, ans, conflicts)
    except (ValueError, KeyError, IndexError, struct.error, OverflowError, TypeError) as e:
        ans["reason"] = str(e)
    return ans


def _verify(obj, row, trusted, ans, conflicts):
    va = number(row["va"])
    name = row["symbol"]
    bind = {k: number(v) for k, v in row["bindings"].items()}
    _, expected = leaf.function(obj, va, name, bind)
    need(
        len(expected) == row["size"] and expected == leaf.original(va, row["size"]),
        "parent mismatch",
    )
    need(trusted.get(name, va) == va, "owner conflict")
    for k, v in bind.items():
        need(trusted.get(k, v) == v, "binding conflict " + k)
    _verify_pair(obj, ans, bind.get("__ehhandler$" + name), trusted, conflicts, bind)


def _verify_pair(obj, ans, h_va, trusted, conflicts, parent_bindings=None):
    """Replay both associated sections. An independent pair may not use parent code."""
    va = number(ans["va"])
    name = ans["owner"]
    c = parsed(obj)
    owner = owner_symbol(c, name)
    primary = c.sections[owner.section]
    handler_name = "__ehhandler$" + name
    info_name = "__ehfuncinfo$" + name
    children = [
        s
        for s in c.sections.values()
        if s.associative == owner.section and not s.name.startswith(".debug")
    ]
    refs = [r for r in sites(primary) if r.symbol.name.startswith("__ehhandler$")]
    if not refs and not children and h_va is None:
        ans["status"] = "none"
        return
    need(
        len(refs) == 1
        and refs[0].symbol.name == handler_name
        and refs[0].type == 6
        and not refs[0].addend
        and h_va is not None,
        "missing or invalid handler anchor",
    )
    h = c.symbol(handler_name)
    x = c.symbol(info_name)
    ans["handler"] = h_va
    need(
        len(children) == 2 and {s.index for s in children} == {h.section, x.section},
        "foreign association",
    )
    code = c.sections[h.section]
    data = c.sections[x.section]
    need(
        code.name == ".text$x"
        and data.name == ".xdata$x"
        and code.flags & 0xE0000020 == 0x60000020
        and data.flags & 0xE0000040 == 0x40000040,
        "invalid section roles",
    )
    need(
        h.type == 32
        and h.storage == 3
        and h.value < code.size
        and x.type == 0
        and x.storage == 3
        and x.value + 36 <= data.size,
        "invalid EH anchor offset",
    )
    for s in (code, data):
        for a in s.symbols:
            if a.name.startswith("__"):
                need(
                    c.symbol(a.name) == a
                    and a.value < s.size
                    and a.storage == 3
                    and a.type == (32 if s is code else 0),
                    "invalid or duplicate local symbol",
                )
        for r in sites(s):
            if r.symbol.name.startswith("__catch$"):
                need(c.symbol(r.symbol.name) == r.symbol, "ambiguous inline catch")
            if r.symbol.storage == 2:
                sym = r.symbol
                need(c.symbol(sym.name) == sym, "ambiguous external")
                if "@?A0x" in sym.name:
                    need(sym.section > 0, "undefined anonymous helper")
                need(
                    sym.section >= 0 and not sym.value and not sym.aux
                    and sym.type == (32 if s is code else 0),
                    "invalid external " + sym.name,
                )
                if s is code and sym.section:
                    body = c.sections[sym.section]
                    need(
                        body.name == ".text" and body.selection in (1, 2)
                        and body.flags & 0xE0000020 == 0x60000020
                        and [a for a in body.symbols if a.type == 32] == [sym],
                        "invalid cleanup definition " + sym.name,
                    )
    prove_cleanups(code, h, data)
    start = h_va - h.value
    need(start + code.size <= va or va + primary.size <= start, "parent/child overlap")
    reader, infos = image()
    checked_handler(c, h, reader, h_va)
    fi = route_handler(code, h, x, h_va, reader, infos, trusted)
    ans.update(funcinfo=fi["va"], actions=fi["unwindMap"], tries=fi["tryMap"])
    pos = fi["va"] - x.value
    bases = {h.section: start, x.section: pos}
    if parent_bindings is not None:
        bases[owner.section] = va
    else:
        need(not fi["tryMap"], "inline catches require a verified parent")
        for child in children:
            need(all(r.symbol.section != owner.section for r in child.relocations),
                 "reference to unverified parent")
    catches = {r.symbol.name for r in data.relocations if r.symbol.name.startswith("??_R0PAV")}
    if catches:
        need(parent_bindings is not None, "catch descriptor requires a verified parent")
        trusted = trusted.copy()
        for symbol in catches:
            need(symbol not in conflicts, "inconsistent catch descriptor " + symbol)
            address = locate_catch(obj, symbol)
            need(trusted.setdefault(symbol, address) == address, "conflicting catch descriptor")
            need(parent_bindings.get(symbol, address) == address, "parent catch conflict")
    prove_tables(fi, x.value, data, name, primary, code, bases, trusted)
    packed, drefs = exact(data, pos, bases, trusted)
    need(reader.read(pos, data.size) == packed, "xdata mismatch")
    text, crefs = exact(code, start, bases, trusted)
    need(reader.read(start, code.size, True) == text, "code mismatch")
    ans.update(
        status="exact",
        sections=[
            {"section": s.index, "kind": s.name, "va": base, "size": s.size, "verified": True, "externals": refs}
            for s, base, refs in [(code, start, crefs), (data, pos, drefs)]
        ],
    )


def route_handler(code, h, x, va, reader, infos, trusted):
    """Try independently parsed FuncInfo addresses at the COFF relocation.
    A matching suffix identifies a candidate, never a partial coverage credit.
    """
    suffix = bytearray(code.data[h.value :])
    refs = []
    for r in sites(code):
        need(not r.offset < h.value < r.offset + 4, "handler splits relocation")
        if r.offset >= h.value:
            need(not r.addend, "handler addend")
            refs.append(r)
    cookie = ("@__security_check_cookie@4", 20)
    tail = [(x.name, 6), ("___CxxFrameHandler3", 20)]
    need(
        [(r.symbol.name, r.type) for r in refs] in ([cookie] + tail, [cookie, cookie] + tail),
        "unsupported handler relocation sequence",
    )
    for r in refs:
        if r.symbol != x:
            need(r.symbol.storage == 2 and r.symbol.section == 0, "invalid handler helper")
            need(r.symbol.name in trusted, "untrusted " + r.symbol.name)
            leaf.relocate(suffix, va, r.offset - h.value, r.type, number(trusted[r.symbol.name]))
    original = reader.read(va, len(suffix), True)
    matches = []
    for info in infos:
        candidate = suffix.copy()
        leaf.relocate(candidate, va, refs[-2].offset - h.value, 6, info["va"])
        if candidate == original:
            matches.append(info)
    need(len(matches) == 1, "no unique handler and FuncInfo match")
    return matches[0]


def verified_parent(obj, r):
    va = number(r["va"])
    _, code = leaf.function(obj, va, r["symbol"], r["bindings"])
    need(code == leaf.original(va, r["size"]), "parent mismatch")
    c = parsed(obj)
    owner = owner_symbol(c, r["symbol"])
    return list(sites(c.sections[owner.section]))


def check_throws(obj, r, refs, trusted, *, conflicts=()):
    out = []
    roots = [a for a in refs if a.symbol.name.startswith("__TI")]
    if not roots:
        return out
    calls = [a for a in refs if a.symbol.name == "__CxxThrowException@8"]
    for rel in roots:
        sym = rel.symbol.name
        try:
            need(
                calls and all(a.type == 20 and not a.addend for a in calls),
                "no throw call relocation",
            )
            need(
                trusted.get("__CxxThrowException@8") == r["bindings"].get("__CxxThrowException@8")
                and "__CxxThrowException@8" in trusted,
                "untrusted throw helper",
            )
            need(
                rel.type == 6 and not rel.addend and parsed(obj).symbol(sym) == rel.symbol,
                "bad throw relocation",
            )
            graph = locate_throw(obj, sym, trusted)
            for node in graph:
                need(node["symbol"] not in conflicts, "inconsistent throw metadata " + node["symbol"])
            need(
                graph[0]["va"] == r["bindings"][sym] and graph[0]["section"] == rel.symbol.section,
                "throw root conflicts with parent",
            )
            out.append({"status": "exact", "symbol": sym, "sections": graph})
        except (ValueError, KeyError, struct.error, IndexError) as e:
            out.append({"status": "blocked", "symbol": sym, "reason": str(e), "sections": []})
    return out


def unique_sections(rows, results, throws, associated=None):
    """Deduplicate shared throw metadata. Reject overlapping graphs as a whole."""
    spans = defaultdict(set)
    proofs = {}
    associated = associated or {}
    need(not associated.keys() & rows.keys(), "duplicate EH owner")
    for va, res in (results | associated).items():
        if res["status"] == "parent_failed":
            continue
        if va in rows:
            spans[va, va + rows[va]["size"], "parent", va] = set()
        for i, proof in enumerate([res, *throws.get(va, ())]):
            if proof["status"] != "exact":
                continue
            key = (va, i)
            proofs[key] = proof
            for node in proof["sections"]:
                start = node["va"]
                identity = node["symbol"] if i else va
                spans[start, start + node["size"], node["kind"], identity].add(key)
    active = []
    rejected = set()
    for (start, end, _, _), groups in sorted(spans.items()):
        active = [(stop, owners) for stop, owners in active if stop > start]
        for _, owners in active:
            need(owners or groups, "checker supplied overlapping parents")
            rejected.update(owners)
            rejected.update(groups)
        active.append((end, groups))
    for key in rejected:
        proofs[key].update(status="blocked", sections=[], reason="overlapping interval")
    return [
        {"va": start, "size": end - start, "kind": kind}
        for (start, end, kind, _), groups in sorted(spans.items())
        if groups - rejected
    ]


def engine_rows(rows):
    """Vendor objects can reuse static names and have unrelated section layouts."""
    return {va: row for va, row in rows.items() if row["source"].startswith("src/bulanci/")}


def verify_all(rows, objects, trusted=None):
    """Pass checker-approved rows keyed by int VA and full object bytes by source
    (mapping or callback). Only independently approved external VAs may be supplied.
    The returned sections exclude parents and contain unique, exact COMDATs only.
    """
    rows = engine_rows(rows)
    trust = verified_bindings()
    trust.update(archive_helpers(rows.values()))
    for k, v in (trusted or {}).items():
        need(trust.setdefault(k, number(v)) == number(v), "trusted conflict " + k)
    by_tu = defaultdict(list)
    for va, r in rows.items():
        need(va == number(r["va"]), "wrong row key")
        by_tu[r["source"]].append(r)
    results = {}
    valid = {}
    units = {}
    definitions = MetadataDefinitions("__TI", "__CT", "??_R0")
    for src, group in by_tu.items():
        try:
            obj = objects(src) if callable(objects) else objects[src]
        except (OSError, KeyError):
            obj = None
        for r in group:
            key = number(r["va"])
            try:
                need(obj, "missing compiled unit")
                refs = verified_parent(obj, r)
                owner = owner_symbol(parsed(obj), r["symbol"])
                need(owner.storage in (2, 3) and owner.type == 32, "invalid owner")
                if owner.storage == 2:
                    need(trust.setdefault(r["symbol"], key) == key, "trusted owner conflict")
                if src not in units:
                    units[src] = obj
                    definitions.collect(parsed(obj))
                valid[key] = (obj, r, refs)
            except (ValueError, KeyError, IndexError, struct.error) as e:
                results[key] = {
                    "owner": r["symbol"],
                    "va": key,
                    "status": "parent_failed",
                    "sections": [],
                    "reason": str(e)[:140],
                }
    # Compare folded destructors only inside EH pairs. They never become
    # independent owners, throw graph bindings, or additional code coverage.
    checked = {va: r for va, (_, r, _) in valid.items()}
    aliases = folds(checked, units, trust)
    comparisons = trust | {name: trust[owner] for name, owner in aliases.items()}
    throws = {}
    for key, (obj, r, refs) in valid.items():
        results[key] = verify_owner(obj, r, comparisons, conflicts=definitions.conflicts)
        graphs = check_throws(obj, r, refs, trust, conflicts=definitions.conflicts)
        if graphs:
            throws[key] = graphs
    # An exact caller or a CodeView-backed override can anchor a registered
    # prologue. Its primary never enters rows, trust or the credited ranges.
    from eh.funclets import candidates

    associated = {}
    submitted = {r["symbol"] for r in rows.values()}
    for source, name, va, handler in candidates(checked, units, trust):
        if va in rows or name in submitted:
            continue
        need(va not in associated, "ambiguous independent EH owner")
        proof = associated[va] = {
            "status": "blocked", "sections": [], "reason": "", "owner": name,
            "source": source, "va": va,
        }
        try:
            _verify_pair(units[source], proof, handler, comparisons, definitions.conflicts)
        except (ValueError, KeyError, IndexError, struct.error, OverflowError, TypeError) as exc:
            proof["reason"] = str(exc)
    sections = unique_sections(rows, results, throws, associated)
    for result in (*results.values(), *associated.values()):
        if result["status"] == "exact":
            used = result["sections"][0]["externals"].keys() & aliases.keys()
            if used:
                result["folded"] = {name: aliases[name] for name in sorted(used)}
    code = sum(s["size"] for s in sections if s["kind"] == ".text$x")
    data = sum(s["size"] for s in sections) - code
    summary = {
        "rows": len(rows),
        "statuses": Counter(x["status"] for x in results.values()),
        "associated": Counter(x["status"] for x in associated.values()),
        "structurally_mapped": sum("funcinfo" in x for x in results.values()),
        "blocked": Counter(x["reason"] for x in results.values() if x["status"] == "blocked"),
        "throw_graphs": Counter(t["status"] for v in throws.values() for t in v),
    }
    return {
        "summary": summary,
        "conflicting_definitions": sorted(definitions.conflicts),
        "rows": results,
        "associated": associated,
        "throws": throws,
        "sections": sections,
        "code_bytes": code,
        "data_bytes": data,
    }


def link_layout(rows, result):
    """Export placements and unresolved external symbols from complete proofs only."""
    from eh.throw_map import type_info_vtable
    from pe_eh import symbol_key

    need(rows.keys() == result["rows"].keys() and not result["associated"]
         and not result["conflicting_definitions"], "incomplete EH owner set")
    pairs = []
    metadata = {}
    externals = {"??_7type_info@@6B@": type_info_vtable()}
    selected = set()
    for va, row in sorted(rows.items()):
        proof = result["rows"][va]
        name, source = row["symbol"], row["source"]
        if "__ehhandler$" + name in row["bindings"]:
            need(proof["status"] == "exact" and proof["owner"] == name, f"unverified EH owner {va:#x}")
            code, data = proof["sections"]
            pairs.append(dict(parent=f"{va:#010x}", code=f"{code['va']:#010x}", data=f"{data['va']:#010x}"))
            for section in (code, data):
                selected.add((section["va"], section["size"], section["kind"]))
                for symbol, address in section["externals"].items():
                    key = symbol_key(source, symbol)
                    need(externals.setdefault(key, address) == address, "ambiguous EH external " + key)
        else:
            need(proof["status"] == "none", f"unverified parent {va:#x}")
        for graph in result["throws"].get(va, ()):
            need(graph["status"] == "exact", "unverified throw graph")
            for node in graph["sections"]:
                selected.add((node["va"], node["size"], node["kind"]))
                record = dict(source=source, symbol=node["symbol"], va=f"{node['va']:#010x}")
                prior = metadata.setdefault(node["symbol"], record)
                need(prior["va"] == record["va"], "ambiguous throw record " + node["symbol"])
    need(selected == {(s["va"], s["size"], s["kind"]) for s in result["sections"]},
         "incomplete EH section set")
    # Most targets are already placed functions. Shared TypeDescriptors
    # can also be the exception type named in a parent's catch table.
    placed = {row["symbol"]: va for va, row in rows.items()}
    placed.update((name, number(record["va"])) for name, record in metadata.items())
    records = pairs + sorted(metadata.values(), key=lambda r: r["va"])
    for name, va in sorted(externals.items()):
        if name in placed:
            need(placed[name] == va, "conflicting EH binding " + name)
        else:
            records.append(dict(symbol=name, va=f"{va:#010x}"))
    return records


def main():
    import check_matches

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--live", action="store_true", help="include local ledgers")
    parser.add_argument("--rtti", action="store_true", help="verify full vftables for cleanup comparisons")
    parser.add_argument("--jobs", type=int, default=4)
    parser.add_argument("--json", action="store_true", help="print full details")
    parser.add_argument("--write-link-layout", action="store_true",
                        help="record verified VC8 exception placements for the fixed linker")
    args = parser.parse_args()
    rows = engine_rows(check_matches.submissions(args.live))
    objects = {}
    errors = check_matches.verify(rows, args.jobs, objects=objects)
    passed = {k: r for k, r in rows.items() if k not in errors}
    trusted = {}
    if args.rtti:
        import verify_rtti

        trusted = verify_rtti.verify_all(passed, objects)["table_bindings"]
    result = verify_all(passed, objects, trusted)
    if args.write_link_layout:
        from pe_eh import LAYOUT

        need(args.rtti and not args.live and not errors, "export requires a clean --rtti verification")
        records = link_layout(passed, result)
        check_matches.atomic_write(LAYOUT, "".join(json.dumps(r, separators=(",", ":")) + "\n" for r in records))
    summary = result["summary"]
    summary.update(audit(image()[0], result, passed))
    if args.json:
        print(json.dumps(result))
    else:
        print(
            f"{len(passed)}/{len(rows)} parents passed, {summary['structurally_mapped']} mapped, "
            f"{summary['statuses']['exact']} exact EH pairs, "
            f"{summary['associated']['exact']} independently verified pairs, "
            f"{summary['throw_graphs']['exact']} exact throw graphs"
        )
        print(
            f"{len(result['sections'])} unique sections, {result['code_bytes']} code bytes, {result['data_bytes']} data bytes"
        )
        total = summary["safe_seh_count"]
        missing = summary["safe_seh_missing"]
        print(
            f"{total - len(missing)}/{total} SafeSEH registrations verified "
            f"({summary['safe_seh_engine']} engine, {summary['safe_seh_crt']} CRT)"
        )
        if missing:
            print("Unverified handler VAs", *(f"{va:#x}" for va in missing))
    return int(bool(errors or summary["statuses"]["parent_failed"]))


if __name__ == "__main__":
    raise SystemExit(main())
