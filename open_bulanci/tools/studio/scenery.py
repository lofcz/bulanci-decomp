from importlib import import_module
from inspect import getmembers, isfunction
from math import cos, sin, tau
from pathlib import Path
import struct
import sys

import numpy as np

from geometry import read
from objectives import crescent, star
from rig import bind
from shape import sculta


TIMBER = 1
STEEL = 3
CANVAS = 4
STONE = 6
PAINT = 10
SCARLET = 11
CRIMSON = 12
VERMILION = 13
STEM = 14
SHINGLES = 20
WINDOW = 23
CAPS = (SCARLET, CRIMSON, VERMILION)
OAK = (255, 242, 211)
WALNUT = (158, 133, 119)
BLACK = (60, 42, 34)
COPPER = (183, 98, 42)
GOLD = (249, 180, 53)
CREAM = (252, 235, 190)
WHITE = (255, 255, 255)
VERTEX = np.dtype([("pos", "<f4", 3), ("normal", "<f4", 3), ("uv", "<f4", 2),
                   ("color", "u1", 4), ("surface", "<u4")])


def vec(*args):
    return tuple(round(float(x), 5) for x in args)


def ring(count, fn):
    return [vec(*fn(i * tau / count, i)) for i in range(count)]


def lathe(points, sides=12):
    return f"revolve({points},segs={sides})"


def fibers(xyz, normals, uv, part):
    x, y, z = xyz.T
    along = (z - z.min()) / np.ptp(z)
    if part == "needles":
        x = x - along * 0.021
        y = y - along * 0.01
    angle = np.arctan2(y, x)
    uv[:, 0] = angle / tau + 0.5
    uv[:, 1] = 1 - z
    if part == "needles":
        width = np.hypot(x, y)
        exposure = np.clip(width / width.max(), 0, 1)
        light = 0.69 + 0.39 * exposure + 0.35 * along ** 2 + 0.09 * np.sin(angle * 11)
        uv[:, 1] = 0.5 - along * 0.5
        return light * np.clip(1.05 + normals[:, 2] * 0.45, 0.37, 1.)
    if part == "bark":
        light = np.interp(z, [0, 0.11, 0.22, 0.33, 1], [0.56, 1, 0.89, 0.57, 0.29])
        return light * (0.9 + 0.12 * np.cos(angle * 9))
    return np.interp(z, [0, 0.06, 0.22, 0.57, 0.85, 1], [0.52, 0.8, 1, 0.96, 0.72, 0.34])


