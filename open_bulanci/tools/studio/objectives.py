from math import cos, pi, sin, tau

import numpy as np

from equipment import Sculpture
from rig import animate, bind
from sprites import actor_frame, atlas, load


ROWS = ("flag", "flag_crest", "flag_trough", "supply", "dropped", "planted", "pedestal", "site", "planted_dim")
POLE_HEIGHT = 0.28


def disc(radius, height, sides=32):
    return f"cyl({radius},{height},segs={sides})"


def oval(rx, ry, rz):
    return f"sphere(1,segs=18,rings=10) | scale({rx},{ry},{rz})"


def points(radius, count):
    return [(cos(i * tau / count) * radius, sin(i * tau / count) * radius) for i in range(count)]


def crescent(radius):
    outer = [(cos(t) * radius, sin(t) * radius) for t in np.linspace(0.20 * pi, 1.8 * pi, 22)]
    inner = [((0.6 + cos(t) * 0.64) * radius, sin(t) * radius * 0.62)
             for t in np.linspace(-0.49 * pi, -1.51 * pi, 13)]
    return [(round(x, 6), round(y, 6)) for x, y in outer + inner]


def star(radius):
    return [(round(x * (0.53 if i % 2 else 1), 6), round(y * (0.53 if i % 2 else 1), 6))
            for i, (x, y) in enumerate(points(radius, 10))]


def flag():
    item = Sculpture()
    item.part("foot", disc(0.123, 0.044), "Cocoa", (0, 0, 0.022))
    item.part("socket", disc(0.075, 0.067), "Amber", (0, 0, 0.074))
    item.part("pole", disc(0.032, 1.22, 16), "Wood", (0, 0, 0.62))
    item.part("finial", oval(0.066, 0.066, 0.086), "Lemon", (0, 0, 1.25))
    for i, z in enumerate((0.664, 1.096, 1.165)):
        item.part(f"tie{i}", disc(0.047, 0.041, 16), "Gold", (0, 0, z))
    x = np.linspace(0.021, 0.706, 22)
    spine = [(round(px, 6), round(-0.19 * px - 0.042 * sin(px * tau / 0.68), 6)) for px in x.tolist()]
    edge = [(sx, round(y + 0.035, 6)) for sx, y in reversed(spine)]
    sheet = f"extrude2d({spine + edge},0.66,1.10)"
    item.part("banner", sheet, "Cloth", bone="Grip/Hoist", pivot=(0.021, 0, 0.88))
    hem = f"extrude2d({spine + edge},0.647,0.68)"
    item.part("piping", hem, "Lemon", bone="Grip/Hoist/Field", pivot=(0.36, -0.07, 0.88))
    item.part("edge", hem, "Lemon", (0, 0, 0.429), bone="Grip/Hoist/Field")
    item.part("moon", f"extrude2d({crescent(0.157)},-0.058,0.067)", "Gold",
              (0.323, -0.049, 0.881), (90, 0, 0), bone="Grip/Hoist/Field")
    item.part("star", f"extrude2d({star(0.065)},-0.044,0.052)", "Lemon",
              (0.447, -0.034, 0.896), (90, -15, 0), bone="Grip/Hoist/Field")
    item.part("tassel", oval(0.024, 0.026, 0.035), "Gold", (0.703, -0.129, 0.66),
              bone="Grip/Hoist/Field/Fly", pivot=(0.651, -0.094, 0.88))
    return item


