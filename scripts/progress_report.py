"""Generate decomp.dev's Objdiff report from a verified fixed-layout build.

The original stripped PE and the rebuilt PE have no symbol tables. Use the
same recovered section boundaries and names for both, reading each side's
bytes from its own file. Linker padding and the resource pack are outside
the reported object contributions. The whole-file check includes both.
"""
import argparse
from collections import Counter, defaultdict
from dataclasses import dataclass
import json
import os
from pathlib import Path
import struct
import subprocess
import sys

import build_game
import check_matches
from eh.coff import parse
from eh.funcinfo import PEReader
import match_leaf
import pe_eh
import pe_globals
import pe_header
import pe_initializers
import pe_link
import pe_sdk
import verify_crt


ROOT = build_game.ROOT
OUTPUT = ROOT / "report.json"
PROJECT = ROOT / "build/report"
CATEGORIES = {
    "Game code": "Game and engine",
    "codecs": "Source-built codecs",
    "generated": "VC8 compiler output",
    "crt": "VC8 static library",
    "sdk": "Windows and DirectX SDKs",
}
FLAGS = {".text": 0x60000020, ".rdata": 0x40000040, ".data": 0xc0000040}


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


@dataclass(frozen=True)
class Span:
    va: int
    size: int
    symbol: str
    section: str
    entry: int


def functions(section):
    """Keep local function symbols. An inline catch stays with its parent."""
    return sorted((s.value, s.name) for s in section.symbols
                  if s.type == 0x20 and not s.name.startswith("__catch$"))


def owners(objects, entries):
    """Look up input paths and the symbols inside multi-function sections."""
    paths = {va: row["source"] for va, row in entries.items()}
    for row in pe_initializers.records("codec_data.jsonl"):
        paths[int(row["va"], 0)] = row["source"]
    for va, _, _, src in pe_globals.definitions(objects):
        paths[va] = src

    labels = {va: functions(section) for va, _, section, _ in verify_crt.linked_sections()
              if section.flags & 0x20}
    parents = defaultdict(list)
    for record in map(json.loads, pe_eh.LAYOUT.read_text().splitlines()):
        if "parent" in record:
            row = entries[int(record["parent"], 0)]
            parents[row["source"]].append((int(record["code"], 0), row["symbol"]))
    for path, methods in parents.items():
        obj = parse(objects[path])
        for va, name in methods:
            handler = obj.symbol(pe_eh.HANDLER + name)
            labels[va] = functions(obj.sections[handler.section])
    return paths, labels


def split(contribution, labels):
    va, data, group, name = contribution
    end = va + len(data)
    # DirectInput stores a 4 KiB keyboard descriptor array in executable
    # storage. Only the SDK's three import jumps are functions.
    if group == "sdk" and (va, name) not in pe_sdk.THUNKS:
        yield Span(va, len(data), name, ".rdata", va)
    elif va >= pe_header.IMAGE_BASE + pe_header.RDATA.rva:
        section = ".data" if va >= pe_header.IMAGE_BASE + pe_header.DATA.rva else ".rdata"
        yield Span(va, len(data), name, section, va)
    else:
        symbols = labels[va] if group in ("eh", "crt") else [(0, name)]
        require(symbols, f"unlabelled code at {va:#x}")
        for i, (offset, symbol) in enumerate(symbols):
            # strchr.obj has a private return block before its public entry.
            # Include that prefix in the extent and preserve the true entry VA.
            start = va + offset if i else va
            stop = va + symbols[i + 1][0] if i + 1 < len(symbols) else end
            require(start <= va + offset < stop <= end, f"bad function extent for {symbol}")
            yield Span(start, stop - start, symbol, ".text", va + offset)


def collect(objects, rebuilt):
    entries = check_matches.submissions()
    paths, labels = owners(objects, entries)
    units = defaultdict(list)
    info = {}
    cursor = 0
    for block in sorted(pe_link.inputs(objects), key=lambda x: x.va):
        va, data, group, name = block
        require(va >= cursor, f"overlapping contributions at {va:#x}")
        cursor = va + len(data)
        code = va < pe_header.IMAGE_BASE + pe_header.RDATA.rva
        require(rebuilt.read(va, len(data), code) == data, f"stale link at {va:#x} ({name})")
        src = paths.get(va)
        if src:
            game = src.startswith("src/")
            unit = Path(src).with_suffix("").as_posix().removeprefix("src/")
            category = "Game code" if game else "codecs"
        elif group in ("crt", "sdk"):
            unit, category = "libraries/" + group, group
        else:
            require(group in ("rtti", "eh", "seh") or name == ".CRT$XCU",
                    f"missing owner for {name} at {va:#x}")
            unit, category = "generated/" + group, "generated"
        require(info.setdefault(unit, (category, src)) == (category, src), "ambiguous unit " + unit)
        units[unit].extend(split(block, labels))
    return units, info