class Prop:
    def __init__(self):
        self.parts = []
        self.paint = []

    def add(self, shape, rgb, surface=PAINT, at=(0, 0, 0), spin=(0, 0, 0), tint=False,
            bone="Root", smooth=45, keep="solid"):
        name = f"paint{len(self.parts)}"
        self.paint.append((rgb, surface, tint, keep))
        color = vec(*(v / 255 for v in rgb))
        self.parts.append(
            f"part{len(self.parts)} = {shape} | rot{vec(*spin)} | move{vec(*at)} | smooth({smooth}) | unwrap()"
            f' | mat("{name}",color={color}) | group("{bone}")'
        )

    def save(self, tool, work, name, target):
        source = sculta(tool, work, "\n".join(self.parts), name, scene=True)
        binding = bind(source)
        binding.save(work / (name + "_bound.glb"))
        glb = binding.model
        vertices = []
        indices = []
        count = 0
        for primitive in glb.meshes[0].primitives:
            material = glb.materials[primitive.material].name
            rgb, surface, tint, keep = self.paint[int(material.removeprefix("paint"))]
            attr = primitive.attributes
            xyz = read(glb, attr.POSITION)[:, [0, 2, 1]] * [1, -1, 1]
            normal = read(glb, attr.NORMAL)[:, [0, 2, 1]] * [1, -1, 1]
            uv = read(glb, attr.TEXCOORD_0)
            faces = read(glb, primitive.indices).reshape(-1, 3).astype(np.int32)
            a, b, c = xyz[faces].transpose(1, 0, 2)
            cross = np.cross(b - a, c - a)
            area = np.linalg.norm(cross, axis=1)
            visible = area > 1e-10
            if keep == "top":
                visible &= cross[:, 2] > area * 0.8
            elif keep == "stalk":
                visible &= abs(cross[:, 2]) < area * 0.5
            elif keep == "dome":
                visible &= xyz[faces, 2].max(axis=1) > xyz[:, 2].min()
            elif keep in ("tube", "bark"):
                visible &= np.ptp(xyz[faces, 2], axis=1) > 1e-6
            elif keep == "needles":
                visible &= xyz[faces, 2].min(axis=1) < xyz[:, 2].max()
            faces = faces[visible]
            invert = np.sum(cross[visible] * normal[faces].mean(axis=1), axis=1) < 0
            faces[invert] = faces[invert, ::-1]
            shade = (0.84 + 0.16 * normal[:, 2]) * (0.81 + 0.19 * np.sqrt(np.clip(xyz[:, 2], 0, 1)))
            data = np.zeros(len(xyz), dtype=VERTEX)
            data["pos"] = xyz
            data["normal"] = normal
            if surface in CAPS:
                xy = xyz[:, :2]
                radius = np.linalg.norm(xy, axis=1)
                angle = np.arctan2(radius, (xyz[:, 2] - 0.172) * 0.66)
                data["uv"] = 0.5 + xy * (np.minimum(angle * 0.279, 0.487) / np.maximum(radius, 1e-6))[:, None]
                shade = 0.94 + np.clip(normal[:, 2], 0, 1) * 0.06
            elif surface == STEM:
                shade = fibers(xyz, normal, data["uv"], keep)
            elif surface == SHINGLES:
                data["uv"][:, 0] = np.arctan2(xyz[:, 1], xyz[:, 0]) / tau + 0.5
                data["uv"][:, 1] = 1 - xyz[:, 2]
                shade = 0.85 + 0.15 * normal[:, 2]
            elif surface == WINDOW:
                shade = np.ones(len(xyz))
            elif surface != PAINT:
                data["uv"] = uv
            data["color"][:, :3] = np.clip(np.round(shade[:, None] * rgb), 0, 255)
            data["color"][:, 3] = 0 if tint else 255
            data["surface"] = surface
            corners = data[faces]
            if surface in (STEM, SHINGLES):
                u = corners["uv"][:, :, 0]
                u[(np.ptp(u, axis=1) > 0.5)[:, None] & (u < 0.5)] += 1
                if keep == "needles":
                    underside = np.ptp(xyz[faces, 2], axis=1) < 1e-6
                    corners["uv"][underside] = 0.5 + xyz[faces[underside], :2] * 0.37
            compact, remap = np.unique(corners.ravel(), return_inverse=True)
            indices.append(count + remap.reshape(-1, 3))
            vertices.append(compact)
            count += len(compact)
        packed = np.concatenate(vertices)
        triangles = np.concatenate(indices).astype("<u4")
        header = struct.pack("<4sII", b"OBMS", len(packed), triangles.size)
        (target / (name + ".obms")).write_bytes(header + packed.tobytes() + triangles.tobytes())


def pine() -> Prop:
    tree = Prop()
    roots = []
    for z, radius, depth in [(0, 0.181, 0.33), (0.078, 0.147, 0.16), (0.224, 0.106, 0.06),
                             (0.389, 0.094, 0.05), (0.577, 0.071, 0.07)]:
        def bark(a, i):
            r = radius * (1 - depth * (i % 2) + 0.09 * cos(4 * a))
            return cos(a + z * 0.42) * r, sin(a + z * 0.42) * r

        roots.append((z, ring(18, bark)))
    tree.add(f"loft({roots},segs=18)", (178, 126, 87), STEM, smooth=47, keep="bark")
    tiers = [
        (0.313, 0.342, 0.615, 20, (59, 152, 72)),
        (0.417, 0.315, 0.714, 18, (75, 171, 75)),
        (0.531, 0.258, 0.824, 16, (85, 182, 87)),
        (0.661, 0.212, 0.896, 14, (96, 202, 71)),
        (0.774, 0.143, 1, 12, (134, 216, 79)),
    ]
    for index, (base, radius, tip, count, green) in enumerate(tiers):
        sections = []
        for f, r, pinch in [(0, 1, 0.54), (0.127, 0.927, 0.45), (0.45, 0.594, 0.15), (1, 0.02, 0)]:
            def needle(a, i):
                angle = a + index * 0.946 + f * 0.29
                width = radius * r * (1 - pinch * (i % 2) + 0.14 * cos(3 * a + index))
                return cos(angle) * width + f * 0.021, sin(angle) * width + 0.01 * f

            sections.append((round(base + (tip - base) * f, 5), ring(count, needle)))
        tree.add(f"loft({sections},segs={count})", green, STEM, bone=f"Root/Crown{index}",
                 smooth=58, keep="needles", tint=True)
    return tree