def supply():
    item = Sculpture()
    item.slab("trunk", (0.96, 0.67, 0.40), "Wood", (0, 0, 0.235))
    for i, z in enumerate((0.068, 0.414)):
        item.slab(f"frame{i}", (1.01, 0.713, 0.068), "Cocoa", (0, 0, z))
    for i, x in enumerate((-0.329, 0.329)):
        item.slab(f"strap{i}", (0.084, 0.727, 0.443), "Amber", (x, 0, 0.241))
        for j, z in enumerate((0.149, 0.341)):
            item.barrel(f"stud{i}_{j}", 0.021, 0.765, "Lemon", (x, 0, z))
    for i, x in enumerate((-0.505, 0.505)):
        item.part(f"handle{i}", "torus(0.09,0.021,segs=18,rings=6)", "Gold", (x, 0, 0.237), (0, 90, 0))
    item.slab("lockPlate", (0.215, 0.051, 0.19), "Cocoa", (0, -0.363, 0.315))
    item.slab("lock", (0.16, 0.045, 0.162), "Gold", (0, -0.392, 0.322))
    item.barrel("keyhole", 0.03, 0.019, "Rubber", (0, -0.416, 0.335))
    for i, (size, offset, z, mat) in enumerate(((0.84, 0.03, 0.495, "Turquoise"),
                                               (0.77, -0.036, 0.591, "Towel"))):
        item.slab(f"sheet{i}", (size, 0.617, 0.11), mat, (offset, 0, z), bone="Grip/Bedding", pivot=(0, 0, 0.442))
        for j, x in enumerate((-size * 0.33, size * 0.33)):
            item.slab(f"band{i}_{j}", (0.049, 0.621, 0.114), "Flax", (offset + x, 0, z), bone="Grip/Bedding")
    item.part("cushion", oval(0.371, 0.27, 0.129), "White", (-0.015, 0, 0.711), bone="Grip/Bedding")
    for i, x in enumerate((-0.237, 0.213)):
        for j, y in enumerate((-0.159, 0.159)):
            item.part(f"ear{i}_{j}", oval(0.136, 0.102, 0.059), "White", (x, y, 0.716),
                      (0, 0, 40 if i == j else -40), bone="Grip/Bedding")
    return item


def alarm(planted, flashing):
    item = Sculpture()
    casing = "Berry" if planted else "Bluebell"
    lamp = "Scarlet" if flashing else "Cocoa"
    item.barrel("drum", 0.252, 0.191, casing, (0, 0, 0.283))
    item.barrel("trim", 0.264, 0.081, "Amber", (0, -0.084, 0.283))
    item.barrel("dial", 0.231, 0.042, "Flax", (0, -0.126, 0.283))
    item.part("bezel", "torus(0.231,0.015,segs=36,rings=6)", "Lemon", (0, -0.146, 0.283), (90, 0, 0))
    for i, (x, z) in enumerate(points(0.185, 12)):
        item.barrel(f"marker{i}", 0.020 if i % 3 == 0 else 0.011, 0.011, "Cocoa", (x, -0.15, 0.283 + z))
    item.part("hours", "box(0.041,0.014,0.158)", "Blued", (-0.055, -0.16, 0.322), (0, -51, 0))
    item.part("minutes", "box(0.023,0.019,0.183) | move(0,0,0.081)", "Berry", (0, -0.17, 0.283),
              (0, 17, 0), bone="Grip/Hand", pivot=(0, -0.17, 0.283))
    item.barrel("center", 0.032, 0.034, lamp, (0, -0.174, 0.283))
    for i, side in enumerate((-1, 1)):
        item.part(f"foot{i}", oval(0.076, 0.094, 0.061), "Blued", (0.168 * side, 0, 0.065))
        item.part(f"bell{i}", oval(0.116, 0.104, 0.084), casing, (0.181 * side, 0, 0.533), (0, 27 * side, 0))
        item.part(f"lip{i}", disc(0.12, 0.039, 20), "Gold", (0.165 * side, 0, 0.496), (0, 27 * side, 0))
        item.part(f"pin{i}", oval(0.032, 0.032, 0.041), "Gold", (0.221 * side, 0, 0.613))
        item.part(f"signal{i}", oval(0.046, 0.052, 0.043), lamp, (0.249 * side, 0, 0.28))
    item.part("button", disc(0.065, 0.076, 20), "Blued", (0, 0, 0.545))
    item.part("snooze", oval(0.086, 0.075, 0.058), lamp, (0, 0, 0.607))
    if flashing:
        item.part("light", oval(0.043, 0.028, 0.019), "Flax", (0.012, -0.037, 0.643))
    item.barrel("windKey", 0.079, 0.048, "Gold", (0, 0.109, 0.283))
    item.barrel("back", 0.047, 0.017, lamp, (0, 0.134, 0.283))
    if planted:
        item.part("base", disc(0.342, 0.062, 8), "Blued", (0, 0, 0.03))
        item.part("ring", "torus(0.296,0.032,segs=24,rings=8)", lamp, (0, 0, 0.064))
    return item


