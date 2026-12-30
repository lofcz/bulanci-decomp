from math import cos, sin, tau

from scenery import BLACK, CREAM, GOLD, OAK, STONE, TIMBER, WALNUT, WHITE, WINDOW, Prop


PINE = (51, 101, 51)
MOSS = (105, 148, 55)
FERN = (147, 184, 70)
BARK = (107, 62, 33)
HONEY = (255, 194, 86)
TWINE = (215, 169, 99)


def cabin():
    home = Prop()
    for x in (-0.472, 0.472):
        home.add("box(0.056,1.116,0.904)", WALNUT, TIMBER, at=(x, 0, 0.469))
        home.add("box(0.071,1.154,0.096)", (96, 95, 98), at=(x, 0, 0.06))
    for z in (0.117, 0.883):
        home.add("box(0.997,1.093,0.083)", OAK, TIMBER, at=(0, 0, z))
    for gable in (-0.5, 0.5):
        edge = [(-0.664, 0.93), (0, 1.153), (0.664, 0.93)]
        home.add(f"extrude2d({edge},-0.017,0.017)", BARK, at=(gable, 0, 0), spin=(90, 0, 90))
    for side in (-1, 1):
        for row in range(3):
            y = (0.137 + row * 0.229) * side
            z = 1.125 - row * 0.078
            for i in range(5):
                shade = 255 - ((i + 3 * row) % 4) * 13
                home.add("box(0.198,0.366,0.044)", (shade, shade, shade), tint=True,
                         at=((i - 2) * 0.2, y, z), spin=(-25 * side, 0, 0))
    home.add("cyl(0.046,1,axis=x,segs=8) | scale(1,2.4,1)", BARK, at=(0, 0, 1.154))
    return home


def shutters():
    light = Prop()
    for r, depth, shade, finish in [(0.359, 0.063, OAK, TIMBER), (0.311, 0.073, BARK, TIMBER),
                                    (0.269, 0.084, HONEY, WINDOW)]:
        light.add(f"cyl({r},0.033,axis=y,segs=16)", shade, finish, at=(0, depth, 0.51))
    light.add("box(0.527,0.049,0.03)", WALNUT, TIMBER, at=(0, 0.104, 0.5))
    light.add("box(0.041,0.046,0.549)", WALNUT, TIMBER, at=(0, 0.102, 0.51))
    for side in (-1, 1):
        x = side * 0.433
        light.add("box(0.183,0.06,0.441)", WHITE, at=(x, 0.061, 0.509), tint=True)
        for z in (0.367, 0.651):
            light.add("box(0.229,0.056,0.035)", CREAM, at=(x, 0.084, z))
    light.add("box(0.903,0.26,0.053) | bevel(all,0.01,segs=1)", OAK, TIMBER, at=(0, 0.091, 0.136))
    return light


def owl():
    stone = Prop()
    tone = (196, 184, 148)
    body = [(-0.413, 0.927), (0, 0.741), (0.413, 0.927), (0.306, 0.582),
            (0.378, 0.212), (0.223, 0.06), (-0.223, 0.06), (-0.378, 0.212), (-0.306, 0.582)]
    stone.add(f"extrude2d({body},-0.119,0.027)", tone, STONE, spin=(90, 0, 0))
    for side in (-1, 1):
        x = 0.193 * side
        for radius, y, color, surface in [(0.179, 0.121, (81, 110, 97), STONE),
                                           (0.131, 0.137, (104, 242, 188), WINDOW),
                                           (0.071, 0.154, BLACK, STONE)]:
            stone.add(f"cyl({radius},0.028,segs=10,axis=y)", color, surface, at=(x, y, 0.626))
        stone.add("box(0.143,0.074,0.097)", MOSS, at=(side * 0.19, 0.116, 0.085))
        for i in range(3):
            stone.add("box(0.217,0.054,0.041)", tone, at=(side * 0.083, 0.133, 0.193 + i * 0.081),
                      spin=(0, -side * 32, 0))
    stone.add("extrude2d([(-0.087,0.562),(0.084,0.562),(0,0.406)],-0.195,-0.111)",
              GOLD, spin=(90, 0, 0))
    return stone


