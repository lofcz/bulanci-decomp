from builder import Arena, center


def winding_room(hall, x, y):
    hall.wall(x + 2, y, 7, 1)
    hall.wall(x, y + 3, 1, 5)
    hall.wall(x, y + 8, 6, 1)
    hall.wall(x + 10, y + 1, 1, 4)
    hall.wall(x + 9, y + 8, 2, 1)
    hall.spool(x + 3, y + 4)
    hall.spool(x + 4, y + 4, True)
    hall.spool(x + 7, y + 6)
    hall.light(x + 6, y + 3)


def loading_bay(hall, x, y):
    hall.wall(x, y, 1, 5, "Steel")
    hall.wall(x, y + 8, 1, 3, "Steel")
    hall.wall(x + 1, y + 10, 4, 1)
    hall.wall(x + 8, y + 10, 3, 1)
    hall.wall(x + 10, y + 4, 1, 6)
    hall.wall(x + 4, y, 4, 1)
    hall.bedding(x + 2, y + 3, 2, 3)
    hall.wall(x + 7, y + 7, 2, 2, "Timber", 53)
    hall.prop("Spool", x + 7, y + 7, 53, 45)
    hall.light(x + 6, y + 4, 66, 207, (149, 213, 255))


def mill():
    hall = Arena(0, "Sklad snů", "Mill", "Tile", 64, 48)
    hall.bases(24)
    hall.sites = [center(43, 9), center(41, 38)]
    winding_room(hall, 6, 4)
    winding_room(hall, 10, 35)
    loading_bay(hall, 38, 4)
    loading_bay(hall, 36, 32)
    hall.bridge(32, 24, material="Steel")
    hall.deck(29, 16, 6, 6, "Steel")
    hall.deck(29, 26, 6, 4, "Steel")
    hall.ramp(30, 7, "South", material="Steel")
    hall.ramp(30, 30, "North", material="Steel")
    for x in (29, 34):
        for y in (16, 29):
            hall.wall(x, y, 1, 1, "Steel", 80)
            hall.light(x, y, 129, 186, (170, 226, 255))
    for x in (10, 52):
        hall.wall(x, 15, 2, 6)
        hall.wall(x, 28, 2, 5)
        hall.wall(x, 23, 1, 2, "Timber", 49)
        hall.bedding(x - 2, 17)
        hall.bedding(x + 2, 30)
        hall.light(x + 1, 26)
    hall.wall(15, 19, 1, 9)
    hall.wall(48, 21, 1, 8)
    hall.spool(17, 20, True)
    hall.spool(46, 28, True)
    hall.wall(18, 14, 8, 1)
    hall.wall(22, 8, 2, 4, "Timber", 58)
    hall.wall(23, 15, 1, 4)
    hall.wall(20, 2, 7, 1)
    hall.spool(26, 10)
    hall.wall(40, 17, 6, 1)
    hall.bedding(44, 18)
    hall.wall(52, 4, 1, 9)
    hall.wall(56, 9, 5, 1)
    hall.bedding(57, 14, 2, 2)
    hall.wall(4, 30, 1, 10)
    hall.spool(6, 38)
    hall.wall(17, 31, 8, 1)
    hall.wall(25, 30, 1, 6)
    hall.wall(23, 38, 1, 6)
    hall.bedding(26, 38)
    hall.wall(52, 37, 7, 1)
    hall.wall(50, 37, 1, 8)
    hall.wall(54, 41, 2, 3, "Steel", 64)
    hall.bedding(58, 31)
    hall.spool(27, 44, True)
    hall.spool(35, 44)
    for x, y in ((4, 22), (59, 22), (20, 11), (29, 24), (35, 24), (17, 29),
                 (25, 41), (32, 5), (53, 35), (57, 11), (37, 19), (40, 29)):
        hall.light(x, y)
    return hall
