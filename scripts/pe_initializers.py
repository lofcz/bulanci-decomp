"""Place VC8 codec data and the engine's C++ initializer array from COFF."""
import json
from pathlib import Path

from eh.coff import parse
from pe_coff import relocate


CONFIG = Path(__file__).resolve().parents[1] / "config/bulanci"
ORDER = CONFIG / "startup.txt"


def records(name):
    with (CONFIG / name).open(encoding="utf-8") as stream:
        for line in stream:
            if line.strip():
                yield json.loads(line)


def codec_data(section, row):
    """Local table references follow the section. Other symbols have fixed VAs."""
    va = int(row["va"], 0)
    if (section.name not in (".rdata", ".data") or not section.flags & 0x40 or
            section.flags & 0x20000000 or section.index != row["section"] or
            section.size != len(section.data) or section.size != row["size"] or
            not any(s.name == row["symbol"] and not s.value for s in section.symbols)):
        raise ValueError(f"Invalid codec section for {row['symbol']} in {row['source']}")
    bindings = row.get("bindings", {})
    used = set()

    def resolve(rel):
        symbol = rel.symbol
        if rel.type != 6:
            raise ValueError("Invalid codec relocation for " + symbol.name)
        if symbol.section == section.index:
            if symbol.value >= section.size:
                raise ValueError("Out-of-range codec symbol " + symbol.name)
            return va + symbol.value
        if symbol.name not in bindings:
            raise ValueError("Missing codec binding for " + symbol.name)
        used.add(symbol.name)
        return int(bindings[symbol.name], 0)

    data = relocate(section, va, resolve)
    if used != bindings.keys():
        raise ValueError("Unused codec binding for " + row["symbol"])
    return va, data, row["symbol"]


def initializers(obj, symbols, va=0):
    """Resolve the local dynamic initializer functions in one .CRT$XCU section."""
    section, = [s for s in obj.sections.values() if s.name == ".CRT$XCU"]
    if (section.flags != 0x40300040 or not section.size or
            section.size != len(section.data) or section.size != 4 * len(section.relocations)):
        raise ValueError("Invalid initializer section")
    used = set()

    def resolve(ref):
        i = len(used)
        target = ref.symbol
        code = obj.sections.get(target.section)
        if (ref.type != 6 or ref.offset != i * 4 or ref.addend or
                target.value or target.type != 32 or target.storage != 3 or target.aux or
                not code or code.name != ".text$yc" or code.selection != 2 or
                not target.name.startswith("??__E") or obj.symbol(target.name) != target or
                target.name in used or target.name not in symbols):
            raise ValueError(f"Invalid initializer relocation at slot {i}")
        used.add(target.name)
        return symbols[target.name]

    data = relocate(section, va, resolve)
    if used != symbols.keys():
        raise ValueError("Missing initializer relocation")
    return data


def initializer_table(objects, entries, start, end):
    """Object order controls concatenation. COFF offsets control slots within each object."""
    by_object = {}
    for va, row in entries:
        if row["symbol"].startswith("??__E"):
            symbols = by_object.setdefault(row["source"], {})
            if row["symbol"] in symbols:
                raise ValueError("Duplicate initializer " + row["symbol"])
            symbols[row["symbol"]] = va
    data = bytearray()
    for unit in ORDER.read_text().splitlines():
        src = (Path("src/bulanci") / Path(unit).with_suffix(".cpp")).as_posix()
        if src not in objects or src not in by_object:
            raise ValueError("Missing initializer object or symbols for " + src)
        data.extend(initializers(parse(objects[src]), by_object.pop(src), start + len(data)))
    if by_object or len(data) != end - start:
        raise ValueError("Initializer array does not fit between the CRT sentinels")
    return bytes(data)


def contributions(objects: dict[str, bytes]):
    """Emit the constructor array and each complete initialized codec section."""
    sentinels = {row["symbol"]: int(row["va"], 0) for row in records("crt.jsonl")
                 if row["symbol"] in ("___xc_a", "___xc_z") and row["size"] == 4}
    start, end = sentinels["___xc_a"] + 4, sentinels["___xc_z"]
    entries = ((int(r["va"], 0), r) for r in records("matches.jsonl")
               if r["source"].startswith("src/"))
    yield start, initializer_table(objects, entries, start, end), ".CRT$XCU"

    units = {}
    for row in records("codec_data.jsonl"):
        source = row["source"]
        if source not in units:
            units[source] = parse(objects[source])
        yield codec_data(units[source].sections[row["section"]], row)
