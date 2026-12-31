from math import cos, sin, tau
from random import Random

from builder import Arena, UNIT, center


BRASS = (255, 188, 94)
PORCELAIN = (242, 219, 180)
INDIGO = (51, 53, 93)
CELADON = (70, 162, 162)
SANGUINE = (180, 62, 67)
SKY = (123, 225, 246)
ROSE = (255, 147, 115)
HONEY = (255, 211, 135)
CATWALK = 64
PENTHOUSE = 128


class Rooftops(Arena):
    supply_count = 36

    def __init__(self):
        super().__init__(10, "Prádelna nad městem", "Sundown", "Tile", 108, 84)
        self.slug = "rooftops"
        self.sites = [center(77, 16, PENTHOUSE), center(76, 67)]
        self.brushes.append(dict(shape="ground", surface=2, period=192, tint=(161, 197, 200)))

    def block(self, lo, hi, tint, edge=1, **options):
        self.brushes.append(dict(shape="block", lo=lo, hi=hi, tint=tint, edge=edge, **options))

    def face(self, points, tint, **options):
        self.brushes.append(dict(shape="quad", points=points, tint=tint, **options))

    def model(self, name, origin, size=(1, 1, 1), **options):
        self.scenery.append(dict(mesh=name, origin=origin, size=size, **options))

    def edge(self):
        for x, y, w, d in ((0, 0, 108, 1), (0, 83, 108, 1), (0, 1, 1, 82), (107, 1, 1, 82)):
            ledge = self.wall(x, y, w, d, "Brick", 44)
            left, top = x * UNIT, y * UNIT
            right, bottom = (x + w) * UNIT, (y + d) * UNIT
            self.block([left, top, 0], [right, bottom, 39], (232, 199, 144),
                       surface=0, period=132, replace=True, solid=ledge)
            self.block([left - 2, top - 2, 39], [right + 2, bottom + 2, 44],
                       PORCELAIN, solid=ledge, edge=2)
        city = Random(727)
        for side in range(4):
            for setback in (0, 256, 512):
                cursor = -850
                while cursor < max(self.width, self.height) * UNIT + 850:
                    width = city.randrange(88, 229)
                    roof = city.randrange(-305, -38) - setback // 6
                    far = (self.height if side == 1 else self.width) * UNIT + setback + 30
                    start = far if side % 2 else -setback - 244
                    x, y = (cursor, start) if side < 2 else (start, cursor)
                    w, d = (width, 205) if side < 2 else (205, width)
                    col = city.choice(((83, 91, 124), (87, 67, 93), (45, 70, 99), (74, 62, 95)))
                    self.block([x, y, -725], [x + w, y + d, roof], col, edge=3)
                    self.block([x - 3, y - 3, roof - 10], [x + w + 3, y + d + 3, roof + 2],
                               (102, 98, 137), edge=2)
                    if city.randrange(2):
                        self.block([x + 29, y + 23, roof + 2], [x + 55, y + 42, roof + 37], col)
                    for row in range(2):
                        z = roof - 57 - 61 * row
                        for win in range(22, width - 18, 38):
                            if city.randrange(3):
                                continue
                            near = start - 1 if side % 2 else start + 205
                            sx, sy = (x + win, near) if side < 2 else (near, y + win)
                            ex, ey = (sx + 17, sy + 1) if side < 2 else (sx + 1, sy + 17)
                            self.block([sx, sy, z], [ex, ey, z + 24],
                                       city.choice((HONEY, ROSE, SKY)), edge=0, surface=23)
                    cursor += width + city.randrange(4, 26)

    def house(self, x, y, w, d, trim=CELADON, height=96, base=0):
        top = base + height
        wall = self.solid(x, y, w, d, top, "Brick", base)
        left, front = x * UNIT, (y + d) * UNIT
        right, back = (x + w) * UNIT, y * UNIT
        self.block([left, back, base], [right, front, top - 4], (255, 213, 171),
                   2, solid=wall, replace=True, surface=0, period=132)
        self.block([left - 2, back - 2, top - 12], [right + 2, front + 2, top - 3],
                   PORCELAIN, 1, solid=wall)
        rim = [left - 4, back - 4, top - 5]
        self.block(rim, [right + 4, front + 4, top - 1], trim, 2, solid=wall)
        slate = (x + y + d) % 4
        if slate == 0:
            finish, color = 20, (254, 193, 148)
        elif slate == 1:
            finish, color = 20, (170, 212, 204)
        elif slate == 2:
            finish, color = 3, (163, 209, 195)
        else:
            finish, color = 3, (232, 191, 157)
        self.block([left, back, top - 1], [right, front, top], color,
                   0, solid=wall, surface=finish, period=128)
        if height > 64:
            self.block([left + 6, front, base], [left + 12, front + 7, top - 4],
                       (116, 87, 67), 2, solid=wall)
            self.block([left + 4, front, top - 25], [left + 14, front + 8, top - 22],
                       BRASS, 0.6, solid=wall)
        if height != PENTHOUSE - 16 and (d > 5 or w > 6):
            if slate in (0, 3):
                self.model("ivy", [right - 25, front, top - 57], [79, 56, 58], solid=wall)
            else:
                self.model("steam", [right - 25, back + d * 16, top], [d * 26, 34, 15],
                           yaw=tau / 4, solid=wall)
        if w >= 5 and height > 80 and height != PENTHOUSE - 16:
            if w > 6 and w >= d and x % 2:
                self.skylight(x + w * 0.5 - 1, y + d * 0.5 - 1, top)
            else:
                self.part(x + w - 2, y + d - 2, 1, 1, 37,
                          "Tile", "flowerpot", "planter", base=top)
        if d >= 8 and w >= 3:
            center_y = (back + front) / 2
            for edge, angle in [(left, tau / 4), (right, -tau / 4)]:
                self.model("clock" if x <= self.width // 2 else "fan", [edge, center_y, base + 14],
                           [61, 29, 61], yaw=angle, solid=wall)
        for pane, x_win in enumerate(range(left + 30, right - 27, 70)):
            if w >= 3 and pane % 3 == slate % 3:
                self.model("shutters", [x_win, front, top - 69],
                           [55, 24, 48], tint=trim, solid=wall)
                continue
            self.block([x_win - 19, front, top - 69], [x_win + 19, front + 2, top - 26],
                       INDIGO, solid=wall)
            self.block([x_win - 16, front + 2, top - 66], [x_win + 16, front + 3, top - 29],
                       HONEY, solid=wall, surface=23 if (pane + x) % 3 else 7)
            self.block([x_win - 2, front + 3, top - 67], [x_win + 2, front + 4, top - 28],
                       trim, solid=wall)
            self.block([x_win - 25, front, top - 72], [x_win + 25, front + 5, top - 68],
                       PORCELAIN, solid=wall)
        if height != PENTHOUSE - 16 and height >= 80 and w > 2 and d > 2:
            self.chimney(x + 0.6, y + 0.6, top)
        return wall

    def tower(self, x, y, z=0):
        tank = self.solid(x, y, 4, 4, z + 170, "Timber", z + 54)
        cx, cy = (x + 2) * UNIT, (y + 2) * UNIT
        self.model("rooftops/water_tower", [cx, cy, z], solid=tank, replace=True,
                   canopy=114, canopy_z=56)
        for dx in (0, 3):
            for dy in (0, 3):
                leg = self.solid(x + dx, y + dy, 1, 1, z + 54, "Steel", z)
                self.brushes.append(dict(shape="clip", replace=True, solid=leg))

    def line(self, x, y, z=0):
        cloth = self.part(x + 0.1, y + 0.25, 5.8, 0.5, 42, "Canvas", "washing line", base=z + 42)
        self.parts[cloth]["anchored"] = True
        self.model("rooftops/linen", [(x + 3) * UNIT, y * UNIT + 16, z], part=cloth, canopy=48, canopy_z=36)

    def washer(self, x, y, z=0, load=False):
        self.part(x, y, 44 / UNIT, 40 / UNIT, 50, "Steel", "washing machine", "rooftops/washer", base=z)
        if load:
            self.part(x + 0.18, y + 0.16, 1, 0.86, 20, "Canvas", "feather cushion", "pillow", base=z + 50)

    def chimney(self, x, y, z=0):
        self.part(x, y, 46 / UNIT, 38 / UNIT, 46, "Brick", "ceramic flues", "rooftops/chimney", base=z)

    def skylight(self, x, y, z=0):
        self.part(x, y, 3, 60 / UNIT, 33, "Glass", "skylight", "rooftops/skylight", base=z)

    def stack(self, x, y, z=0):
        for slot in (x, x + 1):
            self.part(slot, y, 1, 1, 32, "Timber", "shipping crate", "crate", base=z)
        self.part(x + 0.5, y, 1, 1, 32, "Timber", "upper crate", "crate", base=z + 32)
        self.part(x + 0.5, y, 1, 1, 17, "Canvas", "feather cushion", "pillow", base=z + 64)

    def lamp(self, x, y, color=HONEY, z=0):
        self.solid(x, y, 1, 1, z + 29, "Steel", z)
        self.light(x, y, z + 64, 234, color)

    def courtyards(self):
        self.bases(42, 5)
        for side, trim, color in [(0, CELADON, SKY), (1, SANGUINE, ROSE)]:
            def column(x, span=1):
                return self.width - x - span if side else x

            self.model("banner", center(column(5), 40, 63), [84] * 3, tint=trim, banner=True,
                       yaw=-0.48 if side else 0.48, canopy=84, contact=3)
            self.house(column(14, 3), 38, 3, 9, trim)
            self.house(column(1, 12), 28, 12, 4, trim)
            self.house(column(1, 12), 52, 12, 4, trim)
            self.house(column(19, 6), 49, 6, 8, trim, 121)
            self.house(column(19, 6), 26, 6, 9, trim, 121)
            self.line(column(5, 6), 33)
            self.skylight(column(4, 3), 48)
            self.lamp(column(11), 38, color)
            self.lamp(column(11), 46, color)
            self.washer(column(3, 2), 36, load=True)
            self.washer(column(3, 2), 37.5)
            self.stack(column(16, 2), 30)
            self.chimney(column(22, 2), 40)
            self.chimney(column(22, 2), 42.5)
            self.house(column(3, 6), 11, 6, 11, trim)
            self.house(column(3, 6), 61, 6, 12, trim)
            self.house(column(1, 13), 1, 13, 5, trim, 119)
            self.house(column(1, 13), 78, 13, 5, trim, 119)
            self.lamp(column(11), 24, color)
            self.lamp(column(11), 63, color)

    def crossing(self):
        self.deck(50, 29, 6, 26, "Steel", CATWALK)
        self.ramp(50, 23, "South", 6, "Steel", CATWALK)
        self.ramp(50, 55, "North", 6, "Steel", CATWALK)
        self.deck(40, 35, 28, 5, "Timber", PENTHOUSE)
        self.ramp(28, 35, "East", 5, "Timber", PENTHOUSE)
        self.ramp(68, 35, "West", 5, "Timber", PENTHOUSE)
        for x in (40, 66):
            for y in (35, 39):
                self.wall(x, y, 2, 1, "Brick", PENTHOUSE - 16)
        for x in (50, 55):
            for y in (29, 54):
                self.wall(x, y, 1, 1, "Steel", CATWALK - 16)
        self.house(26, 42, 8, 3, SANGUINE, 69)
        self.house(74, 42, 8, 3, CELADON, 69)
        self.house(38, 48, 9, 6, CELADON, 106)
        self.house(59, 48, 9, 6, SANGUINE, 106)
        self.house(27, 21, 10, 10, SANGUINE, 144)
        self.house(42, 26, 5, 6, CELADON, 78)
        self.house(60, 25, 6, 6, SANGUINE, 88)
        self.tower(43, 40)
        self.tower(60, 40)
        self.line(43, 35, PENTHOUSE)
        self.line(60, 39, PENTHOUSE)
        self.stack(47, 39, PENTHOUSE)
        self.washer(57, 35, PENTHOUSE, load=True)
        self.loot.extend([center(53, 37, PENTHOUSE), center(53, 46, CATWALK)])
        self.lamp(44, 37, SKY)
        self.lamp(62, 37, ROSE)
        self.lamp(51, 30, SKY, CATWALK)
        self.lamp(54, 53, ROSE, CATWALK)
        self.lamp(40, 35, HONEY, PENTHOUSE)
        self.lamp(67, 39, HONEY, PENTHOUSE)
        self.wall(48, 44, 2, 3, "Timber", 32)
        self.wall(56, 31, 2, 3, "Timber", 32)
        self.stack(35, 44)
        self.washer(71, 44, load=True)
        self.washer(71, 42)
        self.skylight(35, 32)
        self.skylight(68, 32)

    def air_dry(self):
        self.house(16, 5, 6, 14)
        self.house(26, 1, 13, 6, SANGUINE, 108)
        self.house(31, 11, 6, 4)
        self.house(43, 6, 5, 14, SANGUINE, 118)
        self.house(54, 1, 10, 7)
        self.deck(70, 10, 16, 12, "Timber", PENTHOUSE)
        self.ramp(58, 14, "East", 5, "Timber", PENTHOUSE)
        self.ramp(86, 14, "West", 5, "Steel", PENTHOUSE)
        self.ramp(75, 22, "North", 5, "Steel", PENTHOUSE)
        self.house(65, 1, 21, 5, CELADON, 162)
        self.house(89, 4, 5, 6, SANGUINE)
        self.house(67, 20, 6, 6, CELADON, PENTHOUSE - 16)
        self.house(82, 20, 4, 5, SANGUINE, PENTHOUSE - 16)
        for x in (70, 84):
            self.house(x, 10, 2, 3, SANGUINE, PENTHOUSE - 16)
        self.tower(81, 10, PENTHOUSE)
        self.chimney(71, 19.5, PENTHOUSE)
        self.chimney(73, 19.5, PENTHOUSE)
        self.washer(73, 13, PENTHOUSE, load=True)
        self.washer(73, 11.6, PENTHOUSE)
        self.skylight(80, 19, PENTHOUSE)
        self.line(73, 10, PENTHOUSE)
        self.stack(84, 16, PENTHOUSE)
        self.lamp(78, 13, SKY, PENTHOUSE)
        self.lamp(71, 16, HONEY, PENTHOUSE)
        self.lamp(84, 20, ROSE, PENTHOUSE)
        self.lamp(80, 14)
        self.lamp(72, 17)
        self.lamp(26, 10)
        self.lamp(40, 19)
        self.lamp(52, 16)
        self.lamp(69, 8)
        self.lamp(96, 22)
        self.skylight(24, 17)
        self.line(35, 18)
        self.washer(28, 8)
        self.washer(28, 9.5, load=True)
        self.tower(52, 9)
        self.stack(55, 20)
        self.stack(89, 21)

    def laundry(self):
        self.house(16, 63, 5, 14, SANGUINE)
        self.house(26, 76, 15, 7)
        self.house(28, 54, 6, 12, CELADON, 139)
        self.house(34, 63, 10, 4, CELADON)
        self.house(42, 59, 5, 4, CELADON, 149)
        self.house(49, 69, 6, 14, SANGUINE)
        self.house(58, 65, 6, 5, CELADON, 80)
        self.house(62, 78, 12, 5)
        self.house(82, 72, 8, 11, SANGUINE, 122)
        self.house(86, 61, 6, 7)
        self.deck(67, 57, 16, 6, "Steel", CATWALK)
        self.ramp(61, 57, "East", 5, "Steel", CATWALK)
        self.ramp(83, 57, "West", 4, "Steel", CATWALK)
        self.deck(67, 63, 4, 8, "Steel", CATWALK)
        self.ramp(67, 71, "North", 4, "Steel", CATWALK)
        for x in (67, 70):
            for y in (62, 70):
                self.wall(x, y, 1, 1, "Brick", CATWALK - 16)
        self.wall(82, 57, 1, 2, "Steel", CATWALK - 16)
        self.wall(82, 61, 1, 2, "Steel", CATWALK - 16)
        self.wall(74, 63, 2, 1, "Timber", 32)
        self.wall(65, 66, 2, 3, "Timber", 32)
        self.tower(81, 64)
        self.tower(38, 70)
        self.line(73, 57, CATWALK)
        self.line(72, 72)
        self.washer(75, 58, CATWALK, load=True)
        self.washer(76.5, 58, CATWALK)
        self.washer(71.5, 65)
        self.washer(71.5, 66.5, load=True)
        self.washer(58, 71)
        self.washer(24, 60, load=True)
        self.chimney(67, 59, CATWALK)
        self.chimney(69, 59, CATWALK)
        self.skylight(56, 61)
        self.skylight(44, 71)
        self.stack(30, 70)
        self.stack(46, 63)
        self.stack(79, 69)
        self.stack(80, 60, CATWALK)
        self.lamp(24, 69)
        self.lamp(36, 57)
        self.lamp(46, 76)
        self.lamp(56, 66)
        self.lamp(94, 72)
        self.lamp(69, 67, SKY, CATWALK)
        self.lamp(80, 58, ROSE, CATWALK)
        self.lamp(79, 64, HONEY)
        self.lamp(65, 63, ROSE)
        self.lamp(74, 71, ROSE)

    def symbols(self):
        for (x, y, z), color in zip(self.sites, (BRASS, SKY)):
            def ring(angle, r):
                return [round(x + r * cos(angle), 2), round(y + r * sin(angle), 2), z + 0.6]

            for wedge in range(32):
                start, stop = wedge * tau / 32, (wedge + 0.84) * tau / 32
                self.face([ring(start, 78), ring(start, 84), ring(stop, 84), ring(stop, 78)], color)
        for cx in (16, 92):
            for cy, sign, color in [(35, -1, BRASS), (49, 1, SKY)]:
                x, y = cx * UNIT, cy * UNIT
                for shift in (0, 20):
                    for direction in (-1, 1):
                        a, b = y + shift * sign, y + (shift + 14) * sign
                        points = [[x, b, 0.4], [x + 25 * direction, a, 0.4],
                                  [x + 25 * direction, a - 7 * sign, 0.4], [x, b - 7 * sign, 0.4]]
                        self.face(points if sign * direction < 0 else points[::-1], color)

    def source(self):
        data = super().source()
        data["short_name"] = "Rooftops"
        data["preview"] = dict(center=[2480, 510, 138], yaw=-22, pitch=39, zoom=0.83, orbit=2.58)
        data["zones"] = []

        def area(name, x, y, w, d, base=0, top=512):
            data["zones"].append(dict(name=name, min=[x * UNIT, y * UNIT, base],
                                      max=[(x + w) * UNIT, (y + d) * UNIT, top]))

        area("Blue Yard", 0, 29, 19, 26)
        area("Red Yard", 89, 29, 19, 26)
        area("A Air Dry", 70, 10, 16, 12, 104)
        area("Below A", 70, 10, 16, 12, 0, 104)
        area("A South", 74, 22, 7, 12)
        area("A West", 58, 13, 12, 7)
        area("A East", 86, 13, 12, 7)
        area("B Laundry", 71, 63, 16, 10)
        area("B Balcony", 67, 57, 16, 6, 48)
        area("B Ledge", 67, 63, 4, 8, 48)
        area("High Bridge", 40, 35, 28, 5, 107)
        area("Catwalk", 50, 29, 6, 26, 48, 107)
        area("Underpass", 50, 29, 6, 26, 0, 48)
        area("West Tank", 41, 38, 7, 9, 0, 105)
        area("East Tank", 58, 39, 8, 8, 0, 105)
        area("West Ramp", 28, 35, 12, 5)
        area("East Ramp", 68, 35, 12, 5)
        area("West Mid", 0, 29, 48, 26)
        area("East Mid", 58, 29, 50, 26)
        area("Mid", 48, 29, 10, 26)
        for x, name in [(0, "Northwest"), (36, "North"), (72, "Northeast")]:
            area(name, x, 0, 36, 29)
            area(name.replace("North", "South"), x, 55, 36, 29)
        return data


def rooftops():
    arena = Rooftops()
    arena.edge()
    arena.courtyards()
    arena.crossing()
    arena.air_dry()
    arena.laundry()
    arena.symbols()
    return arena
