from builder import Arena, DROP_COUNT, HALF, UNIT, center


MIN_SPACING = 14
MAX_COVER_DISTANCE = 6
MAX_SUPPLY_DISTANCE = 12
EDGE_INSET = 3
SIGHT_RANGE = 1024 // UNIT


def around(tiles, radius):
    span = range(-radius, radius + 1)
    offsets = [(x, y) for x in span for y in span if x*x + y*y <= radius**2]
    return {(x + dx, y + dy) for x, y in tiles for dx, dy in offsets}


def shielded(cover, x, y, u, v):
    dx, dy = u - x, v - y
    steps = max(abs(dx), abs(dy))
    for i in range(1, steps):
        tx, fx = divmod(dx * i + steps // 2, steps)
        ty, fy = divmod(dy * i + steps // 2, steps)
        if (x + tx, y + ty) in cover:
            offset = max(abs(fx - steps // 2), abs(fy - steps // 2))
            if offset * 3 <= steps:
                return True
    return False


class Grove(Arena):
    supply_count = 128

    def landings(self, floors, occupied):
        cover = set()
        clear = {
            (x, y) for x, y, z in floors if z == 0
            and EDGE_INSET <= x < self.width - EDGE_INSET
            and EDGE_INSET <= y < self.height - EDGE_INSET
        }
        for (a, b, base), (c, d, top), ramp, _ in self.solids:
            tiles = {(x, y) for x in range(a // UNIT, c // UNIT) for y in range(b // UNIT, d // UNIT)}
            clear -= tiles
            if ramp == "Flat" and base == 0 and top > HALF:
                cover.update(tiles)
        supplies = {(x // UNIT, y // UNIT) for x, y, z in self.loot if z == 0}
        reserved = {(x // UNIT, y // UNIT) for x, y, _ in occupied}
        candidates = clear & around(cover, MAX_COVER_DISTANCE) & around(supplies, MAX_SUPPLY_DISTANCE)
        candidates -= around(supplies | reserved, 2)
        spacing = {cell: self.width**2 + self.height**2 for cell in sorted(candidates)}
        start = min(spacing, key=lambda p: (p[0] - self.width // 2)**2 + (p[1] - self.height // 2)**2)
        drops = []
        for _ in range(DROP_COUNT):
            assert spacing, "Not enough sheltered landings"
            x, y = max(spacing, key=spacing.get) if drops else start
            drops.append(center(x, y))
            for u, v in list(spacing):
                distance = (x - u)**2 + (y - v)**2
                if distance < MIN_SPACING**2 or (
                    distance <= SIGHT_RANGE**2 and not shielded(cover, x, y, u, v)
                ):
                    del spacing[u, v]
                else:
                    spacing[u, v] = min(spacing[u, v], distance)
        return drops


def tree(woods, x, y, height, mushroom=False):
    trunk = 45 if mushroom else 62
    woods.wall(x, y, 1, 1, "Sand" if mushroom else "Timber", trunk)
    woods.prop("Mushroom" if mushroom else "Pine", x, y, trunk, height)


def cottage(woods, x, y):
    woods.wall(x - 6, y - 5, 5, 1, "Timber")
    woods.wall(x + 2, y - 5, 5, 1, "Timber")
    woods.wall(x - 6, y - 4, 1, 9, "Timber")
    woods.wall(x + 6, y - 4, 1, 3, "Timber")
    woods.wall(x + 6, y + 2, 1, 3, "Timber")
    woods.wall(x - 6, y + 5, 3, 1, "Timber")
    woods.wall(x, y + 5, 7, 1, "Timber")
    woods.bedding(x - 4, y - 3, 3, 2)
    woods.spool(x + 4, y + 3, True)
    woods.light(x + 1, y + 1, 68, 242, (255, 202, 111))
    woods.loot.append(center(x - 2, y + 2))


def ruin(woods, x, y):
    woods.wall(x - 4, y - 4, 9, 1, "Stone", 65)
    woods.wall(x - 4, y - 3, 1, 5, "Stone", 58)
    woods.wall(x + 3, y, 1, 5, "Stone", 43)
    woods.wall(x - 2, y + 4, 5, 1, "Stone", 39)
    woods.wall(x + 5, y - 3, 2, 1, "Stone", 19)
    woods.wall(x - 6, y + 1, 2, 2, "Stone", 19)
    tree(woods, x + 5, y + 5, 93)
    woods.light(x, y, 43, 173, (152, 238, 204))
    woods.loot.append(center(x, y))


def camp(woods, x, y):
    woods.wall(x - 6, y - 3, 4, 1, "Timber", 20)
    woods.bedding(x + 3, y + 2, 3, 1)
    woods.bedding(x - 5, y + 3, 3, 1)
    woods.wall(x + 1, y - 4, 3, 1, "Timber", 24)
    woods.prop("Banner", x + 2, y - 4, 24, 84)
    tree(woods, x - 5, y, 96, True)
    tree(woods, x + 5, y - 3, 118, True)
    woods.light(x, y, 37, 202, (255, 178, 98))
    woods.loot.append(center(x - 1, y))


def tower(woods, x, y):
    woods.deck(x - 3, y - 3, 6, 6)
    for dx in (-3, 2):
        for dy in (-3, 2):
            woods.wall(x + dx, y + dy, 1, 1, "Timber", 80)
    woods.ramp(x - 2, y + 3, "North")
    woods.ramp(x + 3, y - 2, "West")
    woods.prop("Banner", x + 2, y + 2, 96, 123)
    woods.light(x, y, 139, 227, (172, 221, 255))
    woods.loot.append(center(x, y, 96))


def footbridge(woods, x, y, vertical):
    woods.bridge(x, y, vertical, "Timber")
    woods.light(x, y, 143, 259, (168, 210, 253))
    if vertical:
        trees = ((-5, -12), (-7, -11), (-8, 10), (6, -7), (7, 11), (8, 10))
    else:
        trees = ((-10, -5), (-11, -7), (-5, -6), (11, 6), (7, 5), (10, 7))
    for i, (dx, dy) in enumerate(trees):
        tree(woods, x + dx, y + dy, 102 + 7 * i, i == 2)


def district(woods, x, y, layout, ring, vertical=False):
    footprints = [(-17, -17), (13, -17), (-17, 13), (13, 13)]
    for lot, (dx, dy) in zip(layout, footprints):
        lot(woods, x + dx, y + dy)
    if len(layout) == 3:
        footbridge(woods, x + 13, y + 13, vertical)
    for i, (dx, dy) in enumerate(ring):
        a = x + dx
        b = y + dy
        tree(woods, a, b, 104 + 9 * (i % 5), i % 4 == 2)
        if i % 3 == 0:
            tree(woods, a + 1, b + 2, 79, True)
        elif i % 3 == 1:
            woods.wall(a + 1, b + 1, 2, 1, "Stone", 24)


def grove():
    woods = Grove(1, "Polštářový háj", "Grove", "Grass", 256, 256)
    woods.bases(128, 4)
    woods.sites = [center(115, 123), center(137, 130)]
    north = [(-23, -8), (-25, 2), (-14, -5), (-4, -11), (-6, -21), (3, -23),
             (20, -8), (23, -9), (24, -23), (-23, 21), (-10, 26), (24, 26)]
    west = [(-26, -20), (-27, -16), (-25, -8), (-24, 20), (-13, -26), (-8, -25),
            (-2, -2), (-5, 1), (-5, 5), (3, -26), (20, -26), (26, -13)]
    south = [(-27, -24), (-12, -24), (-2, -25), (22, -9), (21, -6), (25, -1),
             (-15, 26), (-23, 24), (-19, 28), (-6, 19), (-10, 18), (-5, 24)]
    east = [(-26, 19), (-25, 23), (-9, 25), (-6, -5), (6, -27), (10, -26),
            (11, -5), (24, -7), (26, -21), (26, -12), (28, 1), (23, 1)]
    district(woods, 31, 31, [cottage, camp, tower, ruin], north)
    district(woods, 99, 34, [ruin, cottage, camp], south)
    district(woods, 158, 30, [ruin, ruin, camp, cottage], west)
    district(woods, 225, 33, [tower, camp, cottage, camp], east)
    district(woods, 33, 99, [ruin, tower, camp], east, True)
    district(woods, 95, 92, [cottage, camp, ruin, tower], south)
    district(woods, 163, 97, [camp, cottage, tower, ruin], west)
    district(woods, 225, 92, [camp, ruin, camp], north)
    district(woods, 29, 158, [cottage, cottage, camp, ruin], west)
    district(woods, 93, 162, [ruin, camp, ruin], north, True)
    district(woods, 163, 163, [cottage, ruin, cottage], east)
    district(woods, 227, 159, [camp, tower, cottage, camp], south)
    district(woods, 34, 224, [tower, camp, cottage], north)
    district(woods, 97, 227, [camp, cottage, tower, cottage], west)
    district(woods, 156, 222, [ruin, camp, cottage], south, True)
    district(woods, 223, 224, [ruin, tower, camp, cottage], east)
    woods.bridge(128, 127, material="Stone")
    woods.deck(125, 120, 6, 5, "Stone")
    woods.deck(125, 129, 6, 5, "Stone")
    woods.ramp(126, 111, "South", material="Stone")
    woods.ramp(126, 134, "North", material="Stone")
    for x, y in ((121, 119), (133, 119), (120, 134), (134, 135)):
        tree(woods, x, y, 181, True)
    for x, y in ((31, 64), (64, 127), (124, 66), (182, 63), (64, 184), (122, 193),
                 (194, 125), (229, 191), (64, 37), (126, 29), (192, 34), (175, 202)):
        woods.wall(x, y, 3, 2, "Stone", 37)
        woods.wall(x + 2, y - 2, 1, 2, "Stone", 25)
        tree(woods, x + 4, y - 1, 134)
        tree(woods, x - 3, y + 1, 90, True)
    return woods
