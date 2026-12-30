from pathlib import Path

import numpy as np
from PIL import Image


SIDE = 256
ROWS = 4
COLUMNS = 5
Y, X = np.indices((SIDE, SIDE)) + 0.5
TAU = np.pi * 2


def cloud(rng, size_x, size_y=None):
    k = np.fft.fftfreq(SIDE)
    radius = np.outer(np.ones(SIDE), (k * size_x) ** 2)
    radius += ((k * (size_y or size_x)) ** 2)[:, None]
    field = np.fft.fft2(rng.standard_normal(X.shape)) * np.exp(-radius)
    field = np.fft.ifft2(field).real
    return (field - field.mean()) / field.std()


def color(base, gain):
    return np.asarray(base) * gain[..., None]


def blend(a, b, weight):
    return a + (b - a) * np.clip(weight[..., None], 0, 1)


def edge(t, width):
    return np.abs((t % width) - width * 0.5)


def masonry(rng, width, height, face, joint, irregularity, stagger):
    x = X + irregularity * cloud(rng, 28)
    y = Y + irregularity * cloud(rng, 28)
    row = np.floor(y / height).astype(int)
    x += width * (row % 2) / 2 * stagger
    block = rng.normal(1, 0.076, (SIDE // height, SIDE // width))
    gain = block[row % len(block), np.floor(x / width).astype(int) % block.shape[1]]
    margin = np.minimum(width / 2 - edge(x, width), height / 2 - edge(y, height))
    bevel = np.clip((margin - 0.8) / 2.5, 0, 1)
    pits = cloud(rng, 6)
    grit = cloud(rng, 0.8)
    albedo = color(face, gain + pits * 0.035 + grit * 0.03 + cloud(rng, 34) * 0.025)
    mortar = color(joint, 1 + 0.06 * grit)
    return blend(mortar, albedo, (margin - 0.8) * 1.6), bevel * 1.9 + 0.10 * pits + 0.04 * grit


def timber(rng):
    grain = cloud(rng, 82, 5)
    y = Y + grain * 1.2 + 1.8 * np.cos(TAU * X / SIDE)
    rings = np.cos(TAU * y / 12 + 0.9 * cloud(rng, 75, 12))
    warp = (1 - rings) ** 3 / 8
    board = np.floor(Y / 64).astype(int)
    x = X + np.array([4, 195, 59, 140])[board]
    seam = np.minimum(32 - edge(Y, 64), 128 - edge(x, 256))
    bevel = np.clip((seam - 0.25) / 2, 0, 1)
    gain = np.array([1.13, 0.96, 1.05, 0.93])[board] + grain * 0.045
    albedo = color([158, 109, 67], gain + 0.035 * cloud(rng, 34, 1.2) - warp * 0.13)
    nail = np.hypot(edge(x, 256) - 117, edge(Y, 64) - 22)
    metal = color([96, 84, 74], 1 - 0.13 * nail)
    albedo = blend(albedo, metal, 3.2 - nail)
    heights = 2 * bevel - 0.28 * warp + np.clip(2.6 - nail, 0, 1)
    return color([1, 1, 1], 0.35 + bevel * 0.65) * albedo, heights


def steel(rng):
    seam = np.maximum(edge(X, 128), edge(Y, 128))
    bevel = np.clip((63.5 - seam) * 0.55, 0, 1)
    grain = 0.028 * cloud(rng, 78, 1)
    albedo = color([145, 153, 163], 0.38 + 0.62 * bevel + grain)
    r = np.hypot(edge(X, 128) - 52, edge(Y, 128) - 52)
    ring = np.clip(5.3 - r, 0, 1)
    cap = np.clip(1 - (r / 4) ** 2, 0, 1)
    return blend(albedo, color([72, 81, 87], 1 + cap), ring), 1.4 * bevel + 2.3 * cap - ring * 0.33


def cloth(rng, felt):
    x = np.cos(TAU * (X + cloud(rng, 30) * 0.18) / 4)
    y = np.cos(TAU * (Y + cloud(rng, 30) * 0.18) / 4)
    weave = x * y * 0.07 + (x + y) * 0.05
    fiber = cloud(rng, 1.6)
    if felt:
        stripe = np.cos(TAU * X / 32) + np.cos(TAU * Y / 32)
        return color([152, 49, 42], 1 + stripe * 0.04 + fiber * 0.1), weave * 0.34 + fiber * 0.12
    return color([222, 203, 167], 1 + weave * 0.5 + 0.032 * fiber), weave + fiber * 0.05


def grass(rng):
    fine = cloud(rng, 1.6, 3.8)
    rough = cloud(rng, 13)
    shade = cloud(rng, 54)
    gain = rough * 0.11 + shade * 0.12 + fine * 0.19
    green = color([20, 107, 12], 1 + gain)
    grassland = blend(green, [124, 166, 29], (fine + rough * 0.6 - 1.75) * 0.33)
    return grassland, fine * 0.22 + rough * 0.32


def mushroom_cap(rng, red, spots):
    ripple = cloud(rng, 9)
    bloom = cloud(rng, 55)
    wax = cloud(rng, 2.8)
    radius = np.hypot(X - SIDE / 2, Y - SIDE / 2) / (SIDE / 2)
    stain = np.clip(bloom * 0.42 + 0.26, 0, 1)
    edge_shade = np.clip((radius - 0.56) * 2.4, 0, 1)
    ground = blend(np.array(red), [255, 68, 13], stain * 0.65)
    ground = blend(ground, [97, 8, 8], edge_shade ** 2)
    ground *= color([1, 1, 1], 1 + ripple * 0.018 + wax * 0.009)
    height = ripple * 0.095 + wax * 0.034
    centers = []
    for _ in range(500):
        x, y = rng.uniform(0, SIDE, 2)
        if np.hypot(x - SIDE / 2, y - SIDE / 2) > 0.409 * SIDE:
            continue
        r = rng.uniform(3.2, 7.4)
        if any(np.hypot(x - a, y - b) < (r + c) * 1.29 for a, b, c in centers):
            continue
        centers.append((x, y, r))
        skew = rng.uniform(-0.25, 0.25)
        s = np.s_[max(0, int(y - 21)):int(y + 21), max(0, int(x - 21)):int(x + 21)]
        dx = X[s] - x
        dy = (Y[s] - y) * rng.uniform(0.9, 1.2) + dx * skew
        d = np.hypot(dx, dy) + ripple[s] * 0.36 + wax[s] * 0.14
        rim = np.clip((r - d) * 0.52 + 0.5, 0, 1)
        mound = np.clip(1 - (d / (r + 1.7)) ** 2, 0, 1)
        lip = np.exp(-((d - r) / 2.6) ** 2)
        cream = color([255, 245, 215], 0.87 + mound * 0.18)
        ground[s] = blend(ground[s], [117, 7, 5], lip * 0.46)
        ground[s] = blend(ground[s], cream, rim)
        height[s] += mound * r * 0.36 - 0.37 * lip
        if len(centers) == spots:
            break
    return ground, height


def mushroom_stem(rng):
    warp = cloud(rng, 48, 96)
    grain = cloud(rng, 4.7, 64)
    grooves = np.cos(TAU * X / 16 + 2.6 * warp + grain * 0.82)
    flakes = np.clip(cloud(rng, 5, 15) - 0.84, 0, 1)
    fibers = grain + grooves * 0.75
    cream = color([239, 218, 183], 0.995 + fibers * 0.044 + cloud(rng, 1.6, 3.2) * 0.02)
    cream = blend(cream, [179, 126, 87], flakes * 0.78)
    return cream, 0.36 * fibers + 0.8 * flakes


def flagstones(rng):
    x = X + cloud(rng, 26) * 1.9 + cloud(rng, 6) * 0.57
    y = Y + cloud(rng, 26) * 1.9 + cloud(rng, 6) * 0.57
    tile = 64
    a = np.floor(x / tile).astype(int)
    b = np.floor(y / tile).astype(int)
    pattern = (a + 3 * b) % 4
    width = np.where(pattern % 2, 64, 32)
    height = np.where(pattern == 3, 32, 64)
    fx = width / 2 - edge(x, width)
    fy = height / 2 - edge(y, height)
    gap = np.minimum(np.minimum(fx, fy), (fx + fy - 3.2) * 0.71)
    fine = cloud(rng, 2.5)
    coarse = cloud(rng, 43)
    pocks = np.clip(0.4 * fine + 0.3 * coarse - 0.35, 0, 1)
    t = np.clip((gap - 0.12) / 3.1, 0, 1)
    tone = rng.normal(1, 0.065, (4, 4))[b % 4, a % 4]
    tone += np.where(x % tile < width, 0.04, -0.02)
    tone += np.where(y % tile < height, 0.03, -0.02)
    stone = color([142, 135, 120], tone + fine * 0.026 + 0.036 * coarse)
    mortar = blend(np.array([104, 92, 81]), [80, 107, 41], (coarse - 0.52) * 1.67)
    patina = np.clip(coarse * 0.62 + fine * 0.29 - 0.84, 0, 1)
    worn = blend(stone, [105, 129, 55], patina * (1 - 0.66 * t))
    return blend(mortar, worn, t * 1.52), t * 1.68 + 0.09 * fine - pocks * 0.36


def sand(rng):
    grit, swell = cloud(rng, 1), cloud(rng, 59)
    ripple = np.cos(TAU * Y / 32 + 3 * swell)
    return color([216, 177, 115], 1 + 0.033 * ripple + 0.045 * grit + 0.04 * swell), 0.09 * grit + ripple * 0.24


def glass():
    shine = np.cos(TAU * (X + Y) / 128)
    return color([158, 211, 227], 1 + 0.14 * shine ** 16), 0.1 * shine


def patchwork(rng):
    warp = cloud(rng, 35)
    thread = np.sin(TAU * X / 4) * np.sin(TAU * Y / 4)
    u = X + 0.66 * warp
    v = Y + 0.61 * cloud(rng, 54)
    x, y = edge(u, 64), edge(v, 64)
    squares = np.array([[0, 1, 2, 1], [3, 0, 4, 2], [4, 2, 1, 3], [1, 3, 0, 4]])[
        np.floor(v / 64).astype(int) % 4, np.floor(u / 64).astype(int) % 4]
    palette = np.array([[111, 130, 170], [128, 128, 170], [104, 141, 158],
                        [131, 135, 174], [129, 121, 164]])
    seam = 32 - np.maximum(x, y)
    padding = np.clip(seam / 12, 0, 1)
    fold = np.exp(-seam * 0.13) * np.cos((u + v) * 0.86) * (warp + 0.3)
    down = 1 - (1 - padding) ** 2
    gain = 0.71 + 0.29 * down + thread * 0.045 + fold * 0.04 + cloud(rng, 6) * 0.019
    patch = palette[squares] * gain[..., None]
    hem = np.clip(1.34 - abs(seam - 3.2), 0, 1)
    stitch = hem * np.clip(3.2 - edge(u - v, 8), 0, 1)
    ring = abs(np.hypot(x, y) - 13)
    sparkle = np.clip(1.6 - abs((np.sqrt(x) + np.sqrt(y)) ** 2 - 18), 0, 1)
    motif = np.where(squares % 2, sparkle, np.clip(1.5 - ring, 0, 1))
    pattern = blend(patch, [189, 195, 219], 0.42 * stitch + motif * 0.24)
    return pattern, 3.8 * down + 0.25 * fold + stitch * 0.58 + thread * 0.14 + 0.21 * motif


def runner(rng):
    nap = cloud(rng, 1.8, 3.6)
    margin = SIDE / 2 - edge(X, SIDE)
    shading = np.sin(TAU * X / 16) * 0.029 + nap * 0.039
    velvet = color([182, 59, 86], 1 + shading + 0.034 * cloud(rng, 41))
    band = np.clip(np.minimum(31 - margin, margin - 5), 0, 1)
    velvet = blend(velvet, [87, 47, 98], band * 0.86)
    piping = np.minimum(abs(margin - 7), abs(margin - 29))
    piping = np.minimum(piping, abs(margin - 36))
    braid = abs(abs(margin - 18) + edge(Y, 32) * 0.53 - 8.5)
    gold = np.clip(2.23 - np.minimum(piping, braid * 1.18), 0, 1)
    dash = np.clip(3 - edge(Y, 8), 0, 1) * np.clip(1.6 - abs(margin - 39), 0, 1)
    gold = np.maximum(gold, dash)
    star = (np.sqrt(edge(X, SIDE)) + np.sqrt(edge(Y, 128))) ** 2
    center = np.maximum(np.clip(3.8 - abs(star - 42), 0, 1), np.clip(18 - star, 0, 1))
    velvet = blend(velvet, [219, 118, 91], center * 0.73)
    plate = color([243, 181, 82], 1 + shading)
    return blend(velvet, plate, gold), 0.135 * nap + 0.69 * gold + 0.51 * center


def scallops(rng):
    row = np.floor(Y / 32).astype(int)
    x = edge(X + (row % 2) * 16, 32)
    y = (Y % 32) + 1
    arc = np.sqrt(np.maximum(0, 16 ** 2 - x ** 2))
    split = y < arc
    scallop = np.where(split, y + 32, y)
    rim = np.minimum(abs(arc - y), np.where(split, 32 - x, 16 - x))
    h = np.clip(rim / 1.72, 0, 1)
    sheen = (1 - np.cos(TAU * X / 4)) * 0.023 + 0.036 * cloud(rng, 7)
    enamel = color([91, 128, 182], (0.63 + scallop / 78 + sheen) * (0.52 + 0.48 * h))
    return enamel, 1.9 * h + 0.036 * scallop + sheen * 1.6


def surfaces():
    rng = np.random.default_rng(180)
    yield masonry(rng, 64, 32, [167, 95, 67], [201, 168, 130], 1.5, True)
    yield timber(rng)
    yield masonry(rng, 64, 64, [174, 193, 184], [83, 91, 94], 0.08, False)
    yield steel(rng)
    yield cloth(rng, False)
    yield grass(rng)
    yield masonry(rng, 128, 64, [163, 151, 129], [84, 76, 67], 3, True)
    yield glass()
    yield sand(rng)
    yield cloth(rng, True)
    yield mushroom_cap(rng, [235, 16, 8], 46)
    yield mushroom_cap(rng, [210, 14, 11], 37)
    yield mushroom_cap(rng, [249, 47, 7], 54)
    yield mushroom_stem(rng)
    yield flagstones(rng)
    yield patchwork(rng)
    yield runner(rng)
    yield masonry(rng, 64, 32, [167, 162, 181], [77, 74, 101], 0.73, True)
    yield masonry(rng, 64, 32, [166, 113, 132], [89, 71, 103], 0.9, True)
    yield scallops(rng)


def normal_map(height):
    right = (np.roll(height, 1, 1) - np.roll(height, -1, 1)) * 0.5
    up = (np.roll(height, -1, 0) - np.roll(height, 1, 0)) * 0.5
    direction = np.stack([right, up, np.ones_like(right)], axis=2)
    return 127.5 + direction * (127.5 / np.linalg.norm(direction, axis=2, keepdims=True))


def bake(path):
    path.mkdir(parents=True, exist_ok=True)
    albedo = np.empty((ROWS * SIDE, COLUMNS * SIDE, 3), dtype=np.uint8)
    normal = np.empty_like(albedo)
    for index, (rgb, height) in enumerate(surfaces()):
        y, x = divmod(index, COLUMNS)
        rect = np.s_[y * SIDE:(y + 1) * SIDE, x * SIDE:(x + 1) * SIDE]
        albedo[rect] = np.clip(np.round(rgb), 0, 255)
        normal[rect] = np.round(normal_map(height))
    Image.fromarray(albedo).save(path / "materials.png")
    Image.fromarray(normal).save(path / "materials_normals.png")


if __name__ == "__main__":
    bake(Path(__file__).resolve().parents[2] / "assets" / "studio")
