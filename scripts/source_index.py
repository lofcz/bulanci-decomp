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
    r"^(?:[ \t]*template\s*<[^;\n]+>\s*\n)?[ \t]*"
    r"(?:\w[\w:*&<>, \t]*?[ \t*&]|(?=\w+::))"
    r"(?P<name>(?:\w+::)*~?\w+(?:<\d+>)?)\s*\([^;{}]*\)[^;{}]*\{", re.M)
INSTANTIATION = re.compile(r"^template\s+\w+\s+(\w+::\w+<\d+>)\([^;{}]*\);", re.M)
REGISTRATION = re.compile(
    r"^(?:static\s+)?(?:ClassRegEntry|CDSClassRegistry|CDSInterfaceLink)\s+"
    r"(?P<name>[\w:]+)\s*\([^;{}]+\);", re.M)
IMPLEMENTATION = re.compile(
    r"^(DS_IMPLEMENT_CLASS|DS_REGISTER_INTERFACE|DS_IMPLEMENT_INTERFACE)\((\w+(?:, *\w+)*)\);$", re.M)
REGISTRY = ROOT / "include/bulanci/CDSClassRegistry.h"


def mask(text):
    return TOKENS.sub(lambda m: re.sub(r"[^\n]", " ", m[0]), text)


def block_end(code, opening):
    depth = 1
    for brace in re.finditer("[{}]", code[opening + 1:]):
        depth += 1 if brace[0] == "{" else -1
        if not depth:
            return opening + 1 + brace.end()
    raise ValueError("unclosed source definition")


def method_spans(code):
    end = 0
    while match := DEFINITION.search(code, end):
        end = block_end(code, match.end() - 1)
        yield match["name"], match.start(), end


@lru_cache(maxsize=1)
def _registry_macros(stamp):
    macros = {}
    pattern = r"^#define (DS_(?:IMPLEMENT|REGISTER)_\w+)\(([^)]+)\) ((?:[^\n]*\\\n)*[^\n]+)"
    for name, args, body in re.findall(pattern, mask(REGISTRY.read_text()), re.M):
        macros[name] = (re.split(r", *", args), re.sub(r" *\\\n *", "\n", body).strip())
    return macros


def expand_registration(statement):
    match = IMPLEMENTATION.fullmatch(statement)
    if not match:
        return statement
    args, template = _registry_macros(REGISTRY.stat().st_mtime_ns)[match[1]]
    values = dict(zip(args, re.split(r", *", match[2]), strict=True))
    return re.sub(r"\b\w+\b", lambda m: values.get(m[0], m[0]), template) + ";"


@lru_cache(maxsize=256)
def _definitions(path, stamp, registry_stamp):
    text = path.read_text()
    code = mask(text)
    found = defaultdict(list)
    for name, start, end in method_spans(code):
        found[name].append((start, end))
    for pattern in (INSTANTIATION, REGISTRATION):
        for match in pattern.finditer(code):
            found[match[1]].append(match.span())
    for match in IMPLEMENTATION.finditer(code):
        body = expand_registration(match[0])
        for name, _, _ in method_spans(body):
            found[name].append(match.span())
        for item in REGISTRATION.finditer(body):
            found[item["name"]].append(match.span())
    return text, dict(found)


def definitions(path):
    return _definitions(path, path.stat().st_mtime_ns, REGISTRY.stat().st_mtime_ns)


@lru_cache(maxsize=1)
def _engine_index(stamp):
    rows = defaultdict(dict)
    headers = defaultdict(dict)
    for line in MANIFEST.read_text().splitlines():
        row = json.loads(line)
        source = row["source"]
        if source.endswith(".cpp"):
            va = int(row["va"], 0)
            rows[source][va] = row["symbol"]
            if "definition" in row:
                headers[source][va] = row["definition"]
    return dict(rows), dict(headers)


def symbols(path):
    key = path.relative_to(ROOT).as_posix()
    rows, _ = _engine_index(MANIFEST.stat().st_mtime_ns)
    return rows.get(key, {})


def qualified_name(symbol):
    c_function = re.fullmatch(r"_(\w+)(?:@\d+)?", symbol)
    if c_function:
        return c_function[1]
    ordinary = re.match(r"\?(\w+(?:@\w+)*)@@", symbol)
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
    _, headers = _engine_index(MANIFEST.stat().st_mtime_ns)
    included = headers.get(path.relative_to(ROOT).as_posix(), {})
    parts = [prefix(path)]
    emitted = set()
    for address in addresses:
        va = int(address, 16) if isinstance(address, str) else address
        if va in included:
            header = included[va]
            if not re.fullmatch(r"include/bulanci/\w+\.h", header) or not (ROOT / header).is_file():
                raise ValueError(f"{path}: invalid header for {va:#x} ({header})")
            continue
        name = qualified_name(entries[va])
        spans = candidates(text, names, entries[va])
        if len(spans) != 1:
            raise ValueError(f"{path}: ambiguous or missing definition at {va:#x} ({name})")
        start, end = spans[0]
        if (start, end) not in emitted:
            parts.append(text[start:end])
            emitted.add((start, end))
    return "\n".join(parts)

