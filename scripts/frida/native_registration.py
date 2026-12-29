"""Compare original and native VC8 startup. Use the x86 runtime from trace_leaf.sh.

python scripts/frida/native_registration.py build/native/bulanci.exe build/native/bulanci.map

Temporary copies stop at CBulanci::OnCreate. The probe explicitly calls _cexit
there to exercise the registered cleanup sequence before device initialization.
"""
import argparse
import json
import os
from pathlib import Path
import re
import struct
import subprocess
import sys
import tempfile
import threading

SCRIPT = Path(__file__).resolve()
if os.name != "nt":
    sys.path.insert(0, str(SCRIPT.parents[1]))
    import check_matches
    import check_startup
    from eh import pe_rtti
    from verify_crt import PEReader, leaf, require

API = {"main": 0x402680, "created": 0x402B20, "class": 0x42E910, "interface": 0x42E8F0,
       "link": 0x42E980, "tryCast": 0x42E9A0, "checkedCast": 0x42E9F0,
       "write": 0x42EA20, "addRef": 0x42EA80}
SYMBOLS = {
    "classes": (0x4B7BE4, "?head@ClassRegEntry@@2PAU1@A"),
    "interfaces": (0x4B7BE0, "?head@CDSClassRegistry@@2PAU1@A"),
    "lookup": (0x4B3BE0, "?byId@ClassRegEntry@@2PAPAU1@A"),
    "atexit": (0x447E72, "_atexit"), "cexit": (0x44C418, "__cexit"),
    "dispatch": (0x44C328, "_doexit"),
}


def observe():
    import frida

    done = threading.Event()
    out = {}

    def receive(message, _):
        if message["type"] != "send":
            print(message, flush=True)
            done.set()
            return
        data = message["payload"]
        out[data["phase"]] = data
        if data["phase"] in ("created", "failed"):
            done.set()

    pid = frida.spawn([str(Path.cwd() / "bulanci.exe")], cwd=str(Path.cwd()))
    try:
        session = frida.attach(pid)
        session.on("detached", lambda *_: done.set())
        source = "const cfg=" + Path("cfg.json").read_text() + ";\n"
        script = session.create_script(source + SCRIPT.with_suffix(".js").read_text())
        script.on("message", receive)
        script.load()
        frida.resume(pid)
        done.wait(30)
    finally:
        try:
            frida.kill(pid)
        except frida.ProcessNotFoundError:
            pass
    if "failed" in out:
        raise RuntimeError(out["failed"]["reason"])
    if set(out) != {"main", "created"}:
        raise RuntimeError(f"Incomplete startup trace, received {list(out)}")
    Path("trace.json").write_text(json.dumps(out))


def symbols(image, map_file):
    text = map_file.read_text(errors="replace")
    pe = struct.unpack_from("<I", image, 60)[0]
    timestamp = struct.unpack_from("<I", image, pe + 8)[0]
    base = struct.unpack_from("<I", image, pe + 52)[0]
    for label, value in [("Timestamp is", timestamp), ("Preferred load address is", base)]:
        found = re.search(label + r"\s+([0-9A-Fa-f]+)", text)
        require(found and int(found[1], 16) == value, f"wrong map {label}")
    lines = re.findall(r"^\s*[\da-f]{4}:[\da-f]{8}\s+(\S+)\s+([\da-f]{8})\s+", text, re.M | re.I)
    return {name: int(address, 16) - base for name, address in lines}


def owner_slots():
    """Find the folded identity method in the original primary tables."""
    pe = PEReader(leaf.reference_image())
    slots = {}
    for table in pe_rtti.build_index()["vtables"].values():
        if not table["offset"]:
            for slot in (3, 4):
                if struct.unpack("<I", pe(table["va"] + slot * 4, 4))[0] == 0x434B10:
                    slots[table["name"]] = slot
    require(len(slots) == 16, "original owner slot count")
    return slots


