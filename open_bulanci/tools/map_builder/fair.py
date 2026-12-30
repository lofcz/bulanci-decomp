from builder import Arena, center


def arcade(market, x, y):
    market.deck(x, y, 15, 4, "Stone", 64)
    market.ramp(x - 6, y, "East", material="Stone", height=64)
    market.ramp(x + 15, y, "West", material="Stone", height=64)
    for pillar in (x, x + 7, x + 14):
        for row in (y, y + 3):
            market.wall(pillar, row, 1, 1, "Stone", 48)
    market.light(x + 7, y + 1, 103, 180, (255, 170, 124))
    market.loot.append(center(x + 5, y + 2, 64))


def shop(market, x, y, color):
    market.wall(x, y, 6, 1, "Stone")
    market.wall(x, y + 1, 1, 3, "Timber")
    market.wall(x + 5, y + 1, 1, 3, "Timber")
    market.solid(x, y, 6, 2, 108, "Canvas", 96)
    market.bedding(x + 1, y + 3, 2, 1)
    market.light(x + 3, y + 2, 66, 175, color)
    market.prop("Banner", x + 5, y + 3, 96, 79)


def fair():
    market = Arena(2, "Peřinový trh", "Fair", "Sand", 72, 56)
    market.bases(28)
    market.sites = [center(48, 10), center(45, 37)]
    market.bridge(36, 28, vertical=True, material="Stone")
    arcade(market, 15, 8)
    arcade(market, 42, 44)
    turquoise = 139, 236, 241
    apricot = 255, 186, 118
    for x, y, color in ((8, 14, apricot), (17, 16, turquoise), (44, 3, apricot),
                        (55, 10, turquoise), (60, 16, apricot), (48, 15, turquoise),
                        (14, 40, apricot), (23, 45, turquoise), (45, 30, turquoise),
                        (53, 37, apricot), (62, 33, turquoise), (28, 33, apricot)):
        shop(market, x, y, color)
    market.wall(6, 5, 1, 12, "Stone")
    market.wall(12, 21, 1, 10, "Stone")
    market.wall(15, 24, 5, 1, "Stone")
    market.wall(19, 25, 1, 6, "Stone")
    market.wall(11, 33, 5, 1, "Stone")
    market.bedding(15, 30)
    market.wall(22, 34, 1, 7, "Timber")
    market.wall(3, 38, 6, 1, "Stone")
    market.wall(9, 42, 1, 9, "Stone")
    market.wall(17, 48, 1, 5, "Timber")
    market.bedding(25, 38)
    market.wall(30, 39, 1, 7, "Stone")
    market.wall(24, 21, 5, 1, "Stone")
    market.wall(28, 16, 1, 5, "Stone")
    market.bedding(28, 27, 3, 2, 23)
    market.bedding(30, 12)
    market.wall(39, 5, 1, 11, "Stone")
    market.wall(40, 21, 5, 1, "Stone")
    market.wall(44, 14, 1, 7, "Stone")
    market.bedding(42, 9)
    market.bedding(50, 9)
    market.wall(51, 6, 6, 1, "Stone")
    market.wall(57, 18, 1, 8, "Stone")
    market.wall(60, 23, 1, 9, "Stone")
    market.wall(53, 27, 4, 1, "Stone")
    market.wall(49, 23, 1, 5, "Stone")
    market.wall(43, 25, 1, 8, "Stone")
    market.bedding(41, 35)
    market.bedding(47, 39)
    market.wall(53, 32, 6, 1, "Stone")
    market.wall(59, 38, 1, 4, "Timber")
    market.wall(65, 41, 1, 9, "Stone")
    market.wall(45, 51, 9, 1, "Stone")
    for x, y in ((6, 25), (65, 30), (11, 7), (35, 27), (42, 40), (54, 24),
                 (26, 31), (24, 13), (35, 46), (33, 19)):
        market.light(x, y, 69, 211, apricot)
    return market