def berries() -> Prop:
    bush = Prop()
    layers = []
    for z, radius in [(0, 0.286), (0.117, 0.477), (0.262, 0.388), (0.39, 0.186)]:
        def branch(a, i):
            r = radius * (1 + 0.14 * sin(7 * a + z * 2.2) - 0.14 * (i % 2))
            return r * cos(a + z), r * sin(a + z)

        layers.append((z, ring(16, branch)))
    bush.add(f"loft({layers},segs=16)", (28, 102, 27), smooth=48)
    greens = ((59, 164, 40), (103, 189, 43), (46, 151, 59), (141, 181, 53), (41, 126, 28))
    for i in range(46):
        a = i * 2.4
        z = 0.088 + 0.348 * i / 46
        r = 0.39 * max(0, 1 - (z / 0.46) ** 2) ** 0.5
        leaf = [(-0.109, 0), (0.031, -0.084), (0.195, 0.013), (0.053, 0.082)]
        bush.add(f"extrude2d({leaf},0,0.008)", greens[i % len(greens)],
                 at=(r * cos(a), r * sin(a), z), spin=(16 * sin(a), -15 + 14 * cos(a), 137.5 * i + 34),
                 bone="Root/Sprays", keep="top")
    for i in range(7):
        a = i * tau / 7
        r = 0.272 + 0.138 * cos(4 * a)
        z = 0.435 - 1.05 * r * r
        bush.add("sphere(0.052,segs=6,rings=3)", WHITE, tint=True, smooth=80,
                 at=(r * cos(a), r * sin(a), z), bone="Root/Berries")
    return bush


def mushroom(skin=SCARLET) -> Prop:
    fungus = Prop()
    segments = 24
    phase = (skin - SCARLET) * tau / 3
    shoulder = {SCARLET: 0.491, CRIMSON: 0.439, VERMILION: 0.458}[skin]
    profile = [(0.01, 0.324), (0.052, 0.406), (0.122, 0.477), (0.204, 0.511), (0.301, 0.518),
               (0.494, shoulder), (0.655, shoulder - 0.054), (0.793, shoulder - 0.133),
               (0.893, 0.252), (0.964, 0.151), (0.993, 0.071), (1, 0.023)]
    sections = []
    for z, radius in profile:
        def silhouette(a, _):
            width = radius * (1 + 0.036 * cos(3 * a + phase) + 0.015 * sin(5 * a + 3 * z))
            return width * cos(a) + 0.045 * sin(phase) * z, width * sin(a) + 0.048 * cos(phase) * z

        sections.append((z, ring(segments, silhouette)))
    fungus.add(lathe([(0.101, 0), (0.183, 0.018), (0.342, 0.013), (0.442, 0.094)], segments),
               (251, 222, 169), smooth=65)
    fungus.add(f"loft({sections},segs={segments})", WHITE, skin, bone="Root/Cap", smooth=79, keep="dome")
    return fungus


