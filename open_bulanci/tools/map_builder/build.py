import argparse
import json
from pathlib import Path

from builder import Arena, CONTENT, MAPS
from castle import castle
from fair import fair
from fixtures import fixtures, preview
from grove import grove
from mill import mill
from rooftops import rooftops
from retail import dj_slaughter, bedtime_story, steel_works, malaria, eight_bit, exitus


def readable(data):
    def nested(value, depth):
        rendered = json.dumps(value, ensure_ascii=False)
        if len(rendered) + depth <= 132:
            return rendered
        if isinstance(value, dict):
            left, right = "{", "}"
            rows = (f'"{key}": {nested(v, depth + 2)}' for key, v in value.items())
        elif isinstance(value, list):
            left, right = "[", "]"
            rows = (nested(v, depth + 2) for v in value)
        else:
            return rendered
        pad = " " * depth
        return left + "\n" + ",\n".join(pad + "  " + row for row in rows) + "\n" + pad + right

    def field(name, value):
        if name == "interactions":
            text = nested(value, 2)
        elif isinstance(value, list) and value:
            lines = ",\n    ".join(json.dumps(item, ensure_ascii=False) for item in value)
            text = "[\n    " + lines + "\n  ]"
        else:
            text = json.dumps(value, ensure_ascii=False)
        return f'  "{name}": {text}'

    return "{\n" + ",\n".join(field(k, v) for k, v in data.items()) + "\n}\n"


def author_maps(selected):
    masses = json.loads((CONTENT / "materials" / "object_mass_grams.json").read_text())
    maps = {}
    authors = (mill, grove, fair, castle, dj_slaughter, bedtime_story, steel_works, malaria, eight_bit, exitus, rooftops)
    for author in authors:
        arena = author()
        if selected and arena.slug not in selected:
            continue
        data = arena.source()
        data["parts"].extend(fixtures(arena.slug))
        for part in data["parts"]:
            part["mass_grams"] = masses[part["tag"]]
        if "preview" not in data:
            preview(data)
        maps[MAPS / f"{arena.slug}.json"] = readable(data)
    return maps


def build():
    parser = argparse.ArgumentParser()
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true")
    mode.add_argument("--author", action="store_true", help="replace map sources with the original layouts")
    parser.add_argument("--reference", type=Path, help="also export legacy OBAR files to this directory")
    parser.add_argument("maps", nargs="*", help="map slugs to process, defaults to all")
    options = parser.parse_args()
    if options.reference:
        options.reference.mkdir(exist_ok=True, parents=True)
    pending = author_maps(options.maps) if options.author else {}
    paths = sorted(set(MAPS.glob("*.json")).union(pending))
    missing = set(options.maps) - {path.stem for path in paths}
    if missing:
        parser.error(f"unknown map(s): {', '.join(sorted(missing))}")
    for source in paths:
        if options.maps and source.stem not in options.maps:
            continue
        data = json.loads(pending[source] if source in pending else source.read_text(encoding="utf-8"))
        assert data["slug"] == source.stem
        baked = Arena.bake(data)
        if options.reference:
            (options.reference / f"{source.stem}.arena").write_bytes(baked)
    for path, text in pending.items():
        if not path.exists() or path.read_text(encoding="utf-8") != text:
            path.write_text(text, encoding="utf-8")


if __name__ == "__main__":
    build()
