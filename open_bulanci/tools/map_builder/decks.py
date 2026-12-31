from builder import UNIT


class Walkway:
    def __init__(self, arena, index):
        self.arena = arena
        self.index = index
        low, high, slope, _ = arena.solids[index]
        self.left, self.top, self.base = low
        self.right, self.bottom, top = high
        self.z0 = self.base if slope == "East" else top
        self.z1 = self.base if slope == "West" else top
        self.width = self.right - self.left
        self.depth = self.bottom - self.top

    def point(self, x, y, z):
        elevation = self.z0 + (self.z1 - self.z0) * x / self.width
        return [self.left + x, self.top + y, round(elevation + z, 3)]

    def face(self, points, color, surface=10, replace=False):
        brush = dict(shape="quad", points=points, tint=color, solid=self.index)
        if surface != 10:
            brush.update(surface=surface, period=120)
        if replace:
            brush["replace"] = True
        self.arena.brushes.append(brush)

    def stripe(self, start, end, y, width, color, z=1, slope=0):
        self.face([self.point(start, y, z), self.point(end, y, z),
                   self.point(end + slope, y + width, z), self.point(start + slope, y + width, z)], color)

    def cover(self, paint, fascia, surface=10):
        w, d = self.width, self.depth
        upper = [self.point(0, 0, 0), self.point(w, 0, 0), self.point(w, d, 0), self.point(0, d, 0)]
        self.face(upper, paint, surface, replace=True)
        for start, end in zip(upper, upper[1:] + upper[:1]):
            if start[2] == end[2] == self.base:
                continue
            floor = [[p[0], p[1], self.base] for p in (start, end)]
            self.face([*floor, end, start], fascia)
        if self.base > 0:
            self.face([[x, y, self.base] for x, y, _ in reversed(upper)], fascia)

    def wire(self):
        self.cover([5, 6, 12], [4, 5, 11])
        w, d = self.width, self.depth
        tint = [219, 232, 255]
        for y in (0, d - 4):
            self.stripe(0, w, y, 4, tint)
        for x in (0, w - 4):
            self.stripe(x, x + 4, 0, d, tint)
        for x in range(UNIT * 2, w, UNIT * 2):
            self.stripe(x, x + 2, 4, d - 8, [136, 166, 203])

    def steel(self, disco):
        self.cover([66, 70, 88] if disco else [112, 122, 129], [28, 29, 34], 3)
        w, d = self.width, self.depth
        for y in (1, d - 11):
            self.stripe(1, w - 1, y, 10, [19, 20, 23])
            if disco:
                lights = [[243, 120, 157], [227, 143, 254], [128, 183, 254], [118, 236, 220]]
                for i, x in enumerate(range(3, w, UNIT)):
                    self.stripe(x, x + UNIT - 6, y + 2, 6, lights[i % len(lights)], z=2)
            else:
                for x in range(0, w - 10, UNIT // 2):
                    self.stripe(x, x + 8, y + 1, 8, [239, 167, 47], z=2, slope=6)

    def planks(self, moss):
        self.cover([106, 115, 77] if moss else [160, 131, 95], [67, 43, 26], 1)
        w, d = self.width, self.depth
        rope = [124, 99, 55] if moss else [184, 145, 86]
        for x in range(0, w, UNIT // 2):
            self.stripe(x, x + 2, 0, d, [56, 37, 22])
        for y in (6, d - 9):
            self.stripe(0, w, y, 4, rope, z=2)
            for x in range(UNIT // 2, w, UNIT * 2):
                start, end = self.point(x - 4, y - 2, -3), self.point(x + 4, y + 6, 12)
                self.arena.brushes.append(dict(shape="block", solid=self.index, lo=start,
                                               hi=end, edge=1.5, tint=[107, 73, 42]))
                self.arena.brushes.append(dict(shape="block", solid=self.index,
                                               lo=[start[0] - 2, start[1] + 2, end[2] - 1],
                                               hi=[end[0] + 2, end[1] - 2, end[2] + 2], edge=0.6, tint=rope))
