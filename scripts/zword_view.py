"""Second opinion for Ghidra entries. Requires Zword (tested with v0.2.7).

python scripts/zword_view.py 401050 4010f0
python scripts/zword_view.py --jsonl 401000 401060 > build/second-opinion.jsonl

Use the export from ExportBlocks.java. Only line citations are compared with
Ghidra's ranges. Neither the ranges nor Zword's coverage certify a match.
"""

import argparse
import json
from pathlib import Path
import subprocess
import tempfile

from _state_root import MAIN_REPO_ROOT


ROOT = Path(__file__).resolve().parents[1]
SHA256 = "2992cca12ec9ff452894045729ebf776a335e1dfcd9281260be6d8d9f6648e39"


def outside_body(lines, ranges):
    outside = set()
    for line in lines:
        source = line.get("source")
        cites = []
        if source:
            cites.append((source["address"], source["size"]))
        if line.get("control_address"):
            cites.append((line["control_address"], 1))
        for address, size in cites:
            start = int(address, 16)
            if not any(lo <= start and start + size - 1 <= hi for lo, hi in ranges):
                outside.add(start)
    return [hex(address) for address in sorted(outside)]


def show(result):
    info = result["decompilation"]
    confidence = info["confidence"]
    print(f'// {result["address"]}  analysis={result["analysis_status"]} '
          f'IR={info["ir_status"]} confidence={confidence["min"]} '
          f'unknowns={confidence["live_unknown_values"]}')
    if result["outside_ghidra_body"]:
        print("// Citations outside Ghidra body:", *result["outside_ghidra_body"])
    if not result["complete_text"]:
        print("// Truncated pseudocode")
    for line in result["lines"]:
        source = line.get("source")
        evidence = f'{source["address"]} {source["bytes"]}' if source else ""
        if line.get("control_address"):
            evidence += " branch " + line["control_address"]
        print(f'{evidence:40} {line["text"]}')


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("addresses", nargs="+", type=lambda s: int(s, 16), help="hex virtual address")
    parser.add_argument("--blocks", type=Path, default=MAIN_REPO_ROOT / "build/blocks.jsonl")
    parser.add_argument("--jsonl", action="store_true", help="full Zword results with citation checks")
    args = parser.parse_args()
    if not args.blocks.is_file():
        parser.error(f"run ExportBlocks.java first (missing {args.blocks})")
    with args.blocks.open(encoding="utf-8") as file:
        ranges = {row["entry"]: row["ranges"] for row in map(json.loads, file)}
    for entry in args.addresses:
        if entry not in ranges:
            parser.error(f"{entry:#x} is not a Ghidra function entry")

    # Isolate each worker and keep prior annotations out of the comparison.
    with tempfile.TemporaryDirectory(prefix="bulanci-zword-") as store:
        def zword(command, *options):
            return json.loads(subprocess.check_output(
                ["zword", command, "--store", store, *options], timeout=30))

        binary = zword("import", ROOT / "orig/bulanci.exe")["binary_id"]
        if binary != SHA256:
            parser.error(f"unexpected orig/bulanci.exe SHA-256 {binary}")
        for entry in args.addresses:
            result = zword("decompile", binary, hex(entry), "--assume-entry", "--evidence")
            if int(result.get("address", "0"), 16) != entry or "lines" not in result:
                parser.error(f"no pseudocode for {entry:#x}: {result.get('status')}")
            result["outside_ghidra_body"] = outside_body(result["lines"], ranges[entry])
            if args.jsonl:
                print(json.dumps(result, separators=(",", ":")))
            else:
                show(result)


if __name__ == "__main__":
    main()
