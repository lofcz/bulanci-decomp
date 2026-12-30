from builder import Arena, UNIT, center


AMBER = 255, 170, 80
VIOLET = 183, 142, 255
ICE = 126, 201, 255
ROSE = 255, 126, 107
GALLERY = 64
KEEP = 128


class Castle(Arena):
    supply_count = 48

    def __init__(self):
        super().__init__(3, "Peřinový hrad", "Castle", "Carpet", 96, 76)
        self.bases(38, 5)
        self.sites = [center(68, 14, KEEP), center(66, 61)]

    def tower(self, x, y, height=128, size=94):
        self.wall(x - 1, y - 1, 3, 3, "Stone", height)
        self.prop("Tower", x, y, height, size)

    def gate(self, x, y, span=5, vertical=False, color=AMBER, royal=False):
        def segment(at, length, base, top, material):
            if vertical:
                self.solid(x, y + at, 2, length, top, material, base)
            else:
                self.solid(x + at, y, length, 2, top, material, base)

        for pier in (-2, span):
            segment(pier, 2, 0, KEEP, "Brick")
        segment(0, span, GALLERY, 96, "Stone")
        middle = span // 2
        if royal:
            cx, cy = (x, y + middle) if vertical else (x + middle, y + 1)
            self.prop("Crown", cx, cy, 96, 57)
        if vertical:
            self.light(x + 2, y, 56, 205, color)
        else:
            self.light(x, y + 2, 56, 205, color)

    def redoubt(self, x, y, width, depth, base=0):
        top = base + 34
        self.solid(x, y, width, depth, top, "Canvas", base)
        self.prop("Pillow", x, y, top, 39)
        if width + depth > 3:
            self.prop("Pillow", x + width - 1, y + depth - 1, top, 37)

    def brazier(self, x, y, color=AMBER, base=0):
        self.solid(x, y, 1, 1, base + 29, "Steel", base)
        self.light(x, y, base + 58, 222, color)

    def gallery(self, x, y, width, depth, height, posts):
        self.deck(x, y, width, depth, "Carpet" if height == KEEP else "Timber", height)
        for px, py in posts:
            self.wall(px, py, 1, 1, "Stone", height - 16)

    def stair(self, x, y, direction, top, base=0):
        length = (top - base) * 3 // UNIT
        width, depth = (4, length) if direction in ("North", "South") else (length, 4)
        self.solid(x, y, width, depth, top, "Canvas", base, direction, accessible=True)


def outer_bailey(fort):
    fort.wall(6, 0, 90, 2, "Stone", 112)
    fort.wall(0, 6, 2, 68, "Stone", 112)
    fort.wall(94, 2, 2, 72, "Stone", 112)
    fort.wall(0, 74, 96, 2, "Stone", 112)
    for x, y in ((4, 4), (91, 4), (4, 71), (91, 71)):
        fort.tower(x, y, 160, 108)
    for x in (20, 38, 58, 78):
        fort.wall(x, 2, 3, 4, "Stone", 80)
        fort.wall(x - 4, 70, 3, 4, "Stone", 80)
        fort.brazier(x - 1, 4, AMBER)
        fort.brazier(x - 1, 71, VIOLET)
    for x in (2, 90):
        for y in (17, 55):
            fort.wall(x, y, 4, 3, "Stone", 80)
        for y in (30, 45):
            fort.wall(x, y, 4, 1, "Brick", 76)
    for gate, lamp, wall, cover, accent in (
        (11, 7, (15, 33), (12, 42), ICE), (80, 88, (79, 36), (82, 32), ROSE)
    ):
        fort.gate(gate, 28, color=accent)
        fort.gate(gate, 46, color=accent)
        fort.wall(*wall, 2, 7, "Stone", 112)
        fort.redoubt(*cover, 2, 2)
        fort.brazier(lamp, 32, accent)
        fort.brazier(lamp, 44, accent)
        fort.loot.append(center(lamp, 40))


