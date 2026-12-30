from math import cos, sin, tau

from scenery import BLACK, CANVAS, COPPER, CREAM, GOLD, OAK, TIMBER, WALNUT, WHITE, Prop, ring


IRON = (64, 77, 95)
ENAMEL = (48, 113, 120)
RUST = (139, 62, 33)
STEEL = (160, 174, 177)
BRASS = (219, 152, 59)
RED = (190, 43, 26)


def steam_pair():
    main = Prop()
    for x in (-0.371, 0.371):
        main.add("box(0.083,0.835,0.374)", IRON, at=(x, 0, 0.187))
    for y, paint in [(0.188, COPPER), (-0.188, ENAMEL)]:
        main.add("cyl(0.319,1,axis=x,segs=9) | scale(1,0.492,1)", paint, at=(0, y, 0.532))
        for x in (-0.371, 0.371):
            main.add("cyl(0.385,0.053,axis=x,segs=10) | scale(1,0.492,1)", BRASS, at=(x, y, 0.532))
        main.add("cyl(0.357,0.093,axis=x,segs=10) | scale(1,0.492,1)", IRON, at=(0, y, 0.532))
    main.add("cyl(0.046,0.316,segs=8) | scale(0.284,1,1)", BRASS, at=(0, 0.188, 0.92))
    main.add("pipe(0.188,0.14,0.095,segs=10) | scale(0.278,1,1)", RED, at=(0, 0.188, 1.046))
    for angle in (0, 90):
        main.add(f"box(0.356,0.053,0.078) | rot(0,0,{angle}) | scale(0.278,1,1)",
                 RED, at=(0, 0.188, 1.046))
    return main


def loom():
    frame = Prop()
    frame.add("box(0.938,0.045,0.772)", WALNUT, TIMBER, at=(0, 0.015, 0.487))
    frame.add("box(0.652,0.016,0.649)", CREAM, CANVAS, at=(0, 0.044, 0.49), bone="Root/Warp")
    for x in range(-5, 6):
        frame.add("box(0.026,0.012,0.671)", WHITE, at=(x * 0.056, 0.056, 0.499),
                  tint=True, bone="Root/Warp")
    for x in (-0.406, 0.406):
        frame.add("box(0.093,0.113,0.971)", OAK, TIMBER, at=(x, 0.042, 0.496))
        for z in (0.137, 0.851):
            frame.add("box(0.125,0.132,0.193)", IRON, at=(x, 0.046, z))
            frame.add("cyl(0.053,0.019,axis=y,segs=6) | scale(0.497,1,1)", GOLD, at=(x, 0.119, z))
    for z, color in [(0.137, COPPER), (0.854, BRASS)]:
        frame.add("cyl(0.11,0.809,axis=x,segs=10)", color, at=(0, 0.064, z), bone="Root/Reel")
        frame.add("cyl(0.117,0.602,axis=x,segs=10)", WHITE, CANVAS, at=(0, 0.064, z), tint=True, bone="Root/Reel")
    frame.add("box(0.744,0.031,0.081)", IRON, at=(0, 0.093, 0.432))
    frame.add("box(0.197,0.043,0.126) | bevel(all,0.015,segs=1)", GOLD, at=(0.074, 0.129, 0.432),
              bone="Root/Shuttle")
    return frame


def clock():
    dial = Prop()
    for r, depth, shade, y in [(0.5, 0.09, IRON, 0.032), (0.452, 0.08, BRASS, 0.051),
                               (0.389, 0.024, CREAM, 0.087)]:
        dial.add(f"cyl({r},{depth},axis=y,segs=20)", shade, at=(0, y, 0.5))
    for i, (x, z) in enumerate(ring(12, lambda a, _: (0.308 * sin(a), 0.308 * cos(a)))):
        ticks = "box(0.057,0.019,0.111)" if i % 3 == 0 else "box(0.026,0.016,0.064)"
        dial.add(ticks, RUST if i % 3 == 0 else IRON, at=(x, 0.106, 0.5 + z), spin=(0, i * 30, 0))
    for angle, length, y in [(31, 0.276, 0.123), (-56, 0.196, 0.137)]:
        hand = f"box(0.046,0.019,{length}) | move(0,0,{length * 0.5})"
        dial.add(hand, BLACK, at=(0, y, 0.5), spin=(0, angle, 0), bone="Root/Hands")
    dial.add("cyl(0.051,0.027,axis=y,segs=8)", RED, at=(0, 0.157, 0.5))
    return dial


def freight_door():
    hatch = Prop()
    hatch.add("box(0.958,0.044,0.924)", IRON, at=(0, 0.016, 0.462))
    for row in range(7):
        z = 0.065 + 0.109 * row
        hatch.add("box(0.891,0.035,0.096)", WHITE, at=(0, 0.049, z), tint=True)
        hatch.add("box(0.89,0.019,0.014)", STEEL, at=(0, 0.064, z + 0.032))
    for x in (-0.468, 0.468):
        hatch.add("box(0.064,0.088,0.982)", ENAMEL, at=(x, 0.041, 0.491))
        for z in (0.121, 0.879):
            hatch.add("box(0.076,0.093,0.075)", BRASS, at=(x, 0.048, z))
    hatch.add("box(1,0.074,0.148)", IRON, at=(0, 0.065, 0.903))
    for x in range(-4, 5):
        hatch.add("box(0.049,0.019,0.113)", GOLD, at=(0.106 * x, 0.109, 0.905), spin=(0, 28, 0))
    hatch.add("box(0.214,0.031,0.038)", BLACK, at=(0, 0.082, 0.136))
    return hatch


def fan():
    guard = Prop()
    guard.add("box(0.978,0.111,0.979) | bevel(all,0.036,segs=1)", ENAMEL, at=(0, 0.039, 0.5))
    guard.add("cyl(0.425,0.066,axis=y,segs=16)", BLACK, at=(0, 0.072, 0.5))
    guard.add("pipe(0.44,0.405,0.042,axis=y,segs=16)", BRASS, at=(0, 0.114, 0.5))
    edge = [(0.012, 0.048), (-0.057, 0.319), (0.051, 0.38), (0.183, 0.292), (0.061, 0.043)]
    for i in range(6):
        guard.add(f"extrude2d({edge},-0.123,-0.109)", STEEL, at=(0, 0, 0.5),
                  spin=(90, i * 60, 0), bone="Root/Rotor")
    guard.add("cyl(0.105,0.062,axis=y,segs=10)", GOLD, at=(0, 0.131, 0.5))
    for i in (-1, 0, 1):
        guard.add("box(0.833,0.021,0.026)", IRON, at=(0, 0.167, 0.5 + i * 0.139))
    return guard


FACTORY = {"steam": steam_pair, "loom": loom, "clock": clock, "shutter": freight_door, "fan": fan}
