import json
from math import atan2, cos, hypot, radians, sin, sqrt

from builder import Arena, MAPS, UNIT, center
from decks import Walkway


WIDTH, HEIGHT = 56, 44
FRAME_WIDTH, FRAME_HEIGHT = 800, 515
SCALE_X = WIDTH * UNIT / FRAME_WIDTH
SCALE_Y = HEIGHT * UNIT / FRAME_HEIGHT
PITCH = radians(55)
TILT = cos(PITCH) / sin(PITCH)


def vertex(x, y, z):
    return [round(x * SCALE_X, 4), round(y * SCALE_Y + z * TILT, 4), round(z, 4)]


def dome(u, v, cx=0.5, cy=0.5, rx=0.5, ry=0.5):
    return sqrt(max(0, 1 - ((u - cx) / rx) ** 2 - ((v - cy) / ry) ** 2))


def ridge(t, knots):
    for (a, low), (b, high) in zip(knots, knots[1:]):
        if t <= b:
            return low + (t - a) * (high - low) / (b - a)
    return knots[-1][1]


def cells(bounds):
    x, y, right, bottom = bounds
    return (round(x * WIDTH / FRAME_WIDTH), round(y * HEIGHT / FRAME_HEIGHT),
            round(right * WIDTH / FRAME_WIDTH), round(bottom * HEIGHT / FRAME_HEIGHT))


