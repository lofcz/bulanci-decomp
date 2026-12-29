"""Locate C++ definitions by VC8 public symbol and check their source extents."""

from collections import defaultdict
from functools import lru_cache
import json
from pathlib import Path
import re


ROOT = Path(__file__).resolve().parents[1]
MANIFEST = ROOT / "config/bulanci/matches.jsonl"
TOKENS = re.compile(r'''(?:"(?:\\.|[^"\\])*"|'(?:\\.|[^'\\])*'|//[^\n]*|/\*.*?\*/)''', re.S)
DEFINITION = re.compile(
    r"^(?:template\s*<[^;\n]+>\s*\n)?"
    r"(?:(?:[\w:*&<>, \t]+?)[ \t*&])?"
    r"(?P<name>(?:\w+::)+~?\w+(?:<\d+>)?)\s*\([^;{}]*\)[^;{}]*\{", re.M)
INSTANTIATION = re.compile(r"^template\s+\w+\s+(\w+::\w+<\d+>)\([^;{}]*\);", re.M)
REGISTRATION = re.compile(
    r"^(?:static\s+)?(?:ClassRegEntry|CDSClassRegistry|CDSInterfaceLink)\s+"
    r"(?P<name>[\w:]+)\s*\([^;{}]+\);", re.M)


def mask(text):
    return TOKENS.sub(lambda m: re.sub(r"[^\n]", " ", m[0]), text)


def block_end(code, opening):
    depth = 1
    for brace in re.finditer("[{}]", code[opening + 1:]):
        depth += 1 if brace[0] == "{" else -1
        if not depth:
            return opening + 1 + brace.end()
    raise ValueError("unclosed source definition")


@lru_cache(maxsize=256)
def _definitions(path, stamp):
    text = path.read_text()
    code = mask(text)
    found = defaultdict(list)
    for match in DEFINITION.finditer(code):
        found[match["name"]].append((match.start(), block_end(code, match.end() - 1)))
    for pattern in (INSTANTIATION, REGISTRATION):
        for match in pattern.finditer(code):
            found[match[1]].append(match.span())
    return text, dict(found)


def definitions(path):
    return _definitions(path, path.stat().st_mtime_ns)


@lru_cache(maxsize=1)
def _engine_symbols(stamp):
    rows = defaultdict(dict)
    for line in MANIFEST.read_text().splitlines():
        row = json.loads(line)
        if row["source"].endswith(".cpp"):
            rows[row["source"]][int(row["va"], 0)] = row["symbol"]
    return dict(rows)


def symbols(path):
    key = path.relative_to(ROOT).as_posix()
    return _engine_symbols(MANIFEST.stat().st_mtime_ns).get(key, {})


def qualified_name(symbol):
    ordinary = re.match(r"\?(\w+(?:@\w+)+)@@", symbol)
    if ordinary:
        return "::".join(reversed(ordinary[1].split("@")))
    special = re.match(r"\?\?([01])(\w+(?:@\w+)*)@@", symbol)
    if special:
        owner = special[2].split("@")
        name = ("~" if special[1] == "1" else "") + owner[0]
        return "::".join([*reversed(owner), name])
    registry = re.match(r"\?\?__E\??(\w+(?:@\w+)*)@@", symbol)
    if registry:
        return "::".join(reversed(registry[1].split("@")))
    pixel = re.match(r"\?\?\$(\w+)@\$0(\d)@PixelOps@@", symbol)
    if pixel:
        return f"PixelOps::{pixel[1]}<{int(pixel[2]) + 1}>"
    return None


def candidates(text, names, symbol):
    name = qualified_name(symbol)
    spans = names.get(name, ())
    if len(spans) < 2:
        return spans
    empty = re.compile(re.escape(name) + r"\s*\(\s*(?:void\s*)?\)")
    return [(a, b) for a, b in spans
            if bool(empty.search(text[a:b])) == symbol.endswith("XZ")]


def bodies(path):
    text, names = definitions(path)
    result = {}
    for va, symbol in symbols(path).items():
        spans = candidates(text, names, symbol)
        if spans:
            result[va] = [text[start:end] for start, end in spans]
    return result


def locate(path, symbol, first, last):
    text, names = definitions(path)
    locations = candidates(text, names, symbol)
    spans = [(a, b) for a, b in locations
             if text.count("\n", 0, a) < first <= last <= text.count("\n", 0, b) + 1]
    matches = [va for va, name in symbols(path).items() if name == symbol]
    if len(spans) != 1 or len(matches) != 1:
        raise ValueError("missing or ambiguous source location for " + symbol)
    return matches[0]


def prefix(path):
    text, names = definitions(path)
    starts = [a for name in symbols(path).values()
              for a, _ in names.get(qualified_name(name), ())]
    if not starts:
        raise ValueError("no definitions in " + str(path))
    return text[:min(starts)]


def subset(path, addresses):
    text, names = definitions(path)
    entries = symbols(path)
    parts = [prefix(path)]
    for address in addresses:
        va = int(address, 16) if isinstance(address, str) else address
        name = qualified_name(entries[va])
        spans = candidates(text, names, entries[va])
        if len(spans) != 1:
            raise ValueError(f"{path}: ambiguous or missing definition at {va:#x} ({name})")
        start, end = spans[0]
        parts.append(text[start:end])
    return "\n".join(parts)

