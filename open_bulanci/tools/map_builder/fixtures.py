from builder import UNIT


def preview(data):
    landmarks = {
        "mill": ("Warehouse", [1024, 768, 42], 29.79, 43, 0.81, 2.58),
        "grove": ("Grove", [4096, 4096, 42], -23.49, 43, 0.79, 2.58),
        "fair": ("Market", [1152, 896, 42], -37.24, 43, 0.81, 2.58),
        "castle": ("Castle", [1072, 862, 81], -23.49, 43, 0.85, 2.58),
        "retail_dj_slaughter": ("DJ Club", [1030, 459, 55], 0, 55, 0.68, 0),
        "retail_bedtime_story": ("Bedtime", [1180, 652, 60], 0, 55, 0.66, 0),
        "retail_steel_works": ("Steelworks", [606, 704, 66], 0, 55, 0.59, 0),
        "retail_malaria": ("Malaria", [1250, 676, 75], 0, 55, 0.55, 0),
        "retail_eight_bit": ("8-bit", [745, 548, 37], 0, 55, 0.53, 0),
        "retail_exitus": ("Exitus", [1356, 589, 62], 0, 55, 0.56, 0),
    }
    label, center, yaw, pitch, zoom, orbit = landmarks[data["slug"]]
    data["short_name"] = label
    data["preview"] = dict(center=center, yaw=yaw, pitch=pitch, zoom=zoom, orbit=orbit)


def fixtures(arena, drops):
    markers = arena.spawns[0] + arena.spawns[1] + arena.sites + arena.flags + arena.loot + drops
    occupied = {(x // UNIT, y // UNIT) for x, y, _ in markers}
    for low, high, _, _ in arena.solids:
        occupied.update((x, y) for y in range(low[1] // UNIT, high[1] // UNIT)
                        for x in range(low[0] // UNIT, high[0] // UNIT))
    parts = {
        "crate": ("Timber", "shipping crate", 31, 31, 32),
        "spool": ("Timber", "yarn spool", 27, 27, 41),
        "sack": ("Canvas", "flour sack", 28, 26, 34),
        "pillow": ("Canvas", "feather cushion", 31, 27, 19),
        "sign": ("Timber", "signboard", 31, 10, 52),
        "planter": ("Tile", "flowerpot", 28, 28, 35),
        "logs": ("Timber", "firewood", 32, 26, 23),
        "window": ("Glass", "display pane", 32, 6, 48),
    }

    stacks = []

    def place(x, y, mesh):
        material, tag, w, d, h = parts[mesh]
        for distance in range(4):
            for dx in range(-distance, distance + 1):
                for dy in (distance - abs(dx), abs(dx) - distance):
                    u, v = x + dx, y + dy
                    if not (1 <= u < arena.width - 1 and 1 <= v < arena.height - 1):
                        continue
                    if (u, v) in occupied:
                        continue
                    neighbors = ((u + 1, v), (u - 1, v), (u, v - 1), (u, v + 1))
                    if sum(p in occupied for p in neighbors) > 2:
                        continue
                    occupied.add((u, v))
                    return arena.part(u + (UNIT - w) / (UNIT * 2), v + (UNIT - d) / (UNIT * 2),
                                      w / UNIT, d / UNIT, h, material, tag, mesh)
        raise ValueError(f"{arena.name}: no room for {mesh} near {x},{y}")

    if arena.slug == "mill":
        for x, y in ((6, 4), (10, 35)):
            place(x + 2, y + 3, "spool")
            place(x + 8, y + 7, "spool")
            place(x + 1, y + 7, "pillow")
        for x, y in ((38, 4), (36, 32)):
            left = place(x + 1, y + 8, "crate")
            right = place(x + 2, y + 8, "crate")
            stacks.append(((left, right), ("crate", "pillow")))
            place(x + 1, y + 9, "sack")
            place(x + 8, y + 1, "window")
            place(x + 9, y + 1, "window")
        for x, y in ((21, 8), (20, 32), (46, 16), (54, 36)):
            place(x, y, "crate")
            place(x + 1, y, "sack")
    elif arena.slug == "fair":
        for (x, y, _), _, _ in arena.lights[2:14]:
            u, v = x // UNIT, y // UNIT
            place(u + 1, v + 1, "window")
            place(u - 3, v + 2, "planter")
            if u % 2:
                place(u + 3, v + 1, "sack")
            else:
                base = place(u + 3, v + 1, "crate")
                stacks.append(((base,), ("planter",)))
        for x, y in ((14, 12), (31, 7), (40, 43), (56, 49)):
            place(x, y, "sign")
    elif arena.slug == "grove":
        for (x, y, _), _, color in arena.lights:
            u, v = x // UNIT, y // UNIT
            if color == (255, 202, 111):
                place(u - 5, v + 1, "logs")
                place(u - 5, v + 2, "sack")
                place(u + 4, v - 4, "window")
            elif color == (255, 178, 98):
                place(u + 3, v - 2, "crate")
                place(u - 4, v + 1, "logs")
            elif color == (152, 238, 204):
                place(u - 3, v - 3, "planter")
                base = place(u + 2, v + 3, "crate")
                stacks.append(((base,), ("logs",)))
            else:
                place(u - 5, v + 3, "sign")
                place(u + 4, v + 4, "crate")
    elif arena.slug == "castle":
        for x, y in ((8, 8), (86, 8), (7, 67), (86, 67), (31, 4), (68, 4), (36, 70), (72, 70)):
            base = place(x, y, "crate")
            stacks.append(((base,), ("sack",)))
            place(x + 1, y, "sack")
            place(x, y + 1, "logs")
        for x, y in ((18, 19), (37, 17), (56, 23), (79, 25), (19, 51), (41, 58), (53, 56), (80, 51)):
            place(x, y, "planter")
            place(x + 1, y, "pillow")

    for supports, loads in stacks:
        bases = [arena.parts[i] for i in supports]
        left, top, _ = bases[0]["min"]
        right, bottom, base = bases[-1]["max"]
        for mesh in loads:
            material, tag, w, d, h = parts[mesh]
            arena.part((left + right - w) / (UNIT * 2), (top + bottom - d) / (UNIT * 2),
                       w / UNIT, d / UNIT, h, material, tag, mesh, base=base)
            base += h

    if arena.slug == "mill":
        for x, y in ((18, 16), (41, 30)):
            assert all((u, y) not in occupied for u in range(x, x + 5))
            for u in (x, x + 4):
                for base in (0, UNIT):
                    arena.part(u, y, 1, 1, UNIT, "Timber", "shipping crate", "crate", base=base)
            arena.part(x, y, 5, 1, 6, "Timber", "warehouse shelf", base=2 * UNIT)
            for slot, mesh in enumerate(("spool", "crate", "sack"), 1):
                material, tag, w, d, h = parts[mesh]
                arena.part(x + slot + (UNIT - w) / (UNIT * 2), y + (UNIT - d) / (UNIT * 2),
                           w / UNIT, d / UNIT, h, material, tag, mesh, base=2 * UNIT + 6)