def pedestal():
    item = Sculpture()
    item.part("base", disc(0.503, 0.073, 12), "Whiskey", (0, 0, 0.036))
    item.part("trim", disc(0.509, 0.033, 12), "Gold", (0, 0, 0.074))
    item.part("plinth", "cone(0.462,0.375,0.125,segs=12)", "Cloth", (0, 0, 0.148))
    item.part("cushion", oval(0.399, 0.399, 0.076), "Cloth", (0, 0, 0.199))
    item.part("cup", disc(0.128, 0.06, 16), "Cocoa", (0, 0, 0.251))
    item.part("ring", "torus(0.117,0.021,segs=20,rings=6)", "Lemon", (0, 0, POLE_HEIGHT))
    for i, (x, y) in enumerate(points(0.412, 6)):
        item.part(f"stud{i}", oval(0.047, 0.047, 0.047), "Lemon", (x, y, 0.169))
    return item


def site():
    item = Sculpture()
    item.part("disc", disc(0.718, 0.021, 24), "Blued", (0, 0, 0.013))
    item.part("inlay", disc(0.627, 0.017, 32), "Cocoa", (0, 0, 0.032))
    item.part("quilt", disc(0.511, 0.012, 36), "Cloth", (0, 0, 0.046))
    item.part("piping", "torus(0.519,0.019,segs=40,rings=6)", "Gold", (0, 0, 0.049))
    for i, (x, y) in enumerate(points(0.622, 16)):
        item.part(f"stripe{i}", "box(0.122,0.114,0.037)", "Lemon", (x, y, 0.052), (0, 0, 22.5 * i + 21))
    for i in (-1, 1):
        item.part("slash" if i < 0 else "backslash", "box(0.762,0.156,0.024)", "Cocoa", (0, 0, 0.064), (0, 0, 45 * i))
    return item


def compile_props(tool, destination, work):
    items = {
        "flag": flag(), "supply": supply(), "dropped": alarm(False, False),
        "planted": alarm(True, True), "planted_dim": alarm(True, False),
        "pedestal": pedestal(), "site": site()
    }
    destination.mkdir(parents=True, exist_ok=True)
    for name, item in items.items():
        out = bind(item.compile(tool, work, name))
        if name == "flag":
            crest = {"Hoist": {"rotation": [0, -13, 0]}, "Field": {"rotation": [0, 19, 3]},
                     "Fly": {"translation": [-0.032, 0.042, -0.071], "rotation": [0, 16, 5]}}
            trough = {"Hoist": {"rotation": [0, 12, 0]}, "Field": {"rotation": [0, -22, -5]},
                      "Fly": {"translation": [-0.047, -0.063, 0.115], "rotation": [0, -21, -6]}}
            animate(out, "Wave", [{}, crest, trough, {}], 0.145)
        elif name == "supply":
            animate(out, "Open", [{}, {"Bedding": {"translation": [0, 0.12, 0.04]}}, {}], 0.18)
        elif name in ("planted", "planted_dim", "dropped"):
            animate(out, "Tick", [{}, {"Hand": {"rotation": [0, 6, 0]}}], 1)
        else:
            animate(out, "Ready", [{}, {"Grip": {"rotation": [0, 30, 0]}}], 0.28)
        out.save(destination / (name + ".glb"))


def draw_props(directory):
    source = directory / "models"
    cloth = load(source / "flag.glb")
    waves = [actor_frame(cloth, "Wave", i) for i in range(3)]
    static = [actor_frame(load(source / f"{name}.glb")) for name in ROWS[3:]]
    atlas(directory / "objectives", waves + static)