class Retail(Arena):
    def __init__(self, number, slug, name, theme, material, music):
        super().__init__(number, name, theme, material, WIDTH, HEIGHT)
        self.slug = f"retail_{slug}"
        self.ground_texture = f"maps/{self.slug}/ground.png"
        self.atlas = f"maps/{self.slug}/sprites.png"
        self.sheet = json.loads((MAPS / self.slug / "atlas.json").read_text())
        self.interactions["music"] = music

    def animation(self, name, x, y, z, *, part=None, trigger=None, pauses_ms=(), hold=None,
                  on_break=False, stages=(), shuffle=False, cues=None):
        source = json.loads((MAPS / self.slug / "clips.json").read_text())[name]
        w, h = source["width"], source["height"]
        frames = []
        for i, (end, left, top, dx, dy) in enumerate(source["frames"]):
            if hold and i >= hold[0]:
                end += hold[1]
            frames.append([end, left, top, [round(dx * SCALE_X), round(dy * SCALE_Y), 0]])
        anchor = list(map(round, vertex(x + w * 0.5, y + h, z)))
        clip = dict(texture=f"maps/{self.slug}/{name}.png", anchor=anchor,
                    scale=round(SCALE_X * 1000), width=w, height=h, frames=frames)
        if part is not None:
            clip["part"] = part
        if trigger is not None:
            clip["trigger"] = trigger
        if pauses_ms:
            clip["pauses_ms"] = pauses_ms
        if on_break:
            clip.update(on_break=True, hold_last=True)
        if stages:
            clip["stages"] = stages
        if shuffle:
            ids = json.loads((MAPS / self.slug / "art.json").read_text())["clips"][name]
            stock = json.loads((MAPS.parents[1] / "core/src/levels/stock.json").read_text())
            start = 0
            clip["variants"] = []
            for track in ids:
                clip["variants"].append(start)
                start += stock[str(track)]["frames"]
            assert start == len(frames)
        if cues:
            clip["cues"] = cues
        self.interactions.setdefault("animations", []).append(clip)

    def sprite(self, name, x, y, rise=0, base=0.5, solids=(), part=None, profile=None, grid=(8, 8),
               cast_shadow=True, fx=None, canopy=False):
        left, top, w, h = self.sheet["sprites"][name]
        sx, sy = self.sheet["width"], self.sheet["height"]
        depth = h * SCALE_Y - rise * TILT
        item = dict(origin=vertex(x + w * 0.5, y + h, base),
                    size=[round(w * SCALE_X, 4), round(hypot(depth, rise), 4)],
                    uv=[left / sx, top / sy, (left + w) / sx, (top + h) / sy],
                    tilt=round(atan2(depth, rise), 8))
        if len(solids) == 1:
            item["solid"] = solids[0]
        elif solids:
            item["solids"] = solids
        if part is not None:
            item["part"] = part
        if not cast_shadow:
            item["cast_shadow"] = False
        if fx:
            item["fx"] = fx
        if canopy:
            item["canopy"] = True
        if profile:
            columns, rows = grid
            points = []
            triangles = []
            for j in range(rows + 1):
                for i in range(columns + 1):
                    u, v = i / columns, j / rows
                    z = base + profile(u, v)
                    pos = vertex(x + w * u, y + h * v, z)
                    points.append([*pos, round((left + w * u) / sx, 8), round((top + h * v) / sy, 8)])
                    if i < columns and j < rows:
                        a = len(points) - 1
                        b = a + columns + 1
                        triangles.extend((a, a + 1, b + 1, a, b + 1, b))
            item.update(vertices=points, indices=triangles)
        self.cutouts.append(item)
        return item

    def facets(self, name, x, y, solids, corners, faces):
        rise = max(p[2] for p in corners)
        item = self.sprite(name, x, y, rise, 0, solids)
        left, top, _, _ = self.sheet["sprites"][name]
        points, triangles = [], []
        for face in faces:
            start = len(points)
            for corner in face:
                dx, dy, height = corners[corner]
                u, v = (left + dx) / self.sheet["width"], (top + dy) / self.sheet["height"]
                points.append([*vertex(x + dx, y + dy, height), round(u, 8), round(v, 8)])
            for i in range(2, len(face)):
                triangles.extend((start, start + i - 1, start + i))
        item.update(vertices=points, indices=triangles)

    def relief(self, name, x, y, rise, solids, profile, grid):
        item = self.sprite(name, x, y, rise, 0, solids=solids, profile=profile, grid=grid, cast_shadow=False)
        vertices, indices = item["vertices"], item["indices"]
        raised = []
        for offset in range(0, len(indices), 3):
            face = indices[offset:offset + 3]
            if any(vertices[i][2] > 0 for i in face):
                raised.extend(face)
        columns, rows = grid
        stride = columns + 1
        boundary = (
            (range(stride), 0, 1),
            (range(columns, len(vertices), stride), -1, 0),
            (range(rows * stride + columns, rows * stride - 1, -1), 0, -1),
            (range(rows * stride, -1, -stride), 1, 0),
        )
        for side, du, dv in boundary:
            for a, b in zip(side, side[1:]):
                p, q = vertices[a], vertices[b]
                if not (p[2] or q[2]):
                    continue
                first = len(vertices)
                vertices.extend((p, q))
                for px, py, _, u, v in (p, q):
                    vertices.append([px, py, 0,
                                     round(u + du / self.sheet["width"], 8),
                                     round(v + dv / self.sheet["height"], 8)])
                if p[2]:
                    raised.extend((first, first + 2, first + 1))
                if q[2]:
                    raised.extend((first + 1, first + 2, first + 3))
        used = {vertex: i for i, vertex in enumerate(sorted(set(raised)))}
        item.update(vertices=[vertices[i] for i in used], indices=[used[i] for i in raised])

    def footprint(self, material, height, *rectangles):
        covered = set()
        for rect in rectangles:
            x, y, right, bottom = cells(rect)
            covered.update((i, j) for j in range(y, bottom) for i in range(x, right))
        ids = []
        while covered:
            x, y = min(covered, key=lambda p: (p[1], p[0]))
            w = d = 1
            while (x + w, y) in covered:
                w += 1
            while all((i, y + d) in covered for i in range(x, x + w)):
                d += 1
            covered.difference_update((i, j) for j in range(y, y + d) for i in range(x, x + w))
            ids.append(self.wall(x, y, w, d, material, height))
        return ids

    def breakable(self, material, tag, height, bounds, hp=0):
        x, y, right, bottom = cells(bounds)
        return self.part(x, y, right - x, bottom - y, height, material, tag, health=hp)

    def start(self, flags, sites, formations):
        self.flags = [center(*p) for p in flags]
        self.sites = [center(*p) for p in sites]
        for x, y, dx, dy in formations:
            self.spawns.append([center(x + dx * rank + dy * file, y + dy * rank - dx * file)
                                for rank in (0, -2) for file in (0, -2, 2, -4, 4)])

    def clusters(self, tag, mesh, material, height, positions):
        for x, y in positions:
            self.part(x, y, 1, 1, height, material, tag, mesh)

    def span(self, x, y, width, material, height=64, depth=3):
        length = 3 * height // UNIT
        walk = [self.ramp(x - length, y, "East", depth, material, height),
                self.deck(x, y, width, depth, material, height),
                self.ramp(x + width, y, "West", depth, material, height)]
        self.loot.append(center(x + width // 2, y + depth // 2, height))
        return walk


def monitor(club, x, y, side):
    wall = club.wall(x, y, 2, 5, "Timber", 109)
    low, high, _, _ = club.solids[wall]
    club.brushes.append(dict(shape="block", lo=low, hi=high, edge=3, tint=[40, 45, 59],
                             solid=wall, replace=True))
    front = high[0] if side > 0 else low[0]
    center_x = low[0] + UNIT
    for radius, color, depth in ((28, [113, 115, 129], 0.5), (25, [14, 14, 18], 1),
                                 (20, [29, 33, 40], 1.5), (9, [68, 61, 58], 2)):
        grille = [[round(center_x + radius * cos(radians(a)), 3),
                   round(high[1] + depth, 3), round(54 + radius * sin(radians(a)), 3)]
                  for a in range(0, 360, 20)]
        club.brushes.append(dict(shape="cap", points=grille, normal=[0, 1, 0],
                                 tint=color, solid=wall))
    for y_offset in (13, 118):
        for i in range(4):
            slot = low[1] + y_offset + i * 7
            club.brushes.append(dict(shape="block", lo=[low[0] + 8, slot, 109],
                                     hi=[high[0] - 8, slot + 4, 110], edge=0,
                                     tint=[12, 14, 17], solid=wall))
    for speaker in (40, 120):
        middle = low[1] + speaker
        for z, size in ((38, 31), (86, 15)):
            for offset, radius, tone in (
                (0.25, size, [94, 103, 113]), (0.5, size - 2, [15, 17, 26]),
                (0.75, size - 6, [29, 33, 40]), (1, size // 3, [52, 48, 50]),
            ):
                face = [[front + offset * side, round(middle + radius * cos(radians(a)), 3),
                         round(z + radius * sin(radians(a)), 3)] for a in range(0, 360, 20)]
                club.brushes.append(dict(shape="cap", points=face, normal=[side, 0, 0],
                                         tint=tone, solid=wall))


def dj_slaughter():
    club = Retail(4, "dj_slaughter", "Vybíjená", "Fair", "Carpet", 65861)
    club.interactions["pulses"] = [
        dict(light=i, period=period, phase=offset, minimum=floor)
        for i, (period, offset, floor) in enumerate((
            (120, 0, 43), (60, 30, 67), (120, 60, 38), (60, 0, 67),
            (120, 30, 56), (120, 60, 43), (60, 0, 29), (60, 30, 29),
        ))
    ]
    stage = club.footprint("Timber", 330, (0, 0, 800, 160), (0, 160, 40, 233),
                          (0, 233, 20, 310), (670, 160, 800, 180),
                          (760, 180, 800, 300), (775, 300, 800, 365))

    def speakers(u, v):
        bottom = 0.99 if u > 0.81 else 0.87
        return max(0, min(330, (bottom - v) * 470))

    club.relief("stage", 0, 0, 330, stage, speakers, (64, 12))
    backstage = round(speakers(0, 0) * TILT, 4)
    club.brushes.append(dict(shape="block", lo=[0, 0.5, 0], hi=[WIDTH * UNIT, backstage, 0.5],
                             edge=0, tint=[55, 62, 78], solid=stage[0]))
    club.animation("turntable", 448, 81, 208)
    club.animation("disc_jockey", 463, 63, 237)
    for section in club.span(16, 16, 24, "Steel"):
        Walkway(club, section).steel(disco=True)
    for x in (16, 27, 39):
        club.wall(x, 16, 1, 1, "Steel", 48)
    monitor(club, 10, 29, 1)
    monitor(club, 44, 29, -1)
    club.clusters("audio case", "crate", "Timber", 35,
                  [(11, 24), (12, 24), (11, 25), (44, 24), (43, 24), (44, 25),
                   (16, 35), (17, 35), (38, 35), (39, 35)])
    for x in (12, 43):
        club.part(x, 25, 1, 1, 42, "Glass", "light box", "window")
    for x, y, z, radius, color in (
        (6, 18, 96, 235, (133, 149, 255)), (17, 20, 124, 345, (230, 246, 145)),
        (33, 14, 177, 229, (195, 141, 255)), (44, 15, 127, 432, (255, 186, 72)),
        (31, 32, 123, 531, (255, 144, 71)), (51, 18, 112, 260, (133, 149, 255)),
        (12, 25, 68, 148, (91, 225, 251)), (43, 25, 68, 148, (255, 117, 184)),
    ):
        club.light(x, y, z, radius, color)
    club.start([(3, 32), (52, 32)], [(36, 17, 64), (35, 38)],
               [(7, 32, 1, 0), (48, 32, -1, 0)])
    return club


def bedtime_story():
    meadow = Retail(5, "bedtime_story", "Na dobrou noc", "Grove", "Grass", 65868)
    house = meadow.footprint("Timber", 162, (444, 210, 592, 246), (444, 293, 597, 329))
    for section in meadow.span(31, 21, 11, "Timber", depth=4):
        Walkway(meadow, section).planks(moss=False)

    def mushroom(u, v):
        stem = ridge(v, [(0, 130), (0.77, 116), (0.93, 0), (1, 0)])
        cap = dome(u, v, cy=0.4, ry=0.405)
        return stem + cap * 154

    meadow.sprite("doorstep", 425, 254)
    meadow.sprite("toadstool", 417, 113, 250, solids=house, profile=mushroom, grid=(18, 18), canopy=True)
    meadow.animation("butterfly", 467, 163, 297, shuffle=True)
    stones = meadow.footprint("Stone", 67, (232, 103, 263, 161), (263, 117, 286, 161))
    meadow.sprite("rocks", 227, 103, 54, solids=stones, profile=lambda u, v: 66 * dome(u, v))
    log = meadow.footprint("Timber", 55, (570, 418, 591, 468), (591, 404, 610, 468),
                           (610, 388, 634, 451), (634, 374, 655, 429), (655, 360, 702, 402))
    meadow.sprite("fallen_log", 568, 360, 63, solids=log,
                  profile=lambda u, v: 66 * dome(u + v, 0.5, 0.89, rx=0.36), grid=(12, 12))
    rabbit = meadow.part(46, 35, 2, 3, 44, "Canvas", "rabbit", health=34)
    meadow.animation("rabbit", 617, 345, 20, part=rabbit, shuffle=True)
    meadow.animation("rabbit_fall", 617, 345, 20, part=rabbit, on_break=True,
                     cues=dict(bank=65537, broken=1))
    branch = 73
    nest = meadow.breakable("Grass", "nest bush", branch, (161, 341, 288, 404), 69)
    meadow.sprite("nest_bush", 154, 306, branch, part=nest, profile=lambda u, v: 76 * dome(u, v))
    bird = meadow.part(18.25, 30.5, 1, 1, 64, "Canvas", "nestling", health=34, base=branch)
    meadow.animation("bird", 236, 307, 83, part=bird, shuffle=True,
                     cues=dict(bank=65537, markers=[[10, 0]]))
    meadow.animation("bird_fall", 236, 307, 83, part=bird, on_break=True,
                     cues=dict(bank=65537, broken=2))
    mouse = meadow.part(18, 9, 1, 1, 42, "Stone", "mouse burrow", health=34)
    meadow.interactions["sentries"] = [
        dict(body=mouse, weapon="Pistol", interval=180, windup=26, duration=90, exposure=[26, 64],
             retreat_if_empty=True, lanes=[
            dict(min=[656, 274, 0], max=[1792, 355, 30], muzzle=[657, 309, 16], facing=[1, 0, 0]),
            dict(min=[0, 274, 0], max=[508, 355, 30], muzzle=[486, 309, 16], facing=[-1, 0, 0]),
        ])
    ]
    for lane, (name, y) in enumerate((("mouse_right", 78), ("mouse_left", 73))):
        meadow.animation(name, 240, y, 73, part=mouse, trigger=[0, lane],
                         cues=dict(bank=65537, shot=4, broken=3))
        meadow.animation(name + "_fall", 240, y, 73, part=mouse, trigger=[0, lane], on_break=True)
    berry = meadow.breakable("Grass", "berry bush", 53, (70, 150, 151, 187), 57)
    meadow.sprite("berry_bush", 61, 127, 53, part=berry, profile=lambda u, v: 61 * dome(u, v))
    meadow.clusters("chanterelle", "meadow/toadstool", "Grass", 32,
                    [(14, 14), (22, 10), (28, 27), (43, 29), (48, 36), (39, 39)])
    meadow.clusters("garden pot", "meadow/crock", "Tile", 27, [(30, 26), (30, 27), (42, 26)])
    for x, y, z, color in ((29, 23, 85, (254, 211, 132)), (43, 23, 85, (253, 199, 101)),
                           (34, 29, 51, (255, 190, 96)), (17, 26, 108, (252, 246, 165)),
                           (43, 35, 115, (187, 244, 215)), (10, 12, 84, (212, 219, 255))):
        meadow.light(x, y, z, 189, color)
    meadow.start([(2, 24), (53, 21)], [(38, 22, 64), (33, 34)],
                 [(6, 24, 1, 0), (50, 21, -1, 0)])
    return meadow


def steel_works():
    mill = Retail(6, "steel_works", "Noční směna", "Mill", "Steel", 65863)
    drum = mill.footprint("Steel", 143, (232, 148, 410, 220), (200, 190, 232, 220),
                          (127, 220, 367, 296), (162, 296, 320, 342), (220, 240, 300, 370),
                          (320, 296, 342, 315), (367, 232, 390, 256))

    def cylinder(u, v):
        axis = max(0, min(1, ((u - 0.30) * 0.44 - (v - 0.72) * 0.47) / (0.44 ** 2 + 0.47 ** 2)))
        return 143 * dome(u, v, cx=0.30 + axis * 0.44, cy=0.72 - axis * 0.47, rx=0.34, ry=0.31)

    mill.sprite("steel_drum", 129, 99, 143, solids=drum, profile=cylinder, grid=(20, 20))
    crucibles = mill.footprint("Steel", 89, (685, 148, 799, 245), (695, 254, 799, 362))
    mill.sprite("crucibles", 675, 143, 89, solids=crucibles, cast_shadow=False, fx="Heat",
                profile=lambda u, v: 89 * dome(u, (v * 2) % 1), grid=(10, 16))
    ladle = mill.footprint("Steel", 87, (641, 0, 743, 60))
    mill.sprite("ladle", 635, 0, 87, solids=ladle, profile=lambda u, v: 87 * dome(u, v), cast_shadow=False)
    stacks = mill.footprint("Steel", 63, (447, 450, 524, 515), (136, 0, 168, 27),
                            (579, 0, 610, 30), (0, 390, 36, 431), (0, 0, 27, 23),
                            (0, 496, 447, 515), (524, 507, 623, 515), (724, 507, 799, 515))
    mill.sprite("pipes", 422, 447, 33, solids=stacks, cast_shadow=False,
                profile=lambda u, v: 61 * max(dome(u, v, 0.31, 0.50, 0.19, 0.40),
                                               dome(u, v, 0.68, 0.50, 0.19, 0.40)),
                grid=(16, 8))
    mill.interactions["pipes"] = [
        dict(min=[320, 61, 0], max=[384, 67, 41], exit=[336, 79, 16], facing=[0, 1, 0], outlet=3, delay=120),
        dict(min=[1312, 93, 0], max=[1376, 99, 41], exit=[1326, 106, 16], facing=[0, 1, 0], outlet=4, delay=120),
        dict(min=[992, 1213, 0], max=[1068, 1219, 41], exit=[1033, 1203, 16], facing=[0, -1, 0], outlet=2, delay=120),
        dict(min=[1106, 1213, 0], max=[1184, 1219, 41], exit=[1120, 1203, 16], facing=[0, -1, 0], outlet=0, delay=120),
        dict(min=[93, 1056, 0], max=[99, 1184, 41], exit=[106, 1118, 16], facing=[1, 0, 0], outlet=1, delay=120),
    ]
    for pipe in mill.interactions["pipes"]:
        pipe["cues"] = dict(bank=65538, hit=1, shot=2)
    mill.sprite("truss", 0, 0, 57, 198, canopy=True)
    mill.animation("crane", 538, -347, 220, hold=(60, 10000),
                   cues=dict(bank=65538, centered=True, markers=[[0, 0]]),
                   pauses_ms=[30000, 50000, 35000, 55000, 40000, 60000, 45000])
    mill.sprite("lamp", 713, 0, 174, 114)
    mill.sprite("support", 736, 323, 226)
    boxes = mill.breakable("Timber", "foundry boxes", 63, (623, 475, 724, 515), 123)
    mill.sprite("crates", 551, 425, 62, part=boxes, profile=lambda u, v: min(63, 225 * (1 - v)))
    for section in mill.span(20, 7, 18, "Steel", 96):
        Walkway(mill, section).steel(disco=False)
    for x in (20, 37):
        mill.wall(x, 7, 1, 1, "Steel", 80)
    mill.clusters("shipping crate", "crate", "Timber", 33,
                  [(32, 27), (32, 28), (33, 28), (39, 39), (38, 39), (10, 34), (11, 34)])
    mill.clusters("cooling pipe", "spool", "Steel", 44, [(15, 11), (39, 11), (33, 18)])
    for x, y, z, radius, color in (
        (51, 17, 116, 248, (255, 104, 51)), (54, 9, 128, 267, (255, 224, 159)),
        (17, 21, 174, 192, (187, 208, 247)), (23, 13, 174, 209, (192, 209, 250)),
        (25, 9, 139, 231, (123, 191, 255)), (37, 9, 139, 231, (123, 191, 255)),
        (33, 40, 78, 214, (241, 150, 100)), (3, 34, 82, 195, (193, 237, 247)),
    ):
        mill.light(x, y, z, radius, color)
    mill.start([(2, 22), (47, 21)], [(35, 8, 96), (42, 35)],
               [(6, 22, 1, 0), (43, 21, -1, 0)])
    return mill


def malaria():
    jungle = Retail(7, "malaria", "Malárie", "Grove", "Grass", 65869)
    cliff = jungle.footprint("Stone", 117, (120, 0, 312, 77), (250, 77, 325, 108),
                             (290, 108, 353, 137), (313, 137, 352, 175))
    def escarpment(u, v):
        shelf = dome(u, v, 0.48 + 0.49 * v, 0.1, 0.5, 0.97)
        edge = min(u, 1 - u, v, 1 - v)
        return min(117 * shelf, 860 * edge)

    jungle.relief("cliff", 110, 0, 117, cliff, escarpment, (22, 16))
    stones = jungle.footprint("Stone", 64, (334, 376, 395, 445), (395, 354, 454, 406))

    def outcrop(u, v):
        return max(49 * dome(u, v, 0.26, 0.64, 0.25, 0.32) ** 2,
                   64 * dome(u, v, 0.48, 0.47, 0.29, 0.32) ** 2,
                   56 * dome(u, v, 0.73, 0.27, 0.25, 0.25) ** 2)

    jungle.relief("rocks", 317, 347, 64, stones, outcrop, (24, 18))
    roots = jungle.footprint("Timber", 134, (586, 237, 651, 284))
    jungle.sprite("canopy", 432, 61, 190, solids=roots, fx="Wind",
                  profile=lambda u, v: 174 * (1 - v) + 124 * dome(u, v, cy=0.4, ry=0.46),
                  grid=(20, 16))
    for name, x, y, base, rise in (
        ("upper_fern", 492, 0, 214, 72), ("left_branch", 0, 0, 206, 129),
        ("top_branch", 280, 0, 234, 117), ("right_branch", 670, 390, 118, 63),
        ("large_leaves", 273, 208, 235, 87), ("small_leaves", 235, 88, 192, 52),
        ("lower_fern", 690, 320, 104, 120), ("trunk", 0, 0, 156, 286),
        ("near_leaves", 0, 236, 220, 244),
    ):
        jungle.sprite(name, x, y, rise, base, fx="Wind" if name != "trunk" else None, canopy=True,
                      profile=lambda u, v: rise * (1 - v) + 25 * dome(u, v))
    for section in jungle.span(19, 16, 13, "Timber", 96):
        Walkway(jungle, section).planks(moss=True)
    for x in (19, 31):
        jungle.wall(x, 16, 1, 1, "Timber", 80)
    jungle.clusters("hollow branch", "jungle/hollow", "Timber", 28,
                    [(15, 23), (16, 23), (38, 27), (39, 27), (34, 34), (11, 33)])
    jungle.clusters("fern", "fern", "Grass", 37, [(12, 12), (31, 10), (37, 26), (23, 31), (33, 33)])
    for x, y, z, color in ((25, 16, 143, (255, 228, 115)), (26, 19, 44, (204, 246, 147)),
                           (8, 24, 53, (214, 230, 111)), (40, 20, 67, (127, 185, 87)),
                           (35, 33, 74, (232, 247, 147)), (38, 8, 103, (154, 216, 117))):
        jungle.light(x, y, z, 186, color)
    jungle.start([(2, 23), (53, 24)], [(31, 17, 96), (39, 32)],
                 [(6, 23, 1, 0), (49, 24, -1, 0)])
    return jungle


def eight_bit():
    grid = Retail(8, "eight_bit", "V zajetí 8-bitu", "Mill", "Tile", 65864)
    portals = [(30, 185, 105, 243), (442, 67, 515, 131), (694, 377, 770, 440)]
    grid.interactions["portals"] = [
        dict(min=[round(x * SCALE_X), round(y * SCALE_Y), 0],
             max=[round(right * SCALE_X), round(bottom * SCALE_Y), 9],
             landing=[round((x + 10) * SCALE_X), round((y + 10) * SCALE_Y), 0],
             exits=[j for j in range(len(portals)) if j != i])
        for i, (x, y, right, bottom) in enumerate(portals)
    ]
    box = grid.solid(7, 27, 9, 7, 64, "Steel", accessible=True)
    Walkway(grid, grid.ramp(1, 29, "East", 3, "Glass", 64)).wire()
    Walkway(grid, grid.ramp(16, 29, "West", 3, "Glass", 64)).wire()
    grid.loot.append(center(12, 30, 64))
    cuboid = [(0, 1, 2, 3), (3, 2, 5, 6), (1, 4, 5, 2)]
    grid.facets("crate", 58, 250, [box], [
        (23, 0, 64), (159, 13, 64), (142, 84, 64), (0, 73, 64),
        (180, 86, 0), (167, 149, 0), (43, 142, 0),
    ], cuboid)
    sphere = grid.footprint("Glass", 109, (577, 109, 702, 166))
    grid.sprite("dome", 576, 80, 107, solids=sphere,
                profile=lambda u, v: 109 * dome(u, v), grid=(16, 10))
    pyramid = grid.footprint("Steel", 144, (303, 150, 422, 257))
    grid.facets("pyramid", 300, 106, pyramid, [
        (58, 0, 144), (120, 59, 8), (107, 148, 8), (0, 138, 8), (19, 47, 8),
    ], [(0, 1, 2), (0, 2, 3), (0, 3, 4)])
    column = grid.footprint("Steel", 86, (126, 73, 174, 123))
    grid.facets("upright", 133, 55, column, [
        (5, 0, 86), (33, 0, 86), (25, 43, 86), (0, 43, 86),
        (36, 23, 8), (33, 68, 8), (7, 68, 8),
    ], cuboid)
    for name, tag, x, y, bounds, height, hp, stages in (
        ("left_wall", "guard wall", 54, 49, (58, 73, 110, 123), 88, 306, [0, 102, 204]),
        ("upper_crate", "upper crate", 506, 256, (522, 262, 598, 305), 47, 136, [0, 68]),
        ("lower_crate", "lower crate", 507, 376, (533, 390, 609, 429), 47, 136, [0, 68]),
    ):
        part = grid.breakable("Glass", tag, height, bounds, hp)
        grid.animation(name + "_fall", x, y, 4, part=part, on_break=True, stages=stages,
                       cues=dict(bank=65536, hit=3, broken=4))
    shield = grid.breakable("Glass", "guard screen", 91, (191, 116, 251, 127), 68)
    grid.animation("screen_fall", 175, 55, 6, part=shield, on_break=True, stages=[0, 34],
                   cues=dict(bank=65536, hit=3, broken=4))
    guard = grid.part(15, 7, 1, 2, 45, "Steel", "guard post", health=272)
    grid.sprite("hatch", 199, 77, 0, part=guard)
    grid.interactions["sentries"] = [
        dict(body=guard, shield=shield, weapon="Shotgun", interval=180, windup=35, duration=65, exposure=[24, 45],
             crossfire_lockout=True, exclusions=[
            dict(min=[428, 200, 0], max=[562, 336, 76]),
            dict(min=[448, 25, 0], max=[544, 137, 31]),
        ], lanes=[
            dict(min=[576, 219, 0], max=[1758, 317, 31], muzzle=[582, 262, 16], facing=[1, 0, 0]),
            dict(min=[448, 350, 0], max=[544, 880, 31], muzzle=[495, 372, 16], facing=[0, 1, 0]),
        ])
    ]
    grid.animation("guard_right", 199, 77, 54, part=guard, trigger=[0, 0],
                   cues=dict(bank=65536, shot=0))
    grid.animation("guard_down", 199, 77, 54, part=guard, trigger=[0, 1],
                   cues=dict(bank=65536, shot=0))
    grid.animation("guard_fall", 175, 22, 8, part=guard, on_break=True,
                   cues=dict(bank=65536, hit=1, broken=2))
    for x, y, color in ((4, 18, (91, 233, 255)), (33, 8, (254, 121, 177)),
                        (51, 35, (165, 141, 255)), (13, 30, (165, 202, 255)),
                        (15, 8, (255, 75, 96)), (45, 11, (185, 225, 255))):
        grid.light(x, y, 122, 240, color)
    grid.start([(2, 23), (54, 22)], [(44, 17), (41, 32)],
               [(7, 22, 1, 0), (50, 22, -1, 0)])
    return grid


def exitus():
    yard = Retail(9, "exitus", "Exitus", "Grove", "Grass", 65862)
    yard.interactions["vampires"] = dict(
        texture=f"maps/{yard.slug}/vampires.png", speed=96, limit=4,
        spawns=[[1024, 480, 0], [1248, 352, 0], [416, 944, 0], [672, 1168, 0],
                [1440, 752, 0], [1056, 224, 0], [304, 1024, 0], [1536, 864, 0]],
    )
    yard.interactions["currents"] = [
        dict(path=[[0, 488, 0], [120, 439, 0], [241, 411, 0], [338, 348, 0],
                   [392, 211, 0], [463, 88, 0], [496, 0, 0]], radius=35)
    ]
    stream = yard.footprint("Sand", 13, (0, 140, 140, 175), (140, 110, 180, 135),
                            (185, 0, 225, 50), (225, 0, 259, 17), (123, 129, 157, 150), (0, 175, 17, 200))
    walk = yard.span(11, 5, 4, "Timber", 32, depth=4)

    def boardwalk(u, v):
        across = u + (v - 0.5) * 0.28
        banks = min(across - 0.06, 0.94 - across, u, 1 - u) * 158
        edge = min(v - 0.03 - 0.17 * u, 0.83 + 0.17 * u - v) * 260
        return max(0, min(32, banks, edge))

    yard.relief("bridge", 112, 33, 32, stream + walk, boardwalk, (20, 16))
    rocks = yard.footprint("Stone", 65, (343, 421, 386, 456), (370, 399, 410, 430),
                           (385, 368, 441, 409), (427, 349, 541, 387), (541, 373, 583, 410))

    def boulders(u, v):
        return 63 * max(dome(u, v, x, y, rx, ry) for x, y, rx, ry in (
            (0.13, 0.81, 0.09, 0.14), (0.20, 0.63, 0.08, 0.13), (0.32, 0.48, 0.13, 0.16),
            (0.46, 0.28, 0.13, 0.18), (0.67, 0.26, 0.1, 0.19), (0.83, 0.49, 0.1, 0.15)))

    yard.relief("rocks", 330, 322, 63, rocks, boulders, (22, 14))
    yard.sprite("upper_pine", 625, 0, 128, 104, fx="Wind")
    yard.sprite("lower_pine", 678, 250, 146, 132, fx="Wind")
    grave = yard.footprint("Stone", 73, (413, 93, 549, 138), (428, 134, 486, 167))
    yard.sprite("grave", 404, 56, 106, 1, solids=grave)
    for name, tag, material, x, y, bounds, height in (
        ("cross", "oak cross", "Timber", 664, 113, (667, 259, 713, 297), 188),
        ("twins", "twin markers", "Timber", 82, 237, (96, 277, 178, 359), 86),
        ("wood", "birch cross", "Timber", 294, 361, (311, 406, 346, 446), 79),
        ("shrub", "juniper", "Grass", 50, 71, (67, 114, 110, 140), 55),
    ):
        marker = yard.breakable(material, tag, height, bounds)
        yard.sprite(name, x, y, height, 1, part=marker)
    yard.clusters("urn", "planter", "Tile", 28,
                  [(29, 12), (39, 8), (13, 26), (24, 34), (46, 25), (49, 26)])
    for x, y, z, color in ((12, 8, 92, (171, 224, 255)), (31, 14, 54, (127, 237, 197)),
                           (49, 25, 82, (255, 202, 111)), (10, 25, 74, (183, 197, 250)),
                           (26, 34, 89, (255, 186, 98)), (38, 35, 57, (132, 225, 233))):
        yard.light(x, y, z, 220, color)
    yard.start([(2, 19), (53, 17)], [(39, 14), (41, 36)],
               [(6, 19, 1, 0), (49, 17, -1, 0)])
    return yard
