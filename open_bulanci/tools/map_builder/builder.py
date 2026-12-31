import json
import struct
from collections import defaultdict, deque
from heapq import heappop, heappush
from itertools import groupby
from math import isqrt
from pathlib import Path
from random import Random


UNIT = 32
HALF = UNIT // 2
MAX_LIGHTS = 64
TEAM_SIZE = 10
DROP_COUNT = 100
NAV_CHUNK = 8
CONTENT = Path(__file__).resolve().parents[2] / "content"
MAPS = CONTENT / "maps"


def center(x, y, z=0):
    return x * UNIT + HALF, y * UNIT + HALF, z


def plane(brush, x, y):
    if brush is None:
        return 0
    (x1, y1, z1), (x2, y2, z2), ramp, _ = brush
    if ramp == "Flat":
        return z2
    run, length = {
        "East": (x - x1, x2 - x1),
        "West": (x2 - x, x2 - x1),
        "South": (y - y1, y2 - y1),
        "North": (y2 - y, y2 - y1),
    }[ramp]
    return z1 + run * (z2 - z1) // length


class Arena:
    supply_count = 24

    def __init__(self, number, name, theme, ground, width, height):
        self.number = number
        self.name = name
        self.theme = theme
        self.slug = theme.lower()
        self.ground = ground
        self.width = width
        self.height = height
        self.solids = []
        self.layers = set()
        self.lights = []
        self.props = []
        self.spawns = []
        self.flags = []
        self.sites = []
        self.loot = []
        self.parts = []
        self.scenery = []
        self.cutouts = []
        self.brushes = []
        self.ground_texture = ""
        self.atlas = ""
        self.interactions = {}

    def solid(self, x, y, width, depth, top, material, base=0, ramp="Flat", accessible=False):
        assert 0 <= x < x + width <= self.width and 0 <= y < y + depth <= self.height
        assert 0 <= base < top
        if ramp in ("East", "West"):
            assert width * UNIT == 3 * (top - base)
        if ramp in ("North", "South"):
            assert depth * UNIT == 3 * (top - base)
        low = x * UNIT, y * UNIT, base
        high = (x + width) * UNIT, (y + depth) * UNIT, top
        if accessible:
            self.layers.add(len(self.solids))
        self.solids.append((low, high, ramp, material))
        return len(self.solids) - 1

    def wall(self, x, y, width, depth, material="Brick", height=96):
        return self.solid(x, y, width, depth, height, material)

    def part(self, x, y, width, depth, height, material, tag, mesh="", health=0, base=0):
        low = round(x * UNIT), round(y * UNIT), base
        high = round((x + width) * UNIT), round((y + depth) * UNIT), base + height
        self.parts.append(dict(min=low, max=high, material=material, tag=tag, mesh=mesh, health=health))
        return len(self.parts) - 1

    def deck(self, x, y, width, depth, material="Timber", height=96):
        return self.solid(x, y, width, depth, height, material, height - 16, accessible=True)

    def ramp(self, x, y, direction, width=4, material="Timber", height=96):
        length = 3 * height // UNIT
        w, d = (length, width) if direction in ("East", "West") else (width, length)
        return self.solid(x, y, w, d, height, material, ramp=direction, accessible=True)

    def light(self, x, y, z=61, radius=234, color=(255, 202, 124)):
        assert len(self.lights) < MAX_LIGHTS
        self.lights.append((center(x, y, z), radius, color))

    def prop(self, kind, x, y, z, size):
        self.props.append((center(x, y, z), kind, size))

    def spool(self, x, y, tall=False):
        height = 48 if tall else 21
        self.wall(x, y, 1, 1, "Timber", height)
        self.prop("Spool", x, y, height, 32)

    def bedding(self, x, y, width=2, depth=2, height=25):
        self.wall(x, y, width, depth, "Canvas", height)
        self.prop("Pillow", x, y, height, 37)
        if width > 1 and depth > 1:
            self.prop("Pillow", x + width - 1, y + depth - 1, height, 42)

    def bases(self, y, inset=3):
        for side in (-1, 1):
            def column(distance):
                return distance if side == -1 else self.width - distance - 1

            self.flags.append(center(column(inset), y))
            self.spawns.append([
                center(column(inset + dx), y + dy)
                for dx in (4, 2) for dy in (0, -2, 2, -4, 4)
            ])
            self.wall(column(inset), y - 2, 1, 1, "Timber", 63)
            self.prop("Banner", column(inset), y - 2, 63, 84)
        assert len(self.spawns[0]) == TEAM_SIZE

    def bridge(self, x, y, vertical=False, material="Timber"):
        if vertical:
            self.ramp(x - 2, y - 15, "South", material=material)
            self.deck(x - 2, y - 6, 4, 12, material)
            self.ramp(x - 2, y + 6, "North", material=material)
            for dx in (-2, 1):
                for dy in (-6, 5):
                    self.wall(x + dx, y + dy, 1, 1, "Stone", 80)
        else:
            self.ramp(x - 15, y - 2, "East", material=material)
            self.deck(x - 6, y - 2, 12, 4, material)
            self.ramp(x + 6, y - 2, "West", material=material)
            for dx in (-6, 5):
                for dy in (-2, 1):
                    self.wall(x + dx, y + dy, 1, 1, "Stone", 80)
        self.loot.append(center(x, y, 96))

    def surfaces(self):
        columns = defaultdict(list)
        for index, (low, high, _, _) in enumerate(self.solids):
            for x in range(low[0] // UNIT, high[0] // UNIT):
                for y in range(low[1] // UNIT, high[1] // UNIT):
                    for other in columns[x, y]:
                        base, top, _, _ = self.solids[other]
                        if low[2] < top[2] and high[2] > base[2]:
                            raise ValueError(f"{self.name}: solids {index} and {other} overlap at {x},{y}")
                    columns[x, y].append(index)
        floors = {}
        for y in range(self.height):
            for x in range(self.width):
                column = columns[x, y]
                candidates = [None] + [i for i in column if i in self.layers]
                for layer in candidates:
                    deck = self.solids[layer] if layer is not None else None
                    z = plane(deck, *center(x, y)[:2])
                    blocked = any(
                        i != layer and self.solids[i][0][2] < z + UNIT and self.solids[i][1][2] > z
                        for i in column
                    )
                    if not blocked:
                        floors[x, y, z] = layer
        return floors

    def links(self, floors):
        levels = defaultdict(list)
        for x, y, z in floors:
            levels[x, y].append(z)
        adjacent = defaultdict(list)
        for point, layer in floors.items():
            x, y, z = point
            for dx, dy in ((1, 0), (0, 1)):
                for other_z in levels.get((x + dx, y + dy), ()):
                    other = x + dx, y + dy, other_z
                    other_layer = floors[other]
                    edge = x * UNIT + HALF * (dx + 1), y * UNIT + HALF * (dy + 1)
                    left = self.solids[layer] if layer is not None else None
                    right = self.solids[other_layer] if other_layer is not None else None
                    if plane(left, *edge) == plane(right, *edge):
                        adjacent[point].append(other)
                        adjacent[other].append(point)
        return adjacent

    def reachable(self):
        floors = self.surfaces()
        adjacent = self.links(floors)
        bx, by, bz = self.flags[0]
        start = bx // UNIT, by // UNIT, bz
        assert start in floors, (self.name, "No flag floor", start)
        connected = {start}
        pending = deque([start])
        while pending:
            for point in adjacent[pending.popleft()]:
                if point not in connected:
                    connected.add(point)
                    pending.append(point)
        for group in self.spawns + [self.flags, self.sites, self.loot]:
            for x, y, z in group:
                pos = x // UNIT, y // UNIT, z
                assert pos in connected, (self.name, "Inaccessible", pos)
        assert self.layers <= {floors[p] for p in connected}, (self.name, "Unreachable platform")
        for point in floors.keys() - connected:
            if adjacent[point]:
                raise ValueError(f"{self.name}: isolated passage at {point}")
        return {p: floors[p] for p in floors if p in connected}, adjacent

    def positions(self, floors, count, occupied, seed):
        positions = [center(x, y) for x, y, z in floors if z == 0]
        random = Random(seed)
        random.shuffle(positions)
        positions = positions[: min(count * 24, len(positions))]
        separation = [min((x - a) ** 2 + (y - b) ** 2 for a, b, _ in occupied) for x, y, _ in positions]
        result = []
        for _ in range(count):
            best = max(range(len(positions)), key=separation.__getitem__)
            assert separation[best] >= UNIT * UNIT
            x, y, z = positions[best]
            result.append((x, y, z))
            for i, (a, b, _) in enumerate(positions):
                distance = (x - a) ** 2 + (y - b) ** 2
                if distance < separation[i]:
                    separation[i] = distance
        return result

    def landings(self, floors, occupied):
        return self.positions(floors, DROP_COUNT, occupied + self.loot, 719)

    def source(self):
        floors, _ = self.reachable()
        blocked = set()
        for part in self.parts:
            low, high = part["min"], part["max"]
            if low[2] < UNIT:
                for x in range(low[0] // UNIT, (high[0] - 1) // UNIT + 1):
                    for y in range(low[1] // UNIT, (high[1] - 1) // UNIT + 1):
                        blocked.add((x, y, 0))
        clear = {p: layer for p, layer in floors.items() if p not in blocked}
        occupied = self.sites + self.flags + self.spawns[0] + self.spawns[1]
        self.loot += self.positions(clear, self.supply_count - len(self.loot), occupied + self.loot, 111)
        drops = self.landings(clear, occupied)
        scene = CONTENT / "scene" / f"{self.slug}.json"
        scenery = json.loads(scene.read_text()) if scene.is_file() else self.scenery
        accents = CONTENT / "scene" / f"{self.slug}.brushes.json"
        brushes = json.loads(accents.read_text()) if accents.is_file() else self.brushes
        source = dict(
            id=self.number, slug=self.slug, name=self.name, theme=self.theme, ground=self.ground,
            width=self.width * UNIT, height=self.height * UNIT,
            solids=self.solids, walkable=sorted(self.layers), parts=self.parts,
            ground_texture=self.ground_texture, atlas=self.atlas, cutouts=self.cutouts, scenery=scenery,
            brushes=brushes, props=self.props, lights=self.lights, spawns=self.spawns, flags=self.flags,
            interactions=self.interactions,
            sites=self.sites, drops=drops, loot=self.loot,
        )
        zones = CONTENT / "scene" / f"{self.slug}.zones.json"
        if zones.is_file():
            source["zones"] = json.loads(zones.read_text(encoding="utf-8"))
        return source

    @classmethod
    def bake(cls, data):
        defaults = json.loads((CONTENT / "materials" / "surfaces.json").read_text())
        profiles = {profile["material"]: profile for profile in defaults}
        overrides = data.get("surfaces", [])
        assert len(profiles) == len(defaults)
        assert len({profile["material"] for profile in overrides}) == len(overrides)
        profiles.update((profile["material"], profile) for profile in overrides)
        data = dict(data, surfaces=list(profiles.values()))
        self = cls(data["id"], data["name"], data["theme"], data["ground"],
                   data["width"] // UNIT, data["height"] // UNIT)
        self.layers = set(data["walkable"])
        for field in ("solids", "spawns", "flags", "sites", "loot", "parts", "lights"):
            setattr(self, field, data[field])
        floors, adjacent = self.reachable()
        validate(data, floors)
        zones, portals = navigation(floors, adjacent)
        routes = first_hops(zones, portals)
        print(f"{self.name}: {len(floors)} walkable cells, {len(zones)} areas, "
              f"{len(portals)} portals, {len(self.solids)} solids, {len(self.parts)} parts, "
              f"{len(self.lights)} lights")
        geometry = json.dumps(dict(data, areas=zones, portals=portals),
                              ensure_ascii=False, separators=(",", ":")).encode()
        return b"OBAR\x01\0" + geometry + b"\0" + routes


def overlap(low, high, other_low, other_high):
    return all(a < d and b > c for a, b, c, d in zip(low, high, other_low, other_high))


def validate(data, floors):
    slug = data["slug"]
    assert 0 < len(data["lights"]) <= MAX_LIGHTS
    assert data["width"] % 128 == data["height"] % 128 == 0
    assert len(data["spawns"]) == 2 and all(len(team) == TEAM_SIZE for team in data["spawns"])
    assert len(set(map(tuple, data["drops"]))) == DROP_COUNT == len(data["drops"])
    markers = data["spawns"][0] + data["spawns"][1] + data["sites"] + data["flags"] + data["loot"] + data["drops"]
    for x, y, z in markers:
        assert (x // UNIT, y // UNIT, z) in floors, (slug, "unreachable marker", x, y, z)
    materials = {surface["material"] for surface in data["surfaces"] if surface["tag"]}
    assert data["ground"] in materials
    assert all(brush[3] in materials for brush in data["solids"])
    for (x, y, z), _, _ in data["lights"]:
        for brush in data["solids"]:
            (left, top, base), (right, bottom, _), _, _ = brush
            if left <= x < right and top <= y < bottom:
                assert z < base or z - 8 >= plane(brush, x, y), (slug, "buried light", x, y, z)
    for instance in data["cutouts"] + data["scenery"] + data["brushes"]:
        for key in ("solid", "part", "light"):
            if key in instance and instance[key] is not None:
                assert 0 <= instance[key] < len(data[key + "s"]), (slug, instance)
        assert all(0 <= i < len(data["solids"]) for i in instance.get("solids", []))
    for cutout in data["cutouts"]:
        left, top, right, bottom = cutout["uv"]
        assert 0 <= left < right <= 1 and 0 <= top < bottom <= 1, (slug, cutout)
    for key in ("ground_texture", "atlas"):
        if data.get(key):
            assert (CONTENT / data[key]).is_file(), (slug, data[key])
    bounds = [(low, high) for low, high, _, _ in data["solids"]]
    for part in data["parts"]:
        low, high = part["min"], part["max"]
        assert part["material"] in materials and part["tag"]
        assert all(0 <= a < b for a, b in zip(low, high)), (slug, part)
        assert high[0] <= data["width"] and high[1] <= data["height"], (slug, part)
        for a, b in bounds:
            assert not overlap(a, b, low, high), (slug, "overlap", part, a, b)
        for x, y, z in markers:
            assert not overlap((x - HALF, y - HALF, z), (x + HALF, y + HALF, z + UNIT),
                               low, high), (slug, "blocked marker", part, x, y, z)
        bounds.append((low, high))


def navigation(floors, adjacent):
    by_layer = defaultdict(set)
    for (x, y, _), layer in floors.items():
        by_layer[layer].add((x, y))
    owner = {}
    zones = []
    for layer, remaining in by_layer.items():
        for x, y in sorted(remaining, key=lambda p: (p[1], p[0])):
            if (x, y) not in remaining:
                continue
            best = width = height = 0
            span = NAV_CHUNK - x % NAV_CHUNK
            row = y
            while row < y + NAV_CHUNK - y % NAV_CHUNK and (x, row) in remaining:
                columns = 0
                while columns < span and (x + columns, row) in remaining:
                    columns += 1
                span = columns
                row += 1
                if span * (row - y) > best:
                    width, height = span, row - y
                    best = width * height
            for j in range(y, y + height):
                for i in range(x, x + width):
                    remaining.remove((i, j))
                    owner[layer, i, j] = len(zones)
            left, top, _ = center(x, y)
            right, bottom, _ = center(x + width - 1, y + height - 1)
            zones.append((left, top, right, bottom, layer))
    seams = defaultdict(list)
    for p, layer in floors.items():
        x, y, _ = p
        a = owner[layer, x, y]
        for q in adjacent[p]:
            u, v, _ = q
            if u < x or v < y:
                continue
            b = owner[floors[q], u, v]
            if a != b:
                seams[a, b, u != x, x if u != x else y].append(y if u != x else x)
    portals = []
    for (a, b, east, edge), cells in sorted(seams.items()):
        for _, run in groupby(enumerate(sorted(cells)), key=lambda entry: entry[1] - entry[0]):
            strip = [cell for _, cell in run]
            portals.append((a, b, east, (edge + 1) * UNIT, strip[0] * UNIT + HALF, strip[-1] * UNIT + HALF))
    order = sorted(range(len(zones)), key=lambda index: morton(zones[index]))
    remap = {old: new for new, old in enumerate(order)}
    return [zones[i] for i in order], [(remap[a], remap[b], *p) for a, b, *p in portals]


def morton(zone):
    def spread(coordinate):
        return sum(((coordinate >> bit) & 1) << (bit * 2) for bit in range(coordinate.bit_length()))

    left, top, right, bottom, _ = zone
    return spread((left + right) // 2) | (spread((top + bottom) // 2) << 1)


def first_hops(zones, portals):
    count = len(zones)
    if max(count, len(portals)) >= 65535:
        raise ValueError("Arena exceeds 16-bit navigation indices")
    centers = [((x1 + x2) // 2, (y1 + y2) // 2) for x1, y1, x2, y2, _ in zones]
    neighbors = [[] for _ in zones]
    for portal, (a, b, east, edge, low, high) in enumerate(portals):
        middle = (low + high) // 2
        x, y = (edge, middle) if east else (middle, edge)
        cost = sum(isqrt((x - centers[i][0]) ** 2 + (y - centers[i][1]) ** 2) for i in (a, b))
        neighbors[a].append((b, cost, portal))
        neighbors[b].append((a, cost, portal))
    encoded = bytearray()
    for start in range(count):
        cost = [float("inf")] * count
        cost[start] = 0
        exits = [None] * count
        queue = [(0, start)]
        while queue:
            length, area = heappop(queue)
            if length != cost[area]:
                continue
            for other, weight, portal in neighbors[area]:
                candidate = length + weight
                if candidate < cost[other]:
                    cost[other] = candidate
                    exits[other] = portal if area == start else exits[area]
                    heappush(queue, (candidate, other))
        exits[start] = exits[start - 1]
        if None in exits:
            raise ValueError(f"Unconnected navigation area {start}")
        runs = 0
        for last, portal in enumerate(exits):
            if last + 1 == count or exits[last + 1] != portal:
                encoded.extend(struct.pack("<HH", last, portal))
                runs += 1
        zones[start] = (*zones[start], runs)
    return encoded
