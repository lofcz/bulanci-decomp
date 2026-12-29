"""Read a frozen leaf assignment or inspect any VA from a linked worktree."""
import argparse
import csv
import json

from _state_root import MAIN_REPO_ROOT


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    select = parser.add_mutually_exclusive_group(required=True)
    select.add_argument("--worker", type=int)
    select.add_argument("--va", type=lambda s: int(s, 16))
    args = parser.parse_args()
    queue = MAIN_REPO_ROOT / "build/queue"
    if args.worker is not None:
        with (queue / "functions.csv").open(encoding="utf-8") as src:
            tasks = [r for r in csv.DictReader(src) if r["worker"] == str(args.worker)]
        if not tasks:
            parser.error("no assignments for this worker")
        for task in sorted(tasks, key=lambda r: (int(r["size"]), -int(r["callers"]))):
            print(task["entry"], task["size"], task["source"], task["name_hint"])
        return
    with (queue / "packets.jsonl").open(encoding="utf-8") as src:
        for packet in map(json.loads, src):
            if int(packet["entry"], 16) == args.va:
                print(json.dumps(packet, indent=2))
                return
    parser.error("unknown entry")


if __name__ == "__main__":
    main()
