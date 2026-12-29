"""Verify the submitted VC8 functions at both retail and final linked addresses.

Run python scripts/check_linked.py after building the game. This check uses
the actual objects from the build. check_matches.py recompiles the sources.
"""
import argparse
from collections import ChainMap, defaultdict
from pathlib import Path

import build_game
import check_linked_handlers
import check_linked_vtables
import check_matches
from eh.coff import parse
from eh.funcinfo import PEReader
from link_map import read_map
from linked_data import private_symbols
import match_leaf as leaf
import verify_rtti


def symbol_tables(symbols):
    public = {}
    scoped = defaultdict(dict)
    for name, entries in symbols.items():
        if len(entries) == 1:
            public[name] = next(iter(entries))[1]
        for owner, address in entries:
            if scoped[owner].setdefault(name, address) != address:
                raise ValueError(f"Ambiguous {name} in {owner}")
    return public, scoped


def compare(pe, rows, raw, bindings):
    ranges = []
    for va, row in sorted(rows.items(), key=lambda item: item[1]["source"]):
        obj = Path(row["source"]).with_suffix(".obj").name
        name, size = row["symbol"], row["size"]
        _, retail = leaf.function(raw[obj], va, name, row["bindings"])
        if retail != leaf.original(va, size):
            raise ValueError(f"{name} in {obj} differs from retail at {va:#x}")
        local = bindings[obj]
        if name not in local:
            raise ValueError(f"Missing linked {name} in {obj}")
        linked = local[name]
        _, code = leaf.function(raw[obj], linked, name, local)
        if pe.read(linked, size, code=True) != code:
            raise ValueError(f"{name} in {obj} differs from the linked image at {linked:#x}")
        ranges.append((linked, linked + size, name))
    end = 0
    for start, stop, name in sorted(ranges):
        if start < end:
            raise ValueError(f"Overlapping linked functions at {name} ({start:#x})")
        end = stop
    return dict(functions=len(ranges), bytes=sum(b - a for a, b, _ in ranges))


def verify(directory, live=False):
    units = build_game.sources()
    pe = PEReader(directory / "bulanci.exe")
    map_file = directory / "bulanci.map"
    public, scoped = symbol_tables(read_map(pe, map_file))
    raw = {src.stem + ".obj": (directory / (src.stem + ".obj")).read_bytes() for src in units}
    objects = {name: parse(blob) for name, blob in raw.items()}
    private = private_symbols(pe, map_file, objects, build_game.object_order(units), scoped)
    bindings = {k: ChainMap(private[k], scoped[k], public) for k in raw}
    rows = check_matches.submissions(live)
    result = compare(pe, rows, raw, bindings)
    result["handlers"] = check_linked_handlers.verify(pe, objects, scoped, rows)
    by_source = {src.relative_to(build_game.ROOT).as_posix(): raw[src.stem + ".obj"] for src in units}
    rtti = verify_rtti.verify_all(rows, by_source, reserved=rows.values())
    result.update(check_linked_vtables.verify(pe.data, map_file, rtti))
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--build-dir", type=Path, default=build_game.OUT)
    parser.add_argument("--live", action="store_true")
    args = parser.parse_args()
    result = verify(args.build_dir, args.live)
    print(f"{result['functions']} distinct functions, {result['bytes']} bytes "
          "verified against retail and the linked executable")
    print("{handlers} registered handlers, {slots} virtual slots in {tables} "
          "tables, {targets} distinct targets".format(**result))
