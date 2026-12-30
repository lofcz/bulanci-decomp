from shape import sculta


COLORS = {
    "Blued": ((51, 56, 61), 0.85),
    "Trim": ((164, 170, 172), 0.86),
    "Chrome": ((224, 224, 225), 0.91),
    "Rubber": ((31, 31, 34), 0.08),
    "Wood": ((149, 83, 45), 0.05),
    "Lens": ((63, 180, 193), 0.55),
    "Olive": ((105, 117, 55), 0.26),
    "Gold": ((243, 181, 50), 0.48),
    "Red": ((208, 38, 22), 0.31),
    "White": ((239, 239, 233), 0.10),
    "Sky": ((116, 183, 226), 0.5),
    "Cloth": ((248, 245, 239), 0.03),
    "Flax": ((236, 218, 183), 0.04),
    "Towel": ((235, 118, 95), 0.06),
    "Turquoise": ((41, 143, 141), 0.04),
    "Bluebell": ((64, 77, 148), 0.03),
    "Whiskey": ((103, 55, 33), 0.08),
    "Cocoa": ((79, 45, 37), 0.13),
    "Berry": ((166, 25, 49), 0.22),
    "Scarlet": ((255, 24, 21), 0.3),
    "Lemon": ((255, 217, 96), 0.6),
    "Amber": ((214, 130, 38), 0.43),
}


class Sculpture:
    def __init__(self):
        self.parts = []

    def part(self, name, shape, mat, at=(0, 0, 0), spin=(0, 0, 0), bone="Grip", pivot=None):
        rgb, metal = COLORS[mat]
        color = tuple(round(v / 255, 4) for v in rgb)
        origin = "" if pivot is None else f", pivot={pivot}"
        self.parts.append(
            f"{name} = {shape} | rot{spin} | move{at} | smooth(38) | unwrap()"
            f' | mat("{mat}",color={color},metallic={metal}) | group("{bone}"{origin})'
        )

    def slab(self, name, dims, mat, at, tilt=0, **parts):
        self.part(name, f"box{dims} | bevel(all,{round(min(dims) * 0.16, 5)},segs=1)",
                  mat, at, (tilt, 0, 0), **parts)

    def barrel(self, name, r, length, mat, at, **parts):
        self.part(name, f"cyl({r},{length},segs=16,axis=y)", mat, at, **parts)

    def compile(self, tool, dest, name):
        return sculta(tool, dest, "\n".join(self.parts), name, scene=True)


def rifle(kind):
    item = Sculpture()
    scoped = kind == "sniper"
    wood = kind in ("sniper", "shotgun")
    length = {"sniper": 0.594, "shotgun": 0.453, "machine": 0.495, "pistol": 0.352}[kind]
    item.slab("handle", (0.068, 0.094, 0.19), "Wood" if wood else "Blued", (0, 0, 0.018), 13)
    item.slab("receiver", (0.098, 0.221, 0.103), "Blued", (0, -0.027, 0.10))
    if kind != "pistol":
        item.slab("stock", (0.09, 0.184, 0.105), "Wood" if wood else "Trim", (0, 0.15, 0.075), -12)
        item.slab("pad", (0.096, 0.03, 0.124), "Rubber", (0, 0.242, 0.057))
    item.barrel("tube", 0.039, length - 0.11, "Trim", (0, -(length + 0.11) / 2, 0.113))
    item.barrel("muzzle", 0.053, 0.063, "Blued", (0, -length, 0.113))
    item.barrel("rim", 0.049, 0.009, "Chrome", (0, -length - 0.031, 0.113))
    item.barrel("bore", 0.033, 0.01, "Rubber", (0, -length - 0.034, 0.113))
    if scoped:
        item.slab("mount", (0.046, 0.15, 0.068), "Trim", (0, -0.075, 0.183))
        item.barrel("scope", 0.043, 0.276, "Blued", (0, -0.08, 0.231))
        item.barrel("eyepiece", 0.055, 0.069, "Rubber", (0, 0.042, 0.231))
        item.barrel("hood", 0.071, 0.09, "Blued", (0, -0.223, 0.231))
        item.barrel("brass", 0.07, 0.016, "Gold", (0, -0.263, 0.231))
        item.barrel("glass", 0.051, 0.016, "Lens", (0, -0.267, 0.231))
        item.slab("rest", (0.092, 0.23, 0.058), "Wood", (0, -0.173, 0.062))
    elif kind == "shotgun":
        item.barrel("lowerTube", 0.036, 0.326, "Blued", (0, -0.256, 0.044))
        item.slab("pump", (0.094, 0.162, 0.074), "Wood", (0, -0.244, 0.036), bone="Grip/Pump", pivot=(0, -0.244, 0.036))
        for i in range(3):
            item.slab(f"groove{i}", (0.096, 0.012, 0.077), "Rubber", (0, -0.21 - i * 0.036, 0.036), bone="Grip/Pump")
    elif kind == "machine":
        item.slab("magazine", (0.086, 0.084, 0.155), "Blued", (0, -0.16, 0.027), -12)
        item.slab("magLip", (0.092, 0.091, 0.025), "Gold", (0, -0.175, -0.046))
        item.barrel("jacket", 0.056, 0.198, "Blued", (0, -0.225, 0.113))
        for i in range(4):
            item.barrel(f"ring{i}", 0.058, 0.012, "Trim", (0, -0.166 - i * 0.043, 0.113))
    else:
        item.slab("slide", (0.086, 0.218, 0.042), "Chrome", (0, -0.04, 0.156),
                  bone="Grip/Slide", pivot=(0, -0.04, 0.156))
        for i in range(3):
            item.barrel(f"slot{i}", 0.04, 0.019, "Rubber", (0, -0.18 - i * 0.043, 0.113))
    return item


