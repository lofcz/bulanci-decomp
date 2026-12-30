from pathlib import Path

import numpy as np
from PIL import Image


SIDE = 256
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
    fine = cloud(rng, 2.2, 4)
    rough = cloud(rng, 13)
    shade = cloud(rng, 54)
    gain = rough * 0.16 + shade * 0.17 + fine * 0.13
    green = color([18, 111, 12], 1 + gain)
    return blend(green, [143, 171, 31], (fine + rough * 0.7 - 1.6) * 0.35), fine * 0.15 + rough * 0.36


def sand(rng):
    grit, swell = cloud(rng, 1), cloud(rng, 59)
    ripple = np.cos(TAU * Y / 32 + 3 * swell)
    return color([216, 177, 115], 1 + 0.033 * ripple + 0.045 * grit + 0.04 * swell), 0.09 * grit + ripple * 0.24


def glass():
    shine = np.cos(TAU * (X + Y) / 128)
    return color([158, 211, 227], 1 + 0.14 * shine ** 16), 0.1 * shine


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


def normal_map(height):
    right = (np.roll(height, 1, 1) - np.roll(height, -1, 1)) * 0.5
    up = (np.roll(height, -1, 0) - np.roll(height, 1, 0)) * 0.5
    direction = np.stack([right, up, np.ones_like(right)], axis=2)
    return 127.5 + direction * (127.5 / np.linalg.norm(direction, axis=2, keepdims=True))


def bake(path):
    path.mkdir(parents=True, exist_ok=True)
    albedo = np.empty((2 * SIDE, 5 * SIDE, 3), dtype=np.uint8)
    normal = np.empty_like(albedo)
    for index, (rgb, height) in enumerate(surfaces()):
        y, x = divmod(index, 5)
        rect = np.s_[y * SIDE:(y + 1) * SIDE, x * SIDE:(x + 1) * SIDE]
        albedo[rect] = np.clip(np.round(rgb), 0, 255)
        normal[rect] = np.round(normal_map(height))
    Image.fromarray(albedo).save(path / "materials.png")
    Image.fromarray(normal).save(path / "materials_normals.png")


if __name__ == "__main__":
    bake(Path(__file__).resolve().parents[2] / "assets" / "studio")
