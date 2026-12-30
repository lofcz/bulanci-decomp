from math import cos, sin, tau

from objectives import crescent, star
from scenery import CANVAS, PAINT, GOLD, SHINGLES, TIMBER, WHITE, WINDOW, Prop, lathe, ring, vec


TWILIGHT = (53, 47, 88)
AMBER = (255, 181, 79)
BRASS = (226, 151, 59)
VANILLA = (255, 219, 140)


def crest():
    award = Prop()
    post = lathe([(0.143, 0), (0.157, 0.051), (0.092, 0.091), (0.047, 0.171), (0.047, 0.577)], 12)
    award.add(post, BRASS)
    for k, depth, dye in [(1, 0.063, False), (0.898, 0.077, True)]:
        corners = [(0, -0.423), (0.26, -0.258), (0.355, -0.098), (0.41, 0.21), (0.305, 0.246),
                   (0, 0.207), (-0.305, 0.246), (-0.41, 0.21), (-0.355, -0.098), (-0.26, -0.258)]
        outline = [vec(x * k, y * k) for x, y in corners]
        award.add(f"extrude2d({outline},{-depth},{depth})", WHITE if dye else GOLD,
                  at=(0, 0, 0.477), spin=(90, 0, 0), tint=dye, bone="Root/Shield")
    for outline, x, z in [(crescent(0.191), -0.021, 0.433), (star(0.084), 0.081, 0.441)]:
        award.add(f"extrude2d({outline},-0.093,0.093)", VANILLA, WINDOW, at=(x, 0, z),
                  spin=(90, 0, 0), bone="Root/Shield")
    crown = [(-0.233, 0), (0.233, 0), (0.312, 0.226), (0.125, 0.113),
             (0, 0.279), (-0.125, 0.113), (-0.312, 0.226)]
    award.add(f"extrude2d({crown},-0.079,0.079)", GOLD, at=(0, 0, 0.69),
              spin=(90, 0, 0), bone="Root/Coronet")
    for x, z in [(-0.306, 0.916), (0, 0.969), (0.306, 0.916)]:
        award.add("sphere(0.031,segs=8,rings=4)", VANILLA, at=(x, 0, z), bone="Root/Coronet")
    award.add("box(0.514,0.192,0.047) | bevel(all,0.009,segs=1)", BRASS, at=(0, 0, 0.716))
    award.add("cyl(0.054,0.206,axis=y,segs=6)", (87, 231, 234), at=(0, 0, 0.748))
    return award


def lancet(width, height):
    arc = [(cos(i * tau / 16) * width, height - width + sin(i * tau / 16) * width) for i in range(9)]
    return [(-width, 0), (width, 0), *(vec(x, z) for x, z in arc)]


def tower():
    fort = Prop()
    fort.add(lathe([(0.362, 0), (0.394, 0.043), (0.384, 0.071), (0.313, 0.098),
                    (0.304, 0.388), (0.392, 0.418), (0.392, 0.473)], 20), (237, 211, 192), CANVAS)
    for z, radius, color in [(0.077, 0.375, BRASS), (0.133, 0.328, TWILIGHT),
                             (0.401, 0.383, TWILIGHT), (0.444, 0.406, GOLD)]:
        fort.add(f"cyl({radius},0.031,segs=20)", color, at=(0, 0, z))
    for j in range(8):
        a = j * tau / 8
        angle = j * 45
        for width, h, z, depth, color, surface in [(0.083, 0.231, 0.141, 0.32, TWILIGHT, PAINT),
                                                  (0.061, 0.185, 0.163, 0.329, AMBER, WINDOW)]:
            p = (sin(a) * depth, -cos(a) * depth, z)
            fort.add(f"extrude2d({lancet(width, h)},-0.011,0.012)", color, surface, at=p, spin=(90, 0, angle))
        fort.add("box(0.013,0.014,0.184)", TWILIGHT, at=(sin(a) * 0.344, -cos(a) * 0.344, 0.251),
                 spin=(0, 0, angle))
    cap = lathe([(0.352, 0.444), (0.445, 0.462), (0.465, 0.491), (0.374, 0.562), (0.282, 0.671),
                 (0.199, 0.763), (0.092, 0.883), (0.039, 0.968)], 24)
    fort.add(cap, WHITE, SHINGLES, smooth=54, bone="Root/Spire", tint=True)
    for radius, z, height in [(0.465, 0.476, 0.031), (0.303, 0.652, 0.017), (0.144, 0.833, 0.022)]:
        fort.add(f"cyl({radius},{height},segs=24)", GOLD, at=(0, 0, z), bone="Root/Spire")
    fort.add("sphere(0.053,segs=10,rings=6)", VANILLA, at=(0, 0, 0.947), bone="Root/Spire")
    return fort