def mushroom_stem() -> Prop:
    stem = Prop()
    stem.add(lathe([(0.513, 0), (0.49, 0.048), (0.485, 0.113), (0.508, 0.17), (0.518, 0.236),
                    (0.489, 0.335), (0.387, 0.523), (0.362, 0.672), (0.386, 0.792),
                    (0.444, 0.866), (0.465, 0.966), (0.394, 1)], 20),
             WHITE, STEM, smooth=78, keep="tube")
    collar = ring(32, lambda a, i: ((0.555 - i % 2 * 0.071) * cos(a), (0.555 - i % 2 * 0.071) * sin(a)))
    folds = ring(32, lambda a, i: ((0.513 - i % 2 * 0.058) * cos(a), (0.513 - i % 2 * 0.058) * sin(a)))
    neck = ring(32, lambda a, _: (0.312 * cos(a), 0.312 * sin(a)))
    stem.add(f"loft({[(0.617, collar), (0.685, folds), (0.757, neck)]},segs=32)",
             (255, 242, 207), STEM, smooth=38, keep="tube")
    leaves = ((72, 174, 36), (118, 212, 47), (36, 159, 49), (167, 193, 26))
    for i in range(31):
        a = i * 2.4
        length = 0.326 + 0.128 * sin(5 * a)
        leaf = [(-0.15, 0), (0.047, -0.108), (round(length, 4), 0.043), (0.083, 0.096)]
        stem.add(f"extrude2d({leaf},0,0.008)", leaves[i % len(leaves)],
                 at=(0.51 * cos(a), 0.51 * sin(a), 0.053 + 0.023 * cos(4 * a)),
                 spin=(13 * cos(a), -19 + 10 * sin(2 * a), 137.5 * i + 21),
                 bone="Root/Leaves", keep="top")
    return stem


def pillow() -> Prop:
    prop = Prop()
    def outline(radius):
        def seam(a, _):
            x, y = cos(a), sin(a)
            corner = (2 * x * y) ** 8
            radius_at = radius * (1 + 0.202 * radius ** 6 * corner) / (x ** 4 + y ** 4) ** 0.25
            return 0.64 * radius_at * x, 0.49 * radius_at * y
        return ring(24, seam)

    for name, sections in [
        ("Seat", [(0, 0.24), (0.051, 0.49), (0.226, 0.791), (0.375, 0.856), (0.472, 0.881), (0.49, 0.973)]),
        ("Top", [(0.51, 0.976), (0.539, 0.875), (0.706, 0.811), (0.872, 0.58),
                 (0.948, 0.301), (0.965, 0.122)])
    ]:
        layers = [(z, outline(radius)) for z, radius in sections]
        prop.add(f"loft({layers},segs=24)", WHITE, CANVAS, tint=True, smooth=76, bone=f"Root/{name}")
    welt = [(z, outline(r)) for z, r in [(0.48, 0.913), (0.49, 1), (0.512, 1), (0.521, 0.914)]]
    prop.add(f"loft({welt},segs=24)", CREAM, smooth=47)
    prop.add(lathe([(0.068, 0.944), (0.105, 0.968), (0.105, 0.98), (0.076, 1)], 10), GOLD)
    for x in (-0.034, 0.034):
        prop.add("cyl(0.015,0.008,segs=6)", BLACK, at=(x, 0, 0.996))
    return prop


def spool() -> Prop:
    prop = Prop()
    for height in (0, 0.877):
        prop.add(lathe([(0.401, 0), (0.427, 0.024), (0.427, 0.097), (0.398, 0.122)]),
                 OAK, TIMBER, at=(0, 0, height))
    wind = [(0.33 + 0.019 * (i % 2), round(0.119 + i * 0.0635, 5)) for i in range(13)]
    prop.add(lathe(wind, 12), WHITE, tint=True, bone="Root/Winding", smooth=23)
    prop.add("cyl(0.209,0.004,segs=12)", CREAM, at=(0, 0, 0.9975))
    prop.add("cyl(0.074,0.004,segs=10)", BLACK, at=(0, 0, 0.998))
    return prop


