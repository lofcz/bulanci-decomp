from math import cos, sin, tau

from scenery import BLACK, CREAM, STEEL, WHITE, WINDOW, Prop, lathe, vec


IRON = (65, 69, 76)
PEWTER = (127, 141, 155)


def firefly() -> Prop:
    bug = Prop()
    bug.add("sphere(0.223,segs=12,rings=6) | scale(0.82,1.19,1)", WHITE, WINDOW)
    bug.add("sphere(0.17,segs=10,rings=6)", BLACK, at=(0, 0.238, 0.014))
    bug.add("sphere(0.107,segs=10,rings=5)", (83, 48, 23), at=(0, 0.401, 0.039))
    for side in (-1, 1):
        wing = [vec(side * x, y) for x, y in ((0.082, 0.18), (0.25, -0.07), (0.47, 0.032),
                                                (0.44, 0.19), (0.37, 0.26), (0.18, 0.25))]
        bug.add(f"extrude2d({wing},0,0.023)", (248, 255, 188), tint=True, at=(0, 0, 0.132),
                spin=(0, -side * 23, 0), bone=f"Root/Wing{side+1}")
        bug.add("sphere(0.039,segs=8,rings=4)", CREAM, at=(0.077 * side, 0.461, 0.085))
    return bug


def blossom() -> Prop:
    flower = Prop()
    petal = [(0.081, -0.07), (0.353, -0.145), (0.495, -0.026), (0.491, 0.091), (0.32, 0.16)]
    for k in range(7):
        flower.add(f"extrude2d({petal},0,0.041)", CREAM if k % 2 else WHITE,
                   at=(0, 0, -0.163), spin=(0, -11, 360 * k / 7), tint=True)
    flower.add("sphere(0.221,segs=12,rings=6)", WHITE, WINDOW)
    flower.add("cyl(0.199,0.086,segs=7)", (91, 126, 48), at=(0, 0, -0.196))
    return flower


def signal() -> Prop:
    light = Prop()
    light.add("box(0.82,0.82,0.185) | bevel(all,0.047,segs=1)", IRON, at=(0, 0, -0.433))
    light.add("cyl(0.376,0.101,segs=12)", (248, 152, 15), at=(0, 0, -0.314))
    dome = [(0.311, -0.269), (0.307, 0.148), (0.258, 0.275), (0.127, 0.337)]
    light.add(lathe(dome), WHITE, WINDOW)
    for k in range(6):
        angle = k * tau / 6
        light.add("cyl(0.032,0.598,segs=6)", IRON,
                  at=(cos(angle) * 0.344, sin(angle) * 0.344, 0.015))
    light.add("pipe(0.38,0.282,0.076,segs=12)", PEWTER, at=(0, 0, 0.282))
    return light


def footlight() -> Prop:
    lamp = Prop()
    lamp.add("sphere(0.281,segs=12,rings=6)", WHITE, WINDOW)
    lamp.add("pipe(0.39,0.294,0.108,segs=12)", PEWTER, at=(0, 0, 0.091))
    lamp.add("cyl(0.352,0.367,segs=12)", IRON, at=(0, 0, -0.135))
    lamp.add("cyl(0.149,0.19,segs=8)", BLACK, at=(0, 0, -0.395))
    for k in range(4):
        angle = k * 90
        barn = [(-0.253, 0.078), (0.253, 0.078), (0.231, 0.36), (-0.231, 0.36)]
        lamp.add(f"extrude2d({barn},0.314,0.345) | rot(107,0,0)", PEWTER,
                 at=(0, 0, -0.107), spin=(0, 0, angle), bone=f"Root/Shutter{k}")
    return lamp


def mirror_ball() -> Prop:
    ball = Prop()
    ball.add("sphere(0.444,segs=12,rings=6)", IRON, smooth=4)
    for row in range(-2, 3):
        latitude = row * tau / 14
        sides = round(15 * cos(latitude))
        for column in range(sides):
            angle = tau * (column + row * 0.25) / sides
            position = vec(-0.43 * sin(angle) * cos(latitude), 0.43 * cos(angle) * cos(latitude),
                           0.43 * sin(latitude))
            bright = (column * 5 + row * 3) % 4 == 0
            ball.add("box(0.165,0.033,0.177)", WHITE if bright else (168, 201, 255),
                     WINDOW if bright else STEEL, at=position, spin=(row * 360 / 14, 0, angle * 360 / tau))
    return ball


def wisp() -> Prop:
    ghost = Prop()
    shape = [(0.136, -0.248), (0.214, -0.178), (0.277, -0.065),
             (0.271, 0.051), (0.149, 0.163), (0.075, 0.308), (0.014, 0.537)]
    sections = []
    for radius, z in shape:
        offset = 0.161 * sin(z * 11) * max(0, z) * 2
        ring = [vec(offset + cos(i * tau / 12) * radius, sin(i * tau / 12) * radius) for i in range(12)]
        sections.append((z, ring))
    ghost.add(f"loft({sections},segs=12)", WHITE, WINDOW, smooth=71)
    for x, y, z, radius in [(0.194, 0.061, 0.368, 0.067), (-0.252, -0.026, 0.222, 0.044),
                            (0.293, -0.095, 0.151, 0.035)]:
        ghost.add(f"sphere({radius},segs=6,rings=4)", WHITE, WINDOW, at=(x, y, z))
    return ghost


def neon_cube() -> Prop:
    marker = Prop()
    for x in (-0.311, 0.311):
        for y in (-0.311, 0.311):
            marker.add("box(0.055,0.055,0.679)", WHITE, WINDOW, at=(x, y, 0))
            marker.add("box(0.055,0.59,0.055)", WHITE, WINDOW, at=(x, 0, y))
            marker.add("box(0.59,0.055,0.055)", WHITE, WINDOW, at=(0, x, y))
    marker.add("box(0.25,0.25,0.25)", WHITE, WINDOW, spin=(35, 38, 0))
    return marker


def tripod() -> Prop:
    mount = Prop()
    mount.add("cyl(0.091,1,segs=8)", IRON, at=(0, 0, 0.5))
    for k in range(3):
        mount.add("box(0.436,0.133,0.103) | move(0.202,0,0.056)", IRON, spin=(0, 0, k * 120))
    for z in (0.117, 0.744, 0.947):
        mount.add("cyl(0.137,0.061,segs=8)", PEWTER, at=(0, 0, z))
    return mount


def stalk() -> Prop:
    stem = Prop()
    green = (106, 170, 52)
    stem.add(lathe([(0.116, 0), (0.056, 0.21), (0.045, 0.75), (0.058, 1.)], 7), green)
    blade = [(0, 0), (0.127, 0.11), (0.455, 0.056), (0.442, -0.082), (0.302, -0.133)]
    for i, angle in enumerate((0, 122, 240)):
        stem.add(f"extrude2d({blade},0,0.038)", (141, 196, 61), at=(0, 0, 0.153 * i + 0.025),
                 spin=(13, -32, angle))
    return stem