def gate():
    arch = Prop()
    span = 15
    for i in range(span):
        middle = i == span // 2
        x0 = (i + 0.008) / span - 0.5
        x1 = (i + 0.992) / span - 0.5

        def vault(x, cap):
            curve = (1 - 4 * x * x) ** 0.72
            z = 0.625 * curve + (0.328 if cap else 0)
            return vec(x, z)

        block = [vault(x0, False), vault(x1, False), vault(x1, True), vault(x0, True)]
        depth = 0.567 if middle else 0.531
        rock = [(203, 202, 220), (172, 171, 201), (213, 203, 206)][i % 3]
        arch.add(f"extrude2d({block},{-depth},{depth})", BRASS if middle else rock, spin=(90, 0, 0))
    arch.add("cyl(0.083,1.151,axis=y,segs=8) | scale(0.276,1,1)", VANILLA, at=(0, 0, 0.779))
    return arch


def window():
    niche = Prop()
    layers = [(0.335, 1, 0.078, PAINT, (218, 198, 185)),
              (0.269, 0.928, 0.091, PAINT, TWILIGHT),
              (0.199, 0.862, 0.108, WINDOW, VANILLA)]
    for width, h, depth, finish, color in layers:
        niche.add(f"extrude2d({lancet(width, h)},{-depth},0.01)", color, finish, spin=(90, 0, 0))
    niche.add("box(0.799,0.294,0.082)", (183, 162, 162), at=(0, 0.039, 0.043))
    niche.add("box(0.047,0.11,0.783)", TWILIGHT, at=(0, 0.089, 0.466))
    niche.add("box(0.435,0.091,0.053)", TWILIGHT, at=(0, 0.103, 0.493))
    return niche


def parapet():
    wall = Prop()
    wall.add("box(1,1.087,0.325)", (117, 111, 149), at=(0, 0, 0.1625))
    wall.add("box(1,1.128,0.165)", (222, 209, 195), at=(0, 0, 0.201))
    wall.add("box(0.518,0.899,0.584)", (192, 183, 192), at=(0, 0, 0.617))
    wall.add("box(0.536,0.92,0.08)", (107, 108, 146), at=(0, 0, 0.799))
    wall.add("box(0.576,1.023,0.16) | bevel(all,0.041,segs=1)", (234, 213, 202), at=(0, 0, 0.92))
    return wall


def mattress():
    bed = Prop()

    def frame(radius):
        def corner(a, _):
            x, y = cos(a), sin(a)
            stretch = radius / (x ** 8 + y ** 8) ** 0.125
            return x * stretch, y * stretch
        return ring(24, corner)

    def seam(z, color):
        sides = [(z + h, frame(r)) for h, r in [(-0.032, 0.473), (-0.016, 0.5), (0.016, 0.5), (0.032, 0.473)]]
        bed.add(f"loft({sides},segs=24)", color, smooth=65, keep="tube")

    profile = [(0, 0.392), (0.04, 0.441), (0.109, 0.481), (0.231, 0.485), (0.47, 0.497),
               (0.768, 0.485), (0.888, 0.478), (0.979, 0.451), (1, 0.401)]
    shell = [(z, frame(r)) for z, r in profile]
    bed.add(f"loft({shell},segs=24)", WHITE, CANVAS, smooth=75, tint=True)
    seam(0.165, (178, 146, 162))
    seam(0.804, (250, 208, 151))
    for x in (-0.221, 0, 0.221):
        bed.add("cyl(0.035,0.986,axis=y,segs=8) | scale(0.513,1,1.22)", BRASS, at=(x, 0, 0.476))
    return bed