def banner() -> Prop:
    sign = Prop()
    sign.add(lathe([(0.032, 0), (0.024, 0.88), (0.022, 0.955)], 7), OAK, TIMBER)
    sign.add(lathe([(0.045, 0.9), (0.033, 0.935), (0.052, 0.953), (0.04, 0.986), (0.014, 1)], 8), GOLD)
    for z in (0.458, 0.91):
        sign.add("cyl(0.036,0.035,segs=8)", COPPER, at=(0, 0, z))
    for start, end, dye in [(0, 0.046, False), (0.042, 0.957, True), (0.954, 1, False)]:
        def curve(u, t):
            h = 0.028 * sin(7 * u) + 0.107 * (u ** 2)
            return vec(0.019 + u * (0.485 - 0.092 * sin(t * tau * 0.5)), 0.029 * sin(7 * u), 0.909 - h - t * 0.44)
        strip = [[curve(i / 10, t) for i in range(11)] for t in (start, (start + end) / 2, end)]
        sign.add(f"sheet({strip},t=0.01)", WHITE if dye else GOLD, tint=dye, bone="Root/Fabric", smooth=70)
    for polygon, x, y, z in [(crescent(0.115), 0.175, 0.002, 0.648), (star(0.038), 0.246, -0.013, 0.658)]:
        sign.add(f"extrude2d({polygon},-0.047,0.029)", GOLD, at=(x, y, z),
                 spin=(90, 0, -9), bone="Root/Fabric")
    return sign


def crate() -> Prop:
    box = Prop()
    box.add("box(0.907,0.907,0.939)", WALNUT, TIMBER, at=(0, 0, 0.493))
    for z in (0.055, 0.925):
        box.add("box(1,1,0.11) | bevel(all,0.012,segs=1)", OAK, TIMBER, at=(0, 0, z))
    for x, y in ((-1, 1), (1, 1), (1, -1), (-1, -1)):
        box.add("box(0.117,0.117,0.78)", OAK, TIMBER, at=(x * 0.439, y * 0.439, 0.49))
        for z in (0.175, 0.821):
            box.add("box(0.132,0.132,0.066)", (79, 84, 99), at=(x * 0.434, y * 0.434, z))
    for i in range(4):
        a = i * tau / 4
        box.add("box(1.04,0.04,0.13)", OAK, TIMBER, at=(-0.47 * sin(a), 0.47 * cos(a), 0.5),
                spin=(0, 45, 90 * i))
        for z in (0.175, 0.825):
            side = 0.325 if z < 0.5 else -0.325
            box.add("cyl(0.027,0.014,segs=7,axis=y)", GOLD,
                    at=(side * cos(a) - 0.49 * sin(a), 0.49 * cos(a) + side * sin(a), z),
                    spin=(0, 0, 90 * i))
    for x in (-0.342, 0.342):
        box.add("box(0.081,0.987,0.018)", (54, 51, 57), at=(x, 0, 0.982))
        for y in (-0.384, 0.384):
            box.add("cyl(0.029,0.012,segs=8)", GOLD, at=(x, y, 0.994))
    return box


def mill() -> Prop:
    wheel = Prop()
    wheel.add("cyl(0.142,0.131,axis=y,segs=12)", (54, 41, 47), at=(0, 0.061, 0.5))
    teeth = []
    for slot in range(16):
        for edge, radius in [(0, 0.432), (0.125, 0.49), (0.435, 0.49), (0.564, 0.432)]:
            a = (slot + edge) * tau / 16
            teeth.append(vec(cos(a) * radius, sin(a) * radius))
    bore = ring(24, lambda a, _: (cos(a) * 0.335, sin(a) * 0.335))
    wheel.add(f"extrude2d({teeth},0,0.071,holes={[bore]})", COPPER, at=(0, 0.028, 0.5),
              spin=(-90, 0, 0), bone="Root/Wheel")
    for i in range(4):
        wheel.add("box(0.746,0.059,0.061)", (243, 145, 57), at=(0, 0.065, 0.5),
                  spin=(0, 45 * i, 0), bone="Root/Wheel")
    for radius, y in ((0.352, 0.106), (0.421, 0.103)):
        wheel.add(f"pipe({radius},{radius - 0.022},0.021,segs=24,axis=y)", GOLD,
                  at=(0, y, 0.5), bone="Root/Wheel")
    for x, z in ring(8, lambda a, _: (0.382 * cos(a), 0.382 * sin(a))):
        wheel.add("cyl(0.016,0.033,segs=6,axis=y)", BLACK, at=(x, 0.098, 0.5 + z), bone="Root/Wheel")
    wheel.add("cyl(0.114,0.057,segs=16,axis=y)", GOLD, at=(0, 0.117, 0.5))
    wheel.add("cyl(0.066,0.039,segs=6,axis=y)", (122, 122, 124), at=(0, 0.144, 0.5))
    return wheel