def dispatch_tables(image, base, getters, slots):
    tables = {}
    for table in pe_rtti._index(image)["vtables"].values():
        tables.setdefault(table["name"], {})[table["offset"]] = table["va"] - base
    pe = PEReader(image)
    missing = []
    result = []
    for name, getter in getters.items():
        offsets = tables[name]
        primary = base + offsets[0]
        require(struct.unpack("<I", pe(primary, 4))[0] == base + getter, f"wrong getter {name}")
        slot = slots.get(name)
        if slot:
            target, = struct.unpack("<I", pe(primary + 4 * slot, 4))
            if not any(a <= target < b and flags & 0x20000000 for a, b, _, flags in pe.sections):
                missing.append(name)
        result.append(dict(name=name, getter=getter, offsets=offsets, slot=slot))
    require(not missing, f"missing primary owner slots ({len(missing)}): {', '.join(missing)}")
    return result


def capture(image, entries, locations, runtime, prefix):
    def address(va, name=None):
        if locations is None:
            return va - 0x400000
        return locations[name or entries[va]["symbol"]]

    cfg = {key: address(va) for key, va in API.items()}
    cfg.update({key: address(*value) for key, value in SYMBOLS.items()})
    getters = {".?AV" + r["symbol"].split("@")[1] + "@@": address(a)
               for a, r in entries.items() if r["symbol"].startswith("?GetObjectClassTable@")}
    require(len(getters) == 130, "missing class getters")
    cfg["dispatch"] += 0x61
    pe = struct.unpack_from("<I", image, 60)[0]
    base = struct.unpack_from("<I", image, pe + 52)[0]
    cfg["tables"] = dispatch_tables(image, base, getters, owner_slots())
    require(PEReader(image).read(base + cfg["dispatch"], 13, code=True) ==
            PEReader(leaf.reference_image()).read(0x44C389, 13, code=True), "unexpected VC8 doexit loop")
    lock_dir = runtime if prefix == (runtime / "wine").resolve() else prefix
    env = dict(os.environ, WINEDEBUG="-all", WINEPREFIX=str(prefix), LIBGL_ALWAYS_SOFTWARE="1")
    with tempfile.TemporaryDirectory() as work:
        root = Path(work)
        (root / "bulanci.exe").write_bytes(image)
        (root / "cfg.json").write_text(json.dumps(cfg))
        subprocess.run(["flock", "-o", lock_dir / "trace.lock", "xvfb-run", "-a", "-n", "385",
                        "-s", "-screen 0 1024x768x16", "wine", runtime / "python.exe", SCRIPT],
                       cwd=root, env=env, check=True, timeout=100)
        return json.loads((root / "trace.json").read_text())


def validate_casts(chain, matrix):
    inheritance = {cid: (parent, ids) for cid, parent, ids in chain}
    for cid, hits in matrix.items():
        ancestor = cid
        seen, expected = set(), set()
        while ancestor is not None:
            require(ancestor not in seen, f"base class cycle at {ancestor} for class {cid}")
            seen.add(ancestor)
            ancestor, ids = inheritance[ancestor]
            expected.update(ids)
        actual = set(hits)
        require(actual == expected, f"class {cid} TryCast missing IDs {sorted(expected - actual)}, "
                f"unexpected IDs {sorted(actual - expected)}")


def graph(trace):
    t = trace["main"]
    classes = {row[0]: row[2] for row in t["classes"]}
    types = dict(t["interfaces"])
    require(len(classes) == len(set(classes.values())) == 130, "class list")
    require(len(types) == len(set(types.values())) == 19, "interface list")
    links = {node: (cid, types[v]) for _, _, cid, _, items in t["classes"] for node, v, _ in items}
    require(len(links) == 102, "interface links")
    owners = {"class": classes, "interface": types, "link": links}
    events = [(kind, owners[kind][p]) for kind, p in t["order"]]
    require(len(events) == len(set(events)) == 251, "registration events")
    callbacks = {}
    chain = []
    for _, parent, cid, factory, items in t["classes"]:
        chain.append((cid, None if parent is None else classes[parent], [types[k] for _, k, _ in items]))
        if factory is not None:
            callbacks["class", cid] = factory
        for node, _, cast in items:
            callbacks["link", links[node]] = cast
    matrix = {classes[c]: dict(row) for c, row in t["matrix"]}
    validate_casts(chain, matrix)
    require(len(matrix) == 130 and sum(map(len, matrix.values())) == 272, "cast hit count")
    require(t["returns"] == [16, 272], "live primary and interface owner returns")
    require(t["refPairs"] == sum(len(row) for row in matrix.values() if 1 in row) == 81,
            "incomplete AddRef and ReleaseObject coverage")
    require(not t["cache"] and not t["writes"], "populated lookup before WinMain")
    r = trace["created"]
    indices = [classes[c] for c in r["writes"]]
    require(len(indices) == 10 and sorted(indices) == [i for i, c in r["cache"]]
            and all(i == classes[c] for i, c in r["cache"]), "class index")
    return dict(order=events, chain=chain, interfaces=list(types.values()), casts=matrix,
                indices=indices), callbacks