def crossing(fort):
    posts = [(x, y) for x in (30, 37, 56, 65) for y in (36, 39)]
    fort.gallery(30, 36, 36, 4, GALLERY, posts)
    fort.stair(24, 36, "East", GALLERY)
    fort.stair(66, 36, "West", GALLERY)
    for x, y in ((33, 36), (40, 39), (49, 36), (60, 39)):
        fort.redoubt(x, y, 2, 1, GALLERY)
    for x in (31, 64):
        fort.brazier(x, 39, AMBER, GALLERY)
    fort.loot.extend((center(36, 37, GALLERY), center(58, 37, GALLERY)))

    posts = [(x, y) for x in (43, 46) for y in (18, 28, 34, 41, 48, 57)]
    fort.gallery(43, 18, 4, 40, KEEP, posts)
    fort.stair(43, 6, "South", KEEP)
    fort.stair(43, 58, "North", KEEP)
    fort.gallery(47, 23, 9, 4, KEEP, [(55, 23), (55, 26)])
    fort.stair(52, 27, "North", KEEP, GALLERY)
    fort.deck(52, 33, 4, 3, "Timber", GALLERY)
    fort.gallery(35, 46, 8, 4, KEEP, [(35, 46), (35, 49)])
    fort.stair(35, 40, "South", KEEP, GALLERY)
    for x, y in ((43, 23), (46, 31), (43, 42), (46, 50)):
        fort.redoubt(x, y, 1, 2, KEEP)
    fort.brazier(43, 34, VIOLET, KEEP)
    fort.brazier(46, 41, VIOLET, KEEP)
    fort.loot.extend((center(45, 37, KEEP), center(54, 25, KEEP), center(40, 47, KEEP)))


def courtyard(fort):
    crossing(fort)
    for x, y in ((29, 30), (37, 30), (59, 31), (68, 31),
                 (29, 46), (52, 45), (67, 45)):
        fort.tower(x, y, 112, 82)
    fort.gate(31, 24, 5, royal=True)
    fort.gate(61, 26, 5, color=ROSE, royal=True)
    fort.gate(29, 52, 5, color=VIOLET)
    fort.gate(60, 48, 5, color=ICE)
    fort.wall(31, 29, 5, 1, "Brick", 79)
    fort.wall(61, 30, 6, 1, "Brick", 79)
    fort.wall(20, 32, 5, 2, "Timber", 63)
    fort.wall(71, 42, 5, 2, "Timber", 63)
    for x, y in ((20, 42), (32, 33), (40, 25), (47, 28), (60, 41),
                 (49, 49), (56, 46), (39, 51), (72, 34), (24, 46)):
        fort.bedding(x, y, 2, 2)
    fort.gate(23, 24, vertical=True)
    fort.gate(73, 46, vertical=True, color=VIOLET)
    for x, y in ((24, 35), (41, 35), (48, 41), (71, 40), (36, 44)):
        fort.brazier(x, y, ICE)
    fort.loot.extend((center(27, 33), center(69, 43), center(44, 37), center(51, 30)))


def throne_room(fort):
    pillars = [(x, y) for x in (61, 65, 72, 76) for y in (8, 20)]
    pillars += [(x, y) for x in (61, 76) for y in (11, 16)]
    fort.gallery(61, 8, 16, 13, KEEP, pillars)
    fort.stair(49, 10, "East", KEEP)
    fort.stair(77, 12, "West", KEEP)
    fort.stair(72, 21, "North", KEEP)
    fort.gallery(47, 17, 14, 4, KEEP, [(52, 17), (52, 20), (58, 17), (58, 20)])
    fort.redoubt(54, 20, 2, 1, KEEP)
    fort.redoubt(62, 15, 2, 2, KEEP)
    fort.redoubt(72, 13, 2, 2, KEEP)
    fort.redoubt(66, 18, 3, 1, KEEP)
    fort.solid(66, 8, 5, 2, 196, "Timber", KEEP)
    fort.prop("Crown", 68, 9, 196, 74)
    for x in (62, 75):
        fort.brazier(x, 9, AMBER, KEEP)
        fort.brazier(x, 19, ROSE, KEEP)
        fort.light(x + (1 if x == 62 else -1), 13, 60, 173, VIOLET)
    fort.brazier(53, 18, AMBER, KEEP)
    fort.brazier(57, 8, ROSE)
    fort.wall(65, 11, 1, 6, "Brick", 112)
    fort.redoubt(71, 14, 2, 2)
    fort.wall(67, 19, 3, 2, "Timber", 61)
    fort.loot.extend((center(68, 11, KEEP), center(74, 17, KEEP), center(68, 14)))


