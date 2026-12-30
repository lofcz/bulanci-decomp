from math import cos, sin, tau

from scenery import BLACK, CANVAS, COPPER, CREAM, GOLD, OAK, TIMBER, WALNUT, Prop, lathe, vec


def sack():
    bag = Prop()
    weave = [(0.402, 0), (0.475, 0.077), (0.5, 0.24), (0.451, 0.52),
             (0.376, 0.681), (0.206, 0.755), (0.101, 0.82), (0.16, 0.918), (0.214, 0.974)]
    sections = []
    for radius, height in weave:
        pleat = 0.012 if height < 0.7 else 0.033
        curve = []
        for i in range(16):
            angle = tau * i / 16
            r = radius + pleat * cos(7 * angle)
            curve.append(vec(r * cos(angle) - height ** 2 * 0.082, r * sin(angle)))
        sections.append((height, curve))
    bag.add(f"loft({sections},segs=16)", (255, 232, 175), CANVAS, smooth=66)
    for z in (0.792, 0.834):
        bag.add("cyl(0.157,0.043,segs=12)", (160, 49, 42), at=(-0.055, 0, z))
    bag.add("cyl(0.151,0.026,segs=12)", (91, 62, 24), at=(-0.082, 0, 0.969))
    bag.add(lathe([(0.49, 0.098), (0.505, 0.118), (0.51, 0.15)], 16), (197, 50, 33))
    for side in (-1, 1):
        bag.add("cyl(0.167,0.038,axis=y,segs=14)", (176, 44, 37),
                at=(-0.019, 0.483 * side, 0.364), spin=(10 * side, 0, 0))
        for i in (-1, 0, 1):
            bag.add("cyl(0.033,0.024,axis=y,segs=6) | scale(0.85,1,1.9)", CREAM,
                    at=(-0.019 + 0.068 * i, 0.513 * side, 0.398 - 0.05 * abs(i)),
                    spin=(10 * side, i * 36, 0))
    return bag


def sign():
    post = Prop()
    post.add("box(0.181,0.481,0.978) | bevel(all,0.029,segs=1)", OAK, TIMBER, at=(0, 0, 0.489))
    post.add("box(0.238,0.609,0.09)", BLACK, at=(0, 0, 0.1))
    post.add("box(0.234,0.62,0.041)", COPPER, at=(0, 0, 0.968))
    outline = [(-0.49, -0.162), (0.25, -0.162), (0.5, 0), (0.25, 0.162), (-0.49, 0.162),
               (-0.421, 0.064), (-0.474, 0.02), (-0.386, -0.014)]
    chevron = [(-0.264, -0.03), (0.077, -0.03), (0.077, -0.098), (0.285, 0),
               (0.077, 0.098), (0.077, 0.03), (-0.264, 0.03)]
    for side in (-1, 1):
        for size, depth, width, tint in [(1, 0.308, 0.126, WALNUT), (0.879, 0.426, 0.051, (39, 130, 128))]:
            points = [vec(x * size, z * size) for x, z in outline]
            post.add(f"extrude2d({points},{-width},{width})", tint,
                     at=(0, side * depth, 0.733), spin=(90, 0, 0))
        post.add(f"extrude2d({chevron},-0.013,0.013)", CREAM,
                 at=(0, side * 0.482, 0.733), spin=(90, 0, 0))
        for row in (-1, 1):
            post.add("cyl(0.026,0.042,axis=y,segs=8)", GOLD,
                     at=(-0.325, side * 0.48, 0.733 + 0.077 * row))
    return post


FIXTURES = {"sack": sack, "sign": sign}