def coff(spans, image):
    """Pack independent linked ranges into i386 COFF sections for Objdiff."""
    selected = {span.section for span in spans}
    sections = {name: bytearray() for name in FLAGS if name in selected}
    numbers = {name: i for i, name in enumerate(sections, 1)}
    symbols = bytearray()
    strings = bytearray(4)
    for span in spans:
        section = sections[span.section]
        # Objdiff also needs data symbols to compare the contents of .rdata
        # and .data. Without them an empty comparison can inherit completion.
        kind = 0x20 if span.section == ".text" else 0
        symbols.extend(struct.pack("<IIIhHBB", 0, len(strings), len(section),
                                   numbers[span.section], kind, 2, 0))
        strings.extend(span.symbol.encode("ascii") + b"\0")
        code = span.va < pe_header.IMAGE_BASE + pe_header.RDATA.rva
        section.extend(image.read(span.va, span.size, code))
    headers, contents = bytearray(), bytearray()
    start = 20 + 40 * len(sections)
    for name, data in sections.items():
        headers.extend(struct.pack("<8s8xII12xI", name.encode(), len(data),
                                   start + len(contents), FLAGS[name]))
        contents.extend(data)
    struct.pack_into("<I", strings, 0, len(strings))
    header = struct.pack("<HHIIIHH", 0x14c, len(sections), 0, start + len(contents),
                         len(symbols) // 18, 0, 0x101)
    return header + headers + contents + symbols + strings


def project(units, info, reference, rebuilt):
    config = dict(build_target=False, build_base=False, units=[],
                  progress_categories=[dict(id=k, name=v) for k, v in CATEGORIES.items()])
    for unit, spans in sorted(units.items()):
        category, src = info[unit]
        metadata = dict(progress_categories=[category])
        if src:
            metadata["source_path"] = src
        if category == "generated":
            metadata["auto_generated"] = True
        record = dict(name=unit, metadata=metadata)
        for side, image in (("target", reference), ("base", rebuilt)):
            path = PROJECT / side / (unit + ".obj")
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(coff(spans, image))
            record[side + "_path"] = path.relative_to(PROJECT).as_posix()
        config["units"].append(record)
    return config


def compare(cli, config):
    (PROJECT / "objdiff.json").write_text(json.dumps(config, indent=2) + "\n")
    command = ["wine"] if os.name != "nt" and cli.suffix.lower() == ".exe" else []
    subprocess.run([*command, str(cli), "report", "generate", "-o", "report.json",
                    "-f", "json-pretty"], cwd=PROJECT, check=True, env=build_game.build_environment())
    return json.loads((PROJECT / "report.json").read_text(encoding="utf-8"))


def add_addresses(report, units):
    """Keep Objdiff's section offsets and populate the optional PE entry VAs."""
    require(len(units) == len(report["units"]), "Objdiff skipped a report unit")
    for unit in report["units"]:
        spans = units[unit["name"]]
        sections = Counter()
        symbols = {}
        for span in spans:
            if span.section == ".text":
                # Objdiff 3.7.1 hides __unwind* labels. Their bytes remain
                # part of the compared .text section on both sides.
                if not span.symbol.startswith("__unwind"):
                    symbols[sections[".text"]] = span
            sections[span.section] += span.size
        require(sections == {s["name"]: int(s["size"]) for s in unit["sections"]},
                f"section size mismatch in {unit['name']}")
        for fn in unit.get("functions", []):
            span = symbols.pop(int(fn["address"]))
            require(span.symbol == fn["name"] and span.size == int(fn["size"]),
                    "Objdiff disagrees with function extent for " + fn["name"])
            fn.setdefault("metadata", {})["virtual_address"] = str(span.entry)
        require(not symbols, f"unreported functions in {unit['name']}")


def check_measures(label, measures, totals):
    for kind in ("code", "data", "functions", "units"):
        expected = totals[kind]
        for prefix in ("total", "matched", "complete"):
            if (prefix, kind) in (("matched", "units"), ("complete", "functions")):
                continue
            field = f"{prefix}_{kind}"
            require(int(measures.get(field, 0)) == expected, f"{label}: incorrect {field}")
            if prefix != "total" and kind != "units":
                require(measures[field + "_percent"] == 100, f"{label}: incomplete {field}")
    require(measures["fuzzy_match_percent"] == 100, f"{label}: incomplete comparison")


def validate(report):
    """Offline pre-upload check. Does not require Wine, build outputs or the SDK."""
    require(report["version"] == 2, "expected Objdiff report v2")
    entries = check_matches.submissions()
    sources = {r["source"] for r in entries.values()}
    sources.update(r["source"] for r in pe_initializers.records("codec_data.jsonl"))
    expected = {Path(src).with_suffix("").as_posix().removeprefix("src/"):
                ("Game code" if src.startswith("src/") else "codecs", src) for src in sources}
    expected.update({"generated/" + key: ("generated", None)
                     for key in ("rtti", "eh", "seh", "initializers")})
    expected.update({"libraries/" + key: (key, None) for key in ("crt", "sdk")})
    categories = {key: Counter() for key in CATEGORIES}
    seen = set()
    for unit in report["units"]:
        name, meta = unit["name"], unit["metadata"]
        require(name in expected, "unknown or duplicate unit " + name)
        category, src = expected.pop(name)
        require(meta.get("complete") and meta.get("source_path") == src
                and meta.get("progress_categories") == [category], "invalid metadata for " + name)
        sections = {}
        for section in unit["sections"]:
            key = section["name"]
            require(key in FLAGS and key not in sections and int(section["size"]) > 0
                    and section["fuzzy_match_percent"] == 100, "invalid section in " + name)
            sections[key] = int(section["size"])
        totals = Counter(units=1, data=sum(sections.values()) - sections.get(".text", 0))
        end = 0
        for fn in unit.get("functions", []):
            va = int(fn["metadata"]["virtual_address"])
            offset, size = int(fn["address"]), int(fn["size"])
            require(va not in seen and fn["fuzzy_match_percent"] == 100 and size > 0
                    and end <= offset < offset + size <= sections[".text"],
                    "duplicate or invalid function " + fn["name"])
            seen.add(va)
            end = offset + size
            if src:
                row = entries.pop(va, None)
                require(row and row["source"] == src and row["symbol"] == fn["name"]
                        and row["size"] == size, f"source ledger disagrees at {va:#x}")
            totals.update(functions=1, code=size)
        if name not in ("generated/eh", "libraries/crt"):
            require(totals["code"] == sections.get(".text", 0), "unclaimed code in " + name)
        check_measures(name, unit["measures"], totals)
        categories[category].update(totals)
    require(not entries and not expected, "missing source functions or units")
    check_measures("project", report["measures"], sum(categories.values(), Counter()))
    for category in report["categories"]:
        key = category["id"]
        require(key in categories and category["name"] == CATEGORIES[key], "invalid category " + key)
        check_measures(key, category["measures"], categories.pop(key))
    require(not categories, "missing progress categories")


def generate(cli):
    original = match_leaf.reference_image()
    binary = (build_game.EXACT_OUT / "bulanci.exe").read_bytes()
    build_game.verify_release(binary)
    require(original == binary, "full executable mismatch")
    objects = {src.relative_to(ROOT).as_posix():
               (build_game.EXACT_OUT / (src.stem + ".obj")).read_bytes()
               for src in build_game.sources()}
    rebuilt = PEReader(binary)
    units, info = collect(objects, rebuilt)
    config = project(units, info, PEReader(original), rebuilt)
    # Objdiff can assume a match for unpaired items in a completed unit.
    # Require explicit comparisons first, then let it compute linked totals.
    compared = compare(cli, config)
    add_addresses(compared, units)
    for unit in compared["units"]:
        for item in unit["sections"] + unit.get("functions", []):
            require(item.get("fuzzy_match_percent") == 100,
                    f"unmatched {item['name']} in {unit['name']}")
    for record in config["units"]:
        record["metadata"]["complete"] = True
    report = compare(cli, config)
    add_addresses(report, units)
    validate(report)
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="validate the committed report only")
    parser.add_argument("--output", "-o", type=Path, default=OUTPUT)
    parser.add_argument("--objdiff", type=Path,
                        default=os.environ.get("OBJDIFF_CLI", build_game.TOOLS / "objdiff-cli.exe"))
    args = parser.parse_args()
    if args.check:
        report = json.loads(args.output.read_text(encoding="utf-8"))
        validate(report)
    else:
        subprocess.run([sys.executable, str(ROOT / "scripts/build_game.py"), "--exact"], check=True)
        report = generate(args.objdiff.resolve())
        check_matches.atomic_write(args.output, json.dumps(report, indent=2) + "\n")
    m = report["measures"]
    print(f"{args.output}: {m['complete_units']} units, {m['matched_functions']} functions, "
          f"{m['matched_code']} code bytes and {m['matched_data']} data bytes matched")


if __name__ == "__main__":
    main()