def ivy():
    trail = Prop()
    leaf = [(-0.094, 0.069), (-0.013, 0.084), (0.092, 0.038), (0.022, -0.129), (-0.059, -0.036)]
    for i, span in enumerate((5, 2, 4, 3)):
        for j in range(span):
            shade = (PINE, MOSS, FERN)[(i + j) % 3]
            x = (i - 1.5) * 0.19 + 0.037 * sin(j * 3.8)
            angle = (j % 2 - 0.5) * 32
            trail.add(f"extrude2d({leaf},-0.065,-0.026)", shade,
                      at=(x, 0.023 * (j % 2), 0.964 - j * 0.199), spin=(90, angle, 0))
        trail.add("sphere(1,segs=6,rings=3) | scale(0.149,0.211,0.118)",
                  MOSS, at=((i - 1.5) * 0.218, -0.082, 1.004))
    return trail


def logs():
    pile = Prop()
    for i, (y, z) in enumerate([(-0.25, 0.248), (0.25, 0.248), (0, 0.752)]):
        pile.add("cyl(0.248,0.978,axis=x,segs=9)", WALNUT if i else OAK, TIMBER, at=(0, y, z))
        pile.add("cyl(0.184,1,axis=x,segs=9)", (231, 173, 90), at=(0, y, z))
        pile.add("cyl(0.071,1.005,axis=x,segs=8)", BARK, at=(0, y, z))
    for x in (-0.272, 0.272):
        hull = [(-0.471, 0.073), (0.471, 0.073), (0.521, 0.332), (0.247, 0.877),
                (0.164, 1.014), (-0.164, 1.014), (-0.247, 0.877), (-0.521, 0.332)]
        pile.add(f"extrude2d({hull},-0.017,0.017)", TWINE, at=(x, 0, 0), spin=(90, 0, 90))
    return pile


def hearth():
    fire = Prop()
    fire.add("cyl(0.394,0.058,segs=12)", (75, 58, 49), at=(0, 0, 0.029))
    for j in range(10):
        a = j * tau / 10
        x, y = 0.429 * cos(a), 0.429 * sin(a)
        tone = (233, 207, 183) if j % 3 else (158, 162, 162)
        fire.add("sphere(1,segs=6,rings=3) | scale(0.109,0.137,0.425)", tone, STONE,
                 at=(x, y, 0.38 + 0.063 * (j % 2)), spin=(0, 0, j * 36), smooth=30)
    for k in range(5):
        a = k * tau / 5
        log = "cyl(0.062,0.414,axis=x,segs=6) | scale(1,1,3.8)"
        fire.add(log, BARK, TIMBER, at=(0.209 * cos(a), 0.209 * sin(a), 0.318),
                 spin=(0, 0, 72 * k + 90))
    return fire


def fern():
    tuft = Prop()
    for i in range(8):
        color = MOSS if i % 2 else PINE
        h = 0.257 + 0.068 * (i % 3)
        blade = [(0, 0), (0.121, -0.084), (0.203, -0.048), (h, 0), (0.223, 0.062), (0.091, 0.039)]
        tuft.add(f"extrude2d({blade},0,0.038)", color, at=(0, 0, 0),
                 spin=(0, i * 4 - 53, i * 45))
    for x, y in ((-0.073, 0.079), (0.107, -0.021), (-0.019, -0.084)):
        tuft.add("sphere(0.047,segs=5,rings=3)", WHITE, tint=True, at=(x, y, 0.245))
    return tuft


WOODLAND = {"cabin": cabin, "shutters": shutters, "owl": owl, "ivy": ivy,
            "logs": logs, "hearth": hearth, "fern": fern}
