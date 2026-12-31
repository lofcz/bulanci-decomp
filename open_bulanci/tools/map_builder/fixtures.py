import json
from pathlib import Path


LAYOUTS = Path(__file__).with_name("layouts")


def preview(data):
    presets = json.loads((LAYOUTS / "previews.json").read_text(encoding="utf-8"))
    data.update(presets.get(data["slug"], {}))


def fixtures(slug, layouts=LAYOUTS):
    layout = layouts / f"{slug}.parts.json"
    if not layout.is_file():
        return
    profiles = json.loads((layouts / "profiles.json").read_text(encoding="utf-8"))
    for tag, (x, y, z) in json.loads(layout.read_text(encoding="utf-8")):
        profile = profiles[tag]
        width, depth, height = profile["size"]
        yield dict(min=[x, y, z], max=[x + width, y + depth, z + height], material=profile["material"],
                   tag=tag, mesh=profile.get("mesh", ""), health=profile.get("health", 0))
