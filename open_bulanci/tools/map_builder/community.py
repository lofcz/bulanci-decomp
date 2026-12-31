import argparse
from collections import deque
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import unicodedata

from build import readable
from builder import Arena, DROP_COUNT, TEAM_SIZE, UNIT, center
from retail import FRAME_HEIGHT, FRAME_WIDTH, HEIGHT, Retail, SCALE_X, SCALE_Y, WIDTH, vertex


ROOT = Path(__file__).resolve().parents[2]
THROUGH_HEIGHT = 10
COVER_HEIGHT = 54
BACKGROUND, BY_DEPTH, FOREGROUND = range(3)
DEPTH_SLOPE = SCALE_Y * 0.7
MAX_RISE = 90
MAX_EXTENT = 16384
MIN_CAMERA_ZOOM = 0.05
MAX_SCALE = min(MAX_EXTENT // (max(WIDTH, HEIGHT) * UNIT), int(1 / (MIN_CAMERA_ZOOM * SCALE_X)))
VAMPIRE_ATLAS = "maps/actors/vampires.png"
VAMPIRE_LIMIT = 4
VAMPIRE_SPAWNS = 128
VAMPIRE_SPEED = 96
PORTAL_HEIGHT = 9


def ground_point(point, scale, height=0):
    x, y = point
    return [min(max(0, round(x * SCALE_X * scale)), WIDTH * UNIT * scale - 1),
            min(max(0, round(y * SCALE_Y * scale)), HEIGHT * UNIT * scale - 1),
            height]


def portal_network(zones, scale):
    portals = []
    landings = {}
    for zone in reversed(zones):
        low, high = zone["min"], zone["max"]
        mid = tuple((a + b) // 2 for a, b in zip(low, high))
        landings.setdefault(mid, len(portals))
        portals.append(dict(min=ground_point(low, scale),
                            max=ground_point(high, scale, PORTAL_HEIGHT),
                            landing=ground_point(mid, scale), exits=[]))
    for index, zone in enumerate(reversed(zones)):
        for destination in zone["destinations"]:
            key = tuple(destination)
            target = landings.get(key)
            if target is None or target == index:
                target = len(portals)
                landings[key] = target
                point = ground_point(key, scale)
                portals.append(dict(min=point, max=ground_point(key, scale, PORTAL_HEIGHT),
                                    landing=point, exits=[]))
            portals[index]["exits"].append(target)
    return portals


def encounters(layout, scale):
    events = {}
    if zones := layout.get("portals"):
        events["portals"] = portal_network(zones, scale)
    if mines := layout.get("mines"):
        events["mines"] = [ground_point(point, scale) for point in mines]
    vampires = layout.get("vampires", [])
    if layout.get("swarm") or vampires:
        spawns = list(dict.fromkeys(tuple(p) for p in vampires + layout["spawns"]))
        limit = VAMPIRE_LIMIT if layout.get("swarm") else len(vampires)
        events["vampires"] = dict(texture=VAMPIRE_ATLAS, speed=VAMPIRE_SPEED, limit=limit,
                                  spawns=[ground_point(p, scale) for p in spawns[:VAMPIRE_SPAWNS]])
    if opponents := layout.get("opponents"):
        events["opponents"] = opponents
    return events


def footprints(layout, scale=1):
    walls = [(o["bounds"], o["fire_through"]) for o in layout["obstacles"]]
    walls.extend((wall, False) for wall in layout["walls"])
    for bounds, through in walls:
        x = round(max(bounds["x1"], 0) * SCALE_X * scale)
        y = round(max(bounds["y1"], 0) * SCALE_Y * scale)
        right = round(min(bounds["x2"], FRAME_WIDTH) * SCALE_X * scale)
        bottom = round(min(bounds["y2"], FRAME_HEIGHT) * SCALE_Y * scale)
        if x < right and y < bottom:
            yield x, y, right, bottom, THROUGH_HEIGHT if through else COVER_HEIGHT


def partition(rectangles):
    rows = sorted({v for _, y, _, bottom, _ in rectangles for v in (y, bottom)})
    strips = {}
    for y, bottom in zip(rows, rows[1:]):
        active = [r for r in rectangles if r[1] <= y and r[3] >= bottom]
        cols = sorted({u for x, _, right, _, _ in active for u in (x, right)})
        runs = []
        for x, right in zip(cols, cols[1:]):
            height = max((r[4] for r in active if r[0] <= x and r[2] >= right), default=0)
            if not height:
                continue
            if runs and runs[-1][1:] == (x, height):
                x = runs.pop()[0]
            runs.append((x, right, height))
        remaining = {key: strips.pop(key, y) for key in runs}
        for (x, right, height), top in strips.items():
            yield x, top, right, y, height
        strips = remaining
    for (x, right, height), top in strips.items():
        yield x, top, right, rows[-1], height


def distances(graph, start):
    distance = {start: 0}
    queue = deque([start])
    while queue:
        cell = queue.popleft()
        for other in graph[cell]:
            if other not in distance:
                distance[other] = distance[cell] + 1
                queue.append(other)
    return distance


def project_depth(tile, view, width, height, base):
    x, y, depth = view["x"], view["y"], view["depth"]
    rows = {y, y + height}
    for boundary in (depth, depth - MAX_RISE / DEPTH_SLOPE):
        if y < boundary < y + height:
            rows.add(boundary)
    left, top, right, bottom = tile["uv"]
    vertices = []
    indices = []
    for row in sorted(rows):
        z = base + min(MAX_RISE, max(0, depth - row) * DEPTH_SLOPE)
        v = top + (bottom - top) * ((row - y) / height)
        if vertices:
            a = len(vertices) - 2
            indices.extend((a, a + 1, a + 3, a, a + 3, a + 2))
        vertices.append([*vertex(x, row, z), left, v])
        vertices.append([*vertex(x + width, row, z), right, v])
    tile.update(vertices=vertices, indices=indices)


def largest_component(floors, graph):
    seen = set()
    largest = {}
    for start in floors:
        if start not in seen:
            area = distances(graph, start)
            seen.update(area)
            if len(area) > len(largest):
                largest = area
    return {p: floors[p] for p in floors if p in largest}


def clear(point, used):
    return all((point[0] - x)**2 + (point[1] - y)**2 >= UNIT**2 for x, y, _ in used)


class InsufficientStarts(ValueError):
    pass


def anchors(floors, graph, samples, scale=1):
    candidates = {}
    for u, v in samples:
        x, y = round(u * SCALE_X * scale), round(v * SCALE_Y * scale)
        cell = x // UNIT, y // UNIT, 0
        if cell in floors:
            candidates.setdefault(cell, (x, y, 0))
    if len(candidates) < 2 * TEAM_SIZE + 2:
        raise InsufficientStarts("the main playable region lacks enough player starts")
    steps = distances(graph, next(iter(candidates)))
    west = max(candidates, key=steps.get)
    travel = distances(graph, west)
    east = max(candidates, key=travel.get)
    a, b = sorted((east, west))
    left, right = distances(graph, a), distances(graph, b)
    flags = [candidates.pop(a), candidates.pop(b)]

    teams = [[], []]
    placed = flags.copy()
    for _ in range(TEAM_SIZE):
        for team, distance in zip(teams, (left, right)):
            possible = [p for p, pos in candidates.items() if clear(pos, placed)]
            if not possible:
                raise InsufficientStarts("the main playable region lacks room for two teams")
            p = min(possible, key=distance.get)
            team.append(candidates.pop(p))
            placed.append(team[-1])
    choices = [p for p in floors if clear(center(*p), placed)]

    def balance(cell):
        return abs(left[cell] - right[cell])

    first = min(choices, key=lambda p: (balance(p), left[p] + right[p]))
    via = distances(graph, first)
    second = max(choices, key=lambda p: via[p] - 2 * balance(p))
    sites = [center(*first), center(*second)]
    return flags, teams, sites


class Community(Retail):
    def __init__(self, index, slug, stage):
        layout = json.loads((stage / "layout.json").read_text(encoding="utf-8"))
        if layout["frame"] != [FRAME_WIDTH, FRAME_HEIGHT]:
            raise ValueError("source dimensions differ from the classic playfield")
        name = " ".join(layout["title"].split()) or slug
        ground = layout.get("materials", {}).get("ground", "Stone")
        for scale in range(1, MAX_SCALE + 1):
            Arena.__init__(self, index, name, "Grove", ground, WIDTH * scale, HEIGHT * scale)
            self.scale = scale
            self.barriers(layout)
            floors, graph = self.navigation
            if len(floors) < DROP_COUNT + TEAM_SIZE * 2 + self.supply_count + 4:
                continue
            try:
                self.flags, self.spawns, self.sites = anchors(floors, graph, layout["spawns"], scale)
            except InsufficientStarts:
                continue
            occupied = self.flags + self.sites + self.spawns[0] + self.spawns[1]
            required = DROP_COUNT + self.supply_count
            if sum(clear(center(*p), occupied) for p in floors) >= required:
                break
        else:
            raise ValueError(f"{name} cannot fit the arena pickup and landing counts")
        self.slug = slug
        self.disabled = layout.get("disabled", [])
        self.ground_texture = f"maps/{slug}/ground.png"
        self.interactions.update(encounters(layout, self.scale))
        self.artwork(stage, layout["layers"])

    def artwork(self, stage, layers):
        if not layers:
            return
        self.sheet = json.loads((stage / "atlas.json").read_text(encoding="utf-8"))
        self.atlas = f"maps/{self.slug}/sprites.png"
        for index, view in enumerate(layers):
            name, x, y = view["name"], view["x"], view["y"]
            layer = view["layer"]
            base = 0.4 + index * 0.06
            rise = 0
            if layer == BY_DEPTH:
                rise = min(MAX_RISE, max(0, view["depth"] - y) * DEPTH_SLOPE)
            elif layer == FOREGROUND:
                base += 100
            elif layer != BACKGROUND:
                raise ValueError(f"unrecognized image layer {layer}")
            tile = self.sprite(name, x, y, rise=rise, base=base, cast_shadow=False)
            if layer == BY_DEPTH:
                project_depth(tile, view, *self.sheet["sprites"][name][2:], base)
            if layer == FOREGROUND or rise > 0:
                tile["roof"] = True
            if self.scale > 1:
                tile["origin"] = [c * self.scale for c in tile["origin"]]
                tile["size"] = [c * self.scale for c in tile["size"]]
                for point in tile.get("vertices", []):
                    point[:3] = [c * self.scale for c in point[:3]]

    def barriers(self, layout):
        blocked = set()
        materials = layout.get("materials", {})
        wall = materials.get("wall", "Stone")
        low = materials.get("low_cover", "Glass")
        for x, y, right, bottom, height in partition(list(footprints(layout, self.scale))):
            material = low if height == THROUGH_HEIGHT else wall
            self.brushes.append(dict(shape="clip", solid=len(self.solids), replace=True))
            self.solids.append(([x, y, 0], [right, bottom, height], "Flat", material))
            for row in range(y // UNIT, (bottom - 1) // UNIT + 1):
                for col in range(x // UNIT, (right - 1) // UNIT + 1):
                    blocked.add((col, row))
        floor = {(x, y, 0): None for y in range(self.height) for x in range(self.width)
                 if (x, y) not in blocked}
        graph = self.links(floor)
        self.navigation = largest_component(floor, graph), graph

    def reachable(self):
        return self.navigation

    def source(self):
        data = super().source()
        if self.disabled:
            data["disabled_eap_obstacles"] = self.disabled
        data["preview"] = dict(center=[data["width"] // 2, data["height"] // 2, 0],
                               zoom=1 / (self.scale * SCALE_X), yaw=0, pitch=55, orbit=0)
        return data


def identifier(source, used):
    text = unicodedata.normalize("NFKD", source.stem).encode("ascii", "ignore").decode()
    base = re.sub("[^a-z0-9]+", "_", text.lower()).strip("_")[:60] or "map"
    name = f"eap_{base}"
    suffix = 2
    while name in used:
        name = f"eap_{base}_{suffix}"
        suffix += 1
    used.add(name)
    return name


def discover(inputs, limit=255):
    sources = []
    for path in inputs:
        if path.is_dir():
            paths = [p for p in path.iterdir() if p.is_file() and p.suffix.lower() == ".eap"]
            sources.extend(sorted(paths, key=lambda p: (p.name.casefold(), p.name)))
        elif path.is_file() and path.suffix.lower() == ".eap":
            sources.append(path)
        else:
            raise ValueError(f"{path} must be an EAP file or directory")
    sources = list(dict.fromkeys(source.resolve() for source in sources))
    if not sources:
        raise ValueError("provide at least one EAP map")
    if limit is not None and len(sources) > limit:
        raise ValueError(f"provide at most {limit} maps per standalone pack")
    return sources


def save_source(data, directory, output):
    folder = output / "maps" / data["slug"]
    folder.mkdir(parents=True, exist_ok=True)
    for texture in (data["ground_texture"], data["atlas"]):
        if texture:
            shutil.copyfile(directory / Path(texture).name, output / texture)
    (folder.parent / f'{data["slug"]}.json').write_text(readable(data), encoding="utf-8", newline="\n")


def write_sources(sources, stage, output):
    used = set()
    vampires = False
    for i, source in enumerate(sources):
        slug = identifier(source, used)
        directory = stage / str(i)
        arena = Community(i, slug, directory)
        data = arena.source()
        save_source(data, directory, output)
        vampires |= "vampires" in data["interactions"]
        print(f"{slug}  {len(arena.solids)} collision boxes, {len(arena.cutouts)} sprite placements")
    return vampires


def run(name, bin_dir, *args):
    if bin_dir:
        program = bin_dir / name
        if name == "eap_art" and not program.exists() and not program.with_suffix(".exe").exists():
            program = bin_dir / "examples" / name
        command = [program]
    else:
        target = ["-p", "bulanci_core", "--bin"] if name == "arena_pack" else ["-p", "bulanci_client", "--example"]
        command = ["cargo", "run", "--quiet", "--locked", *target, name, "--"]
    subprocess.run([*command, *args], cwd=ROOT, check=True)


def main():
    parser = argparse.ArgumentParser(description="Import classic EAP levels as editable arena maps")
    parser.add_argument("inputs", nargs="+", type=Path)
    parser.add_argument("--data", type=Path, default=ROOT.parent / "orig/bulanci.exe")
    parser.add_argument("--out", type=Path, required=True, help="directory for editable map sources")
    parser.add_argument("--work", type=Path, help="keep intermediate layouts and reference frames")
    parser.add_argument("--bin-dir", type=Path, help="use prebuilt eap_art and arena_pack tools")
    parser.add_argument("--pack", type=Path, help="compile a standalone pack after import")
    args = parser.parse_args()
    sources = discover(args.inputs)
    tools = args.bin_dir.resolve() if args.bin_dir else None
    output = args.out.resolve()
    temp = ROOT.parent / "build/rust/tmp"
    temp.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=temp) as path:
        stage = args.work.resolve() if args.work else Path(path)
        run("eap_art", tools, args.data.resolve(), stage, *sources)
        if write_sources(sources, stage, output):
            run("eap_art", tools, args.data.resolve(), (output / VAMPIRE_ATLAS).parent, "--vampires")
    if args.pack:
        args.pack.parent.mkdir(exist_ok=True, parents=True)
        run("arena_pack", tools, "--standalone", output, args.pack.resolve())


if __name__ == "__main__":
    main()