def compare(original, rebuilt, entries, locations):
    reference, old = graph(original)
    candidate, new = graph(rebuilt)
    for key, data in reference.items():
        other = candidate[key]
        for i in data if isinstance(data, dict) else range(len(data)):
            require(data[i] == other[i], f"{key} at {i}: {data[i]} != {other[i]}")

    # Resolve each folded symbol through its own initializer, even when the
    # retail linker shared a single code address among several classes.
    constructors = {API[k] for k in ("class", "link", "interface")}
    slots = struct.unpack("<259I", PEReader(leaf.reference_image()).read(0x47F218, 259 * 4))
    bindings = [entries[va]["bindings"] for va in slots]
    regs = [row for row in bindings if constructors.intersection(row.values())]
    require(len(regs) == 251 and len(old) == len(new) == 229, "registration coverage")
    for event, row in zip(reference["order"], regs):
        if event not in old:
            require(event not in new, f"unexpected callback {event}")
            continue
        name, = [name for name, va in row.items() if va == old[event] + 0x400000]
        require(new[event] == locations[name], f"callback {name} for {event}")

    exits = [(name, va) for row in bindings for name, va in row.items() if name.startswith("??__F")]
    require(len(exits) == 259, "missing cleanup bindings")
    for trace, expected in [(original, [va - 0x400000 for _, va in exits]),
                            (rebuilt, [locations[name] for name, _ in exits])]:
        registered = trace["main"]["registered"]
        # VC8 registers its own termination callback before the game constructors.
        require(registered[1:] == expected, "atexit order")
        require(trace["created"]["dispatched"] == registered[::-1], "CRT cleanup order")
    print("259 game cleanups registered and dispatched in reverse order")
    print("130 classes, 19 interfaces, 102 links, 127 mapped factories and 3 null factories")
    linked = {iid for _, _, ids in reference["chain"] for iid in ids}
    print("Interface IDs without class links", sorted(set(reference["interfaces"]) - linked))
    print("2470 TryCast results matched, including 272 offsets. Class indices", reference["indices"])
    print("16 primary and 272 interface owner calls returned the original receiver")
    print("272 checked casts and descriptors, 81 AddRef and ReleaseObject pairs matched")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("image", type=Path)
    parser.add_argument("map_file", type=Path)
    parser.add_argument("--live", action="store_true", help="Include local build ledgers")
    parser.add_argument("--output", type=Path, help="Save both raw traces as JSON")
    args = parser.parse_args()
    runtime = Path(os.getenv("BULANCI_FRIDA_HOME", Path.home() / ".local/share/bulanci-frida")).resolve()
    prefix = Path(os.environ.get("WINEPREFIX", runtime / "wine")).resolve()
    image = args.image.read_bytes()
    locations = symbols(image, args.map_file)
    check_startup.verify(image, args.map_file, args.live)
    entries = check_matches.submissions(args.live)
    original = capture(leaf.reference_image(), entries, None, runtime, prefix)
    rebuilt = capture(image, entries, locations, runtime, prefix)
    if args.output:
        args.output.write_text(json.dumps(dict(original=original, rebuilt=rebuilt)))
    compare(original, rebuilt, entries, locations)


if __name__ == "__main__":
    observe() if os.name == "nt" else main()