def pennant():
    drape = Prop()
    drape.add("cyl(0.027,0.82,axis=x,segs=10)", BRASS, at=(0, 0.083, 0.929))
    for x in (-0.42, 0.42):
        drape.add("sphere(0.044,segs=8,rings=4)", VANILLA, at=(x, 0.083, 0.929))
    for x in (-0.246, 0, 0.246):
        drape.add("cyl(0.043,0.125,axis=x,segs=8)", GOLD, at=(x, 0.083, 0.929))
        drape.add("box(0.118,0.038,0.106)", BRASS, at=(x, 0.076, 0.873))
    for width, h, depth, textile, tone, tint in [
        (0.353, 0, 0.079, PAINT, GOLD, False), (0.326, 0.054, 0.096, CANVAS, WHITE, True)
    ]:
        corners = [(0, h), (width, h + 0.246), (width, 0.86), (-width, 0.86), (-width, h + 0.246)]
        drape.add(f"extrude2d({corners},{-depth},0.009)", tone, textile, spin=(90, 0, 0),
                  bone="Root/Swag", tint=tint)
    drape.add("box(0.725,0.053,0.035)", BRASS, at=(0, 0.092, 0.848), bone="Root/Swag")
    drape.add("box(0.668,0.041,0.017)", VANILLA, at=(0, 0.091, 0.788), bone="Root/Swag")
    for shape, x, z in [(crescent(0.205), -0.035, 0.482), (star(0.102), 0.077, 0.488)]:
        drape.add(f"extrude2d({shape},-0.127,-0.096)", VANILLA, at=(x, 0, z),
                  spin=(90, 0, 0), bone="Root/Swag")
    return drape


def dais():
    seat = Prop()
    wine = (178, 39, 88)
    seat.add("box(0.913,0.858,0.803) | bevel(all,0.03,segs=1)", (185, 143, 125), TIMBER, at=(0, 0, 0.464))
    for z, tone, h in [(0.063, TWILIGHT, 0.126), (0.144, GOLD, 0.036), (0.736, BRASS, 0.045)]:
        seat.add(f"box(0.978,0.981,{h}) | bevel(all,0.014,segs=1)", tone, at=(0, 0, z))
    seat.add("box(0.96,1,0.261) | bevel(all,0.088,segs=3)", wine, CANVAS, at=(0, 0, 0.8695))
    seat.add("box(0.971,1,0.039) | bevel(all,0.016,segs=1)", GOLD, at=(0, 0, 0.817))
    for x in (-0.445, 0.445):
        post = lathe([(0.053, 0.118), (0.055, 0.194), (0.034, 0.249), (0.035, 0.591),
                      (0.055, 0.639), (0.049, 0.762)], 10)
        for y in (-0.423, 0.423):
            seat.add(post, BRASS, at=(x, y, 0))
    for width, h, depth, tone in [(0.262, 0.126, 0.449, GOLD), (0.242, 0.178, 0.462, wine)]:
        corners = [(0, h), (width, h + 0.164), (width, 0.818), (-width, 0.818), (-width, h + 0.164)]
        seat.add(f"extrude2d({corners},{-depth},{depth})", tone, spin=(90, 0, 0), bone="Root/Velvet")
    for x in (-0.132, 0.132):
        seat.add(f"extrude2d({star(0.086)},-0.474,0.474) | scale(0.465,1,1)", VANILLA,
                 at=(x, 0, 0.565), spin=(90, 0, 0), bone="Root/Velvet")
    seat.add(f"extrude2d({crescent(0.213)},-0.474,0.474) | scale(0.455,1,1)", GOLD,
             at=(0, 0, 0.492), spin=(90, 0, 0), bone="Root/Velvet")
    return seat


FORT = {"tower": tower, "crown": crest, "portal": gate, "window": window, "parapet": parapet,
        "mattress": mattress, "dais": dais, "pennant": pennant}