def watch_road(fort):
    fort.tower(16, 12, 144)
    fort.tower(37, 14, 144)
    fort.tower(55, 5, 144)
    fort.tower(81, 8, 144)
    fort.wall(18, 11, 9, 2, "Brick", 94)
    fort.wall(27, 11, 1, 8, "Brick", 94)
    fort.gate(30, 14, 4, royal=True)
    fort.redoubt(13, 8, 3, 2)
    fort.redoubt(25, 16, 2, 2)
    fort.redoubt(38, 8, 2, 2)
    fort.brazier(12, 11, AMBER)
    fort.brazier(31, 11, AMBER)
    fort.brazier(41, 16, ROSE)
    fort.gallery(9, 18, 12, 4, GALLERY, [(x, y) for x in (9, 20) for y in (18, 21)])
    fort.stair(11, 22, "North", GALLERY)
    fort.stair(21, 18, "West", GALLERY)
    fort.stair(9, 12, "South", GALLERY)
    fort.brazier(15, 18, ICE, GALLERY)
    fort.redoubt(17, 20, 2, 1, GALLERY)
    fort.wall(17, 23, 2, 5, "Timber", 67)
    fort.wall(24, 4, 5, 1, "Brick", 72)
    fort.wall(37, 18, 2, 4, "Brick", 81)
    fort.bedding(32, 19)
    fort.wall(49, 4, 4, 1, "Timber", 49)
    fort.wall(81, 19, 6, 2, "Stone", 103)
    fort.wall(80, 19, 1, 6, "Stone", 103)
    fort.gate(84, 25, 5, color=ROSE)
    fort.bedding(87, 22)
    fort.brazier(84, 18, ROSE)
    fort.brazier(77, 24, ICE)
    fort.brazier(67, 6, AMBER)
    fort.loot.extend((center(13, 19, GALLERY), center(18, 8), center(39, 15), center(85, 23)))


def undercroft(fort):
    posts = [(x, y) for x in (55, 60, 70, 75) for y in (53, 56)]
    fort.gallery(55, 53, 21, 4, GALLERY, posts)
    fort.stair(49, 53, "East", GALLERY)
    fort.stair(76, 53, "West", GALLERY)
    fort.gallery(57, 57, 4, 7, GALLERY, [(57, 63), (60, 63)])
    fort.stair(57, 64, "North", GALLERY)
    fort.redoubt(61, 53, 2, 1, GALLERY)
    fort.redoubt(71, 56, 2, 1, GALLERY)
    fort.brazier(58, 56, VIOLET, GALLERY)
    fort.brazier(74, 53, VIOLET, GALLERY)
    fort.redoubt(62, 59, 1, 3)
    fort.redoubt(69, 62, 2, 2)
    fort.wall(70, 57, 1, 3, "Stone", 78)
    fort.tower(74, 64, 144)
    fort.gate(63, 66, 7, color=VIOLET, royal=True)
    fort.gate(77, 60, 5, True, ICE)
    fort.brazier(64, 58, ICE)
    fort.brazier(68, 65, VIOLET)
    fort.light(59, 61, 35, 156, ICE)
    fort.loot.extend((center(74, 55, GALLERY), center(59, 62, GALLERY), center(64, 64)))


def sewing_quarters(fort):
    fort.tower(12, 56)
    fort.tower(23, 64)
    fort.tower(35, 68)
    fort.tower(49, 65)
    fort.tower(86, 56)
    fort.wall(7, 61, 12, 1, "Brick", 78)
    fort.wall(7, 62, 1, 5, "Brick", 78)
    fort.bedding(12, 63, 3, 2)
    fort.redoubt(18, 53, 3, 1)
    fort.wall(19, 48, 5, 2, "Timber", 60)
    fort.gate(20, 57, 5, vertical=True, color=ICE)
    fort.gate(28, 63, 5, color=VIOLET)
    fort.wall(27, 58, 2, 5, "Brick", 91)
    fort.wall(34, 59, 5, 1, "Brick", 91)
    fort.bedding(35, 60, 2, 1)
    fort.bedding(38, 65)
    fort.redoubt(31, 69, 2, 1)
    fort.wall(50, 59, 3, 2, "Timber", 60)
    fort.wall(52, 67, 2, 5, "Brick", 80)
    fort.wall(82, 61, 5, 1, "Brick", 120)
    fort.wall(86, 62, 1, 6, "Brick", 120)
    fort.wall(79, 68, 4, 1, "Timber", 83)
    fort.bedding(83, 63)
    fort.bedding(82, 49)
    fort.redoubt(11, 68, 2, 2)
    for x, y in ((14, 50), (16, 64), (28, 68), (42, 55), (48, 67), (81, 64), (86, 50)):
        fort.brazier(x, y, VIOLET)
    for x, y in ((10, 52), (16, 56), (18, 58), (30, 61), (39, 61),
                 (40, 64), (49, 60), (54, 65), (85, 59), (80, 67)):
        fort.spool(x, y, tall=True)
    fort.loot.extend((center(10, 58), center(14, 67), center(33, 56), center(40, 68), center(83, 66)))


def castle():
    fort = Castle()
    outer_bailey(fort)
    courtyard(fort)
    throne_room(fort)
    watch_road(fort)
    undercroft(fort)
    sewing_quarters(fort)
    return fort
