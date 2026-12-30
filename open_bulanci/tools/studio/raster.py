import numpy as np


def blocks(screen, triangles, width, height):
    points = screen[triangles]
    low = np.maximum(0, np.ceil(points[:, :, :2].min(axis=1) - 0.5).astype(int))
    high = np.minimum([width - 1, height - 1], np.floor(points[:, :, :2].max(axis=1) - 0.5).astype(int))
    a, b, c = np.moveaxis(points[:, :, :2], 1, 0)
    ab, ac = b - a, c - a
    det = ab[:, 0] * ac[:, 1] - ab[:, 1] * ac[:, 0]
    size = np.maximum(high - low + 1, 0)
    samples = size[:, 0] * size[:, 1]
    samples[np.abs(det) < 1e-10] = 0
    limits = np.r_[0, np.cumsum(samples)]
    start = 0
    while start < len(points):
        stop = max(start + 1, np.searchsorted(limits, limits[start] + 250000, side="right") - 1)
        if limits[start] == limits[stop]:
            break
        indices = np.repeat(np.arange(start, stop), samples[start:stop])
        uv = np.arange(limits[start], limits[stop]) - limits[indices]
        x = uv % size[indices, 0] + low[indices, 0]
        y = uv // size[indices, 0] + low[indices, 1]
        dx = x + 0.5 - a[indices, 0]
        dy = y + 0.5 - a[indices, 1]
        u = (dx * ac[indices, 1] - dy * ac[indices, 0]) / det[indices]
        v = (dy * ab[indices, 0] - dx * ab[indices, 1]) / det[indices]
        inside = (u >= -1e-6) & (v >= -1e-6) & (u + v <= 1.000001)
        weights = np.stack((1 - u - v, u, v), axis=1)
        yield y[inside] * width + x[inside], triangles[indices[inside]], weights[inside]
        start = stop


def render(size, screen, triangles, attributes):
    height, width = size
    depth = np.full(height * width, -np.inf)
    pixels = np.zeros((height * width, attributes.shape[1]), dtype=np.float32)
    for indices, verts, weights in blocks(screen, triangles, width, height):
        z = np.einsum("ij,ij->i", screen[verts, 2], weights)
        np.maximum.at(depth, indices, z)
        visible = z == depth[indices]
        pixels[indices[visible]] = np.einsum("ijk,ij->ik", attributes[verts[visible]], weights[visible])
    return depth.reshape(height, width), pixels.reshape(height, width, -1)