def stall(linen=True) -> Prop:
    shop = Prop()
    shop.add("box(0.81,0.168,0.052)", OAK, TIMBER, at=(0, 0.079, 0.431))
    shop.add("box(0.82,0.031,0.041)", GOLD, at=(0, 0.149, 0.444))
    for side in (-1, 1):
        x = 0.33 * side
        shop.add("box(0.026,0.158,0.031)", WALNUT, TIMBER, at=(x, 0.064, 0.354), spin=(45, 0, 0))
        x = 0.324 * side
        shop.add("box(0.023,0.544,0.046)", OAK, TIMBER, at=(x, 0.248, 0.97))
        for z in (0.072, 0.844):
            shop.add("box(0.038,0.081,0.079)", GOLD, at=(x, 0.463, z))
        post = lathe([(0.027, 0), (0.027, 0.119), (0.02, 0.182), (0.022, 0.807),
                      (0.03, 0.871), (0.04, 0.931), (0.04, 0.986)], 8)
        shop.add(post, OAK, TIMBER, at=(x, 0.462, 0))
        if not linen:
            continue
        for i in range(3):
            center = side * (0.177 + i * 0.063)
            cloth = [WHITE, CREAM, (242, 120, 71)][i]
            shop.add("cyl(0.028,0.281,segs=9)", cloth, CANVAS, at=(center, 0.071, 0.596), tint=i == 0)
            shop.add("cyl(0.03,0.041,segs=9)", GOLD, at=(center, 0.071, 0.599))
        for i in range(3):
            shop.add("box(0.143,0.156,0.075) | bevel(all,0.016,segs=1)",
                     WHITE if i != 1 else CREAM, CANVAS, at=(side * 0.073, 0.071, 0.49 + 0.074 * i), tint=i != 1)
    if not linen:
        shop.add("box(0.422,0.154,0.071) | bevel(all,0.02,segs=1)", WALNUT, TIMBER, at=(0, -0.293, 1.216))
        shop.add("box(0.438,0.163,0.018)", GOLD, at=(0, -0.293, 1.244))
        return shop
    panel = [(-0.198, 0), (-0.162, 0.16), (-0.063, 0.21), (0, 0.27),
             (0.063, 0.21), (0.162, 0.16), (0.198, 0)]
    shop.add(f"extrude2d({panel},0,0.049)", WALNUT, TIMBER, at=(0, -0.39, 1.164), spin=(90, 0, 0))
    shop.add("box(0.438,0.086,0.032)", GOLD, at=(0, -0.41, 1.241))
    shop.add("cyl(0.122,0.05,axis=y,segs=20) | scale(0.52,1,1)", WHITE, tint=True, at=(0, -0.364, 1.344))
    shop.add(f"extrude2d({crescent(0.086)},0,0.018) | scale(0.51,1,1)", GOLD,
             at=(0, -0.324, 1.338), spin=(90, 0, 0))
    return shop


def flowers() -> Prop:
    bunch = Prop()
    leaf = [(0, 0), (0.157, -0.077), (0.391, 0.033), (0.134, 0.073)]
    seeds = ring(5, lambda a, _: (cos(a) * 0.052, sin(a) * 0.052))
    bloom = ring(10, lambda a, i: ((0.15 if i % 2 else 0.233) * cos(a), (0.15 if i % 2 else 0.233) * sin(a)))
    for i, (x, y, h, petals) in enumerate((
        (-0.309, -0.102, 0.592, WHITE),
        (0.127, -0.265, 0.899, (255, 66, 27)),
        (0.314, 0.137, 0.482, GOLD),
        (-0.074, 0.276, 0.668, (255, 118, 45)),
    )):
        tilt = (9, -9, i * 75)
        bone = "Root" if not i else f"Root/Stem{i}"
        bunch.add(f"cyl(0.023,{h},segs=3)", (81, 146, 45), at=(x, y, h / 2), bone=bone, keep="stalk")
        bunch.add(f"extrude2d({leaf},0,0.008)", (124, 191, 55), at=(x, y, h * 0.32),
                  spin=(7, -28, 180 + i * 90), bone=bone, keep="top")
        bunch.add(f"extrude2d({bloom},-0.007,0.005)", petals, at=(x, y, h),
                  spin=tilt, bone=bone, keep="top")
        bunch.add(f"extrude2d({seeds},0.008,0.019)", (255, 231, 74) if i != 2 else BLACK,
                  at=(x, y, h), spin=tilt, bone=bone, keep="top")
    return bunch


