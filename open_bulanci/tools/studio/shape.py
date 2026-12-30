import subprocess

import numpy as np
from scipy.spatial import cKDTree
import trimesh


def unit(vectors):
    return vectors / np.maximum(1e-8, np.linalg.norm(vectors, axis=-1, keepdims=True))


def retopologize(scan):
    source = trimesh.load(str(scan), force="mesh", process=False)
    if not np.isfinite(source.vertices).all() or source.extents[1] < 1e-5:
        raise ValueError(f"{scan} must contain finite Y-up geometry")
    points = source.vertices - source.bounds.mean(axis=0)
    points /= source.extents[1]
    center = np.array([0, 0, -0.035])
    samples = points - center
    samples = np.vstack([samples, samples * [-1, 1, 1]])
    distance = np.linalg.norm(samples, axis=1)
    surface = trimesh.creation.icosphere(subdivisions=5)
    directions = surface.vertices.copy()
    scale = np.array([1.0, 1.0, 0.6])
    tree = cKDTree(unit(samples / scale))
    gap, index = tree.query(directions, k=18)
    radial = np.quantile(distance[index], 0.72, axis=1)
    coarse = gap[:, 0] > 0.012
    radial[coarse] = distance[index[coarse]].mean(axis=1)
    surface.vertices = unit(directions * scale) * radial[:, None] + center
    triangles = np.vstack((surface.faces, surface.faces[:, ::-1]))
    adjacent = triangles.flatten()
    neighbors = np.roll(triangles, -1, axis=1).flatten()
    counts = np.bincount(adjacent)
    for _ in range(3):
        v = surface.vertices.copy()
        average = np.stack([np.bincount(adjacent, c[neighbors]) / counts for c in v.T], axis=1)
        surface.vertices = v + 0.48 * (average - v)
    surface.vertices[:, 1] -= surface.bounds[0, 1]
    surface.vertices /= surface.extents[1]
    if not surface.is_volume:
        raise ValueError(f"Open surface fitted from {scan}")
    return surface


def sculta(binary, dest, script, name, scene=False, source_dir=None):
    dest = dest.resolve()
    preview = dest / f"{name}_checks.png"
    output = dest / f"{name}.glb"
    command = [str(binary), "eval", "--strict", "--render", str(preview), "--size", "768",
               "--out", str(output)]
    if scene:
        command.append("--scene")
    result = subprocess.run(command, input=script, capture_output=True, cwd=source_dir or dest, text=True)
    if result.returncode or not output.is_file():
        raise ValueError(f"{name} export failed\n{result.stdout}\n{result.stderr}")
    return output