def rocket():
    item = Sculpture()
    item.barrel("launcher", 0.087, 0.678, "Olive", (0, -0.14, 0.14))
    for label, y in (("cap", 0.19), ("bell", -0.461)):
        item.barrel(label, 0.101, 0.058, "Trim", (0, y, 0.14))
    item.barrel("inside", 0.078, 0.024, "Rubber", (0, -0.49, 0.14))
    item.barrel("stripe", 0.089, 0.038, "Gold", (0, -0.348, 0.14))
    item.part("tip", "cone(0.074,0.012,0.114,segs=16)", "Red", (0, -0.542, 0.14), (90, 0, 0))
    item.slab("handle", (0.07, 0.1, 0.132), "Blued", (0, 0, 0.006), -14)
    item.slab("sight", (0.025, 0.03, 0.064), "Rubber", (0, -0.25, 0.237))
    return item


def missile():
    item = Sculpture()
    item.barrel("case", 0.063, 0.228, "Olive", (0, 0, 0))
    item.barrel("ring", 0.068, 0.021, "Gold", (0, -0.1, 0))
    item.part("tip", "cone(0.064,0.012,0.108,segs=16)", "Red", (0, -0.166, 0), (90, 0, 0))
    for i in range(4):
        item.part(f"fin{i}", "box(0.012,0.078,0.064) | move(0,0.088,0.072)", "Trim", spin=(0, i * 90, 0))
    return item


def grenade(kind):
    item = Sculpture()
    if kind == "explosive":
        item.part("shell", "sphere(0.113,segs=14,rings=10) | scale(0.94,0.94,1.08)", "Olive", (0, 0, 0.10))
        for i, z in enumerate((0.057, 0.119, 0.171)):
            item.part(f"groove{i}", f"cyl({[0.104, 0.109, 0.092][i]},0.019,segs=14)", "Blued", (0, 0, z))
        item.part("collar", "cyl(0.055,0.046,segs=14)", "Gold", (0, 0, 0.218))
    else:
        smoke = kind == "smoke"
        item.part("body", "cyl(0.081,0.226,segs=20)", "Sky" if smoke else "Blued", (0, 0, 0.109))
        for i, z in enumerate((0.005, 0.214)):
            item.part(f"cap{i}", "cyl(0.088,0.028,segs=20)", "Trim", (0, 0, z))
        if smoke:
            item.part("band", "cyl(0.082,0.074,segs=20)", "White", (0, 0, 0.127))
            item.part("stripe", "cyl(0.083,0.018,segs=20)", "Red", (0, 0, 0.079))
        else:
            for i in range(3):
                item.part(f"strip{i}", "cyl(0.082,0.029,segs=20)", "Gold" if i == 1 else "White", (0, 0, 0.054 + 0.055 * i))
    item.slab("fuse", (0.057, 0.058, 0.067), "Rubber", (0, 0, 0.247))
    item.part("ring", "torus(0.044,0.009,segs=16,rings=6)", "Chrome", (0.057, -0.017, 0.284),
              (87, 0, -18), bone="Grip/Ring", pivot=(0.018, 0, 0.258))
    item.slab("lever", (0.04, 0.10, 0.032), "Trim", (-0.034, -0.008, 0.266))
    return item


def mine():
    item = Sculpture()
    item.part("base", "cyl(0.137,0.073,segs=20) | bevel(all,0.009)", "Olive", (0, 0, 0.036))
    item.part("trim", "cyl(0.117,0.021,segs=20)", "Trim", (0, 0, 0.079))
    item.part("trigger", "cyl(0.072,0.018,segs=20)", "Red", (0, 0, 0.097),
              bone="Grip/Button", pivot=(0, 0, 0.097))
    return item


def remote():
    item = Sculpture()
    item.slab("body", (0.147, 0.099, 0.212), "Blued", (0, 0, 0.070))
    item.slab("case", (0.119, 0.041, 0.128), "Gold", (0, -0.037, 0.086))
    item.barrel("trigger", 0.036, 0.035, "Red", (0, -0.06, 0.107),
                bone="Grip/Button", pivot=(0, -0.06, 0.107))
    item.part("aerial", "cyl(0.012,0.152,segs=10)", "Trim", (0.041, 0, 0.231))
    item.part("tip", "sphere(0.023,segs=12,rings=8)", "Red", (0.041, 0, 0.31))
    return item


def collection():
    return {
        "sniper": rifle("sniper"),
        "explosive": grenade("explosive"),
        "smoke": grenade("smoke"),
        "flash": grenade("flash"),
        "pistol": rifle("pistol"),
        "shotgun": rifle("shotgun"),
        "machine": rifle("machine"),
        "rocket": rocket(),
        "mine": mine(),
        "detonator": remote(),
        "missile": missile()
    }
