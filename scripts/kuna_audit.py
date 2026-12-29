"""List executable Kuna entries absent from ExportBlocks.java, for manual review.

Run with the queue's Python environment after exporting build/blocks.jsonl.
Install https://github.com/Noelo-Lab/kuna/releases/tag/v1.1025 under
tools/kuna/ or pass --kuna PATH. Investigate individual candidates with
tools/kuna/kuna decompile orig/bulanci.exe 0x4217e0 --json
and check the assembly. Kuna sizes can include padding and other functions.
Data hits are aligned PE32 words matching the address, not established xrefs.
"""
import argparse
import json
import subprocess
import sys
from pathlib import Path

import pefile

from _state_root import MAIN_REPO_ROOT


ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--kuna", default=MAIN_REPO_ROOT / "tools/kuna/kuna")
    parser.add_argument("--blocks", type=Path, default=MAIN_REPO_ROOT / "build/blocks.jsonl")
    args = parser.parse_args()
    binary = ROOT / "orig/bulanci.exe"
    with args.blocks.open(encoding="utf-8") as stream:
        bodies = {f["entry"]: f["ranges"] for f in map(json.loads, stream)}
    if not bodies:
        parser.error("empty block export")

    # Kuna reports IAT slots as functions too. Keep only executable addresses.
    executable = []
    data = {}
    with pefile.PE(str(binary), fast_load=True) as pe:
        for section in pe.sections:
            base = pe.OPTIONAL_HEADER.ImageBase + section.VirtualAddress
            if section.IMAGE_SCN_MEM_EXECUTE:
                executable.append(range(base, base + section.Misc_VirtualSize))
            elif section.Name.rstrip(b"\0") in (b".data", b".rdata"):
                data[base] = section.get_data()
    report = json.loads(subprocess.check_output([args.kuna, "functions", binary, "--json"]))
    if report.get("error"):
        parser.error(str(report["error"]))
    names = {f["address"]: f["name"] for f in report["functions"]
             if any(f["address"] in section for section in executable)}
    missing = names.keys() - bodies.keys()
    print(f"{len(names)} executable Kuna entries, {len(bodies)} Ghidra entries, "
          f"{len(names) - len(missing)} shared, {len(missing)} to inspect", file=sys.stderr)
    print("entry\tkuna_name\tinside_ghidra_body\tdata_hits")
    for va in sorted(missing):
        owners = [f"0x{entry:08x}" for entry, ranges in bodies.items()
                  if any(lo <= va <= hi for lo, hi in ranges)]
        needle = va.to_bytes(4, "little")
        hits = []
        for base, buf in data.items():
            offset = buf.find(needle)
            while offset >= 0:
                if offset % 4 == 0:
                    hits.append(f"0x{base + offset:08x}")
                offset = buf.find(needle, offset + 1)
        print(f"0x{va:08x}", names[va], ",".join(owners) or "-", ",".join(hits) or "-", sep="\t")


if __name__ == "__main__":
    main()