def band(profile):
    outline = [(-r, z) for r, z in profile] + [(r, z) for r, z in reversed(profile)]
    return f"extrude2d({outline},-0.498,0.498) | rot(90,0,90)"


def stone() -> Prop:
    trim = Prop()
    trim.add(band([(0.594, 0), (0.594, 0.078), (0.522, 0.132), (0.522, 0.159)]),
             (213, 208, 192), STONE)
    trim.add(band([(0.511, 0.848), (0.547, 0.893), (0.586, 0.899), (0.586, 0.967),
                   (0.537, 1.014)]), WHITE, STONE)
    trim.add("box(0.995,1.121,0.026)", (105, 88, 83), at=(0, 0, 0.882))
    for x in (-0.410, 0.410):
        trim.add("box(0.097,1.084,0.749)", CREAM, STONE, at=(x, 0, 0.498))
        trim.add("box(0.153,1.156,0.061)", WHITE, STONE, at=(x, 0, 0.834))
    return trim


def brick() -> Prop:
    trim = Prop()
    trim.add(band([(0.558, 0), (0.558, 0.07), (0.509, 0.105)]), (208, 189, 169), STONE)
    trim.add("box(0.999,1.062,0.137)", (102, 54, 41), at=(0, 0, 0.904))
    for i in range(5):
        trim.add("box(0.189,1.103,0.082)", (199 - (i * 17) % 38, 84, 55), at=(0.2 * (i - 2), 0, 0.887))
    trim.add(band([(0.613, 0.931), (0.613, 0.985), (0.545, 1.014)]), (228, 223, 212), STONE)
    return trim


def timber() -> Prop:
    trim = Prop()
    trim.add("box(0.997,1.103,0.104)", OAK, TIMBER, at=(0, 0, 0.053))
    trim.add(band([(0.563, 0.91), (0.563, 1.014)]), OAK, TIMBER)
    for x in (-0.426, 0.426):
        trim.add("box(0.113,1.098,0.813)", OAK, TIMBER, at=(x, 0, 0.505))
        for z in (0.14, 0.875):
            trim.add("box(0.132,1.139,0.063)", (72, 63, 54), at=(x, 0, z))
    for x in (-1, 1):
        trim.add(f"box(0.779,{1.049 + 0.006 * x},0.072)", OAK, TIMBER, at=(x * 0.182, 0, 0.51),
                 spin=(0, 62 * x, 0))
    trim.add("box(0.12,1.114,0.08)", (87, 67, 55), at=(0, 0, 0.841))
    return trim


def mushroom_bell() -> Prop:
    return mushroom(CRIMSON)


def mushroom_button() -> Prop:
    return mushroom(VERMILION)


def catalog():
    scripts = sorted(Path(__file__).with_name("sculpts").glob("*.py"))
    modules = [sys.modules[__name__]]
    modules.extend(import_module(f"sculpts.{script.stem}") for script in scripts if not script.name.startswith("_"))
    recipes = {}
    for module in modules:
        for name, create in getmembers(module, isfunction):
            if create.__module__ != module.__name__ or create.__annotations__.get("return") is not Prop:
                continue
            if name in recipes:
                raise ValueError(f"duplicate scenery recipe {name}")
            recipes[name] = create
    return recipes


def compile_props(tool, destination, work):
    destination.mkdir(exist_ok=True, parents=True)
    work.mkdir(parents=True, exist_ok=True)
    for name, sculpt in catalog().items():
        sculpt().save(tool, work, name, destination)
