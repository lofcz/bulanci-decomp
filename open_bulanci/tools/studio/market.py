from math import cos, sin

from scenery import BLACK, CREAM, GOLD, WHITE, Prop, lathe, ring, stall


TERRA = (184, 70, 38)
GLOSS = (254, 226, 126)
LEAF = (87, 181, 74)


def booth():
    return stall(linen=False)


def carp():
    fish = Prop()
    body = "sphere(1,segs=10,rings=6) | scale(0.449,0.182,0.269)"
    fish.add(body, (46, 173, 208), at=(-0.064, 0, 0.27), smooth=80)
    belly = "sphere(1,segs=10,rings=4) | scale(0.366,0.161,0.132)"
    fish.add(belly, (205, 230, 212), at=(-0.087, 0, 0.14), smooth=80)
    for outline, shade in [
        ([(0.227, 0.19), (0.517, 0.01), (0.433, 0.282), (0.517, 0.56), (0.232, 0.322)], GOLD),
        ([(-0.215, 0.47), (0.069, 0.678), (0.207, 0.411)], (35, 101, 162)),
    ]:
        fish.add(f"extrude2d({outline},-0.042,0.042)", shade, spin=(90, 0, 0), bone="Root/Fins")
    for y in (-1, 1):
        fish.add("cyl(0.09,0.046,axis=y,segs=10)", CREAM, at=(-0.291, y * 0.154, 0.347))
        fish.add("cyl(0.053,0.02,axis=y,segs=8)", BLACK, at=(-0.307, y * 0.184, 0.342))
        fin = [(-0.104, 0.317), (0.147, 0.283), (0.021, 0.146)]
        fish.add(f"extrude2d({fin},-0.013,0.013)", GOLD, at=(0, 0.177 * y, 0), spin=(90, 0, 0), bone="Root/Fins")
    return fish


def tea():
    pot = Prop()
    bowl = [(0.188, 0), (0.193, 0.051), (0.289, 0.156), (0.312, 0.247),
            (0.285, 0.338), (0.187, 0.446), (0.191, 0.481)]
    pot.add(lathe(bowl), (246, 235, 197), smooth=55)
    for z, radius, height, color in [(0.027, 0.204, 0.05, GOLD), (0.239, 0.318, 0.118, (205, 54, 95)),
                                      (0.319, 0.298, 0.019, GOLD), (0.467, 0.221, 0.032, GOLD)]:
        pot.add(f"cyl({radius},{height},segs=12)", color, at=(0, 0, z))
    lid = [(0.2, 0.481), (0.153, 0.525), (0.064, 0.55), (0.039, 0.593)]
    pot.add(lathe(lid), (189, 57, 91), bone="Root/Lid")
    pot.add("sphere(0.062,segs=8,rings=4)", GOLD, at=(0, 0, 0.607), bone="Root/Lid")
    pot.add("pipe(0.173,0.117,0.074,segs=12,axis=y)", GOLD, at=(0.314, 0, 0.264))
    profile = [(0.224, 0.158), (0.378, 0.172), (0.519, 0.463), (0.401, 0.419),
               (0.321, 0.309), (0.218, 0.35)]
    pot.add(f"extrude2d({profile},-0.06,0.06)", CREAM, spin=(90, 0, 180))
    return pot


def pear():
    fruit = Prop()
    profile = [(0.111, 0), (0.193, 0.036), (0.263, 0.129), (0.271, 0.234),
               (0.201, 0.364), (0.118, 0.523), (0.068, 0.557), (0.009, 0.543)]
    fruit.add(lathe(profile, 10), (222, 209, 46), smooth=85)
    fruit.add("cyl(0.022,0.19,segs=6)", (132, 65, 36), at=(0.026, 0, 0.594), spin=(0, 16, 0))
    leaf = [(0.024, 0.605), (0.152, 0.701), (0.341, 0.624), (0.218, 0.54), (0.119, 0.538)]
    fruit.add(f"extrude2d({leaf},-0.041,0.041)", LEAF, spin=(90, 0, 0), bone="Root/Leaf")
    return fruit


def loaf():
    bread = Prop()
    bread.add("sphere(1,segs=12,rings=6) | scale(0.492,0.239,0.216)", (231, 141, 57),
              at=(0, 0, 0.216), smooth=80)
    for x in (-0.225, 0, 0.225):
        z = 0.276 if x else 0.306
        slash = "sphere(1,segs=8,rings=4) | scale(0.052,0.192,0.142)"
        bread.add(slash, GLOSS, at=(x, 0, z), spin=(0, 0, -29))
    return bread


def planter():
    box = Prop()
    box.add("box(0.896,0.252,0.247) | bevel(all,0.033,segs=1)", TERRA, at=(0, 0.066, 0.124))
    box.add("box(0.963,0.282,0.069)", (222, 116, 55), at=(0, 0.067, 0.226))
    box.add("box(0.916,0.243,0.016)", (93, 46, 34), at=(0, 0.067, 0.261))
    petals = ring(12, lambda a, k: ((0.067 if k % 2 else 0.112) * cos(a),
                                   (0.117 if k % 2 else 0.181) * sin(a)))
    leaf = [(0, 0), (0.144, -0.037), (0.211, 0.024), (0.121, 0.114)]
    for k, (x, y, h, tone) in enumerate([(-0.355, 0.13, 0.46, WHITE), (-0.19, 0.056, 0.553, CREAM),
                                          (-0.011, 0.124, 0.447, WHITE), (0.172, 0.049, 0.51, WHITE),
                                          (0.346, 0.127, 0.458, CREAM)]):
        joint = f"Root/Bloom{k}"
        box.add("cyl(0.021,0.213,segs=4)", LEAF, at=(x, y, 0.362), bone=joint)
        tilt = (-34 - k * 5, 0, 22 * k - 41)
        box.add(f"extrude2d({petals},-0.017,0.017)", tone, at=(x, y, h), spin=tilt,
                tint=tone == WHITE, bone=joint)
        box.add("sphere(0.044,segs=6,rings=3)", GOLD, at=(x, y + 0.022, h + 0.016), bone=joint)
        box.add(f"extrude2d({leaf},-0.026,0.023)", LEAF, at=(x, y, 0.357),
                spin=(26, 34, k * 144), bone=joint)
    return box


MARKET = {"booth": booth, "carp": carp, "tea": tea, "pear": pear, "loaf": loaf, "planter": planter}
