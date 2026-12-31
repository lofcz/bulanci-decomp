import argparse
import io
import json
import os
from pathlib import Path
import re
import shutil
import struct

import numpy as np
from PIL import Image
import pygltflib as gltf

from bake import DEFAULT_TOOL
from geometry import read
from rig import bind, transform
from scenery import VERTEX
from shape import sculta, unit
from texturing import sample


ROOT = Path(__file__).resolve().parents[2]
MATERIALS = {name: index for index, name in enumerate((
    "Brick", "Timber", "Tile", "Steel", "Canvas", "Grass", "Stone", "Glass", "Sand", "Carpet",
    "Paint", "Scarlet", "Crimson", "Vermilion", "Stem", "Paving", "Quilt", "Runner",
    "Ashlar", "Brickwork", "Shingles", "Canal", "Woodland", "Window"
))}
MATERIALS["Spark"] = 88
MATERIALS["Breeze"] = 89


def scene_matrices(model):
    if not model.scenes:
        raise ValueError("the GLB needs an active scene")
    matrices = {}
    pending = [(i, np.eye(4)) for i in model.scenes[model.scene or 0].nodes]
    while pending:
        i, parent = pending.pop()
        if i in matrices or not 0 <= i < len(model.nodes):
            raise ValueError("invalid or repeated scene node")
        node = model.nodes[i]
        matrix = parent @ transform(node)
        if not np.isfinite(matrix).all() or abs(np.linalg.det(matrix[:3, :3])) < 1e-14:
            raise ValueError(f"{node.name} has an invalid transform")
        matrices[i] = matrix
        pending.extend((child, matrix) for child in node.children)
    return matrices


def normalized(model, index):
    values = read(model, index)
    if values.dtype.kind == "u" and model.accessors[index].normalized:
        return values.astype(float) / np.iinfo(values.dtype).max
    return values.astype(float)


def skin_matrices(model, matrices, skin, attributes):
    joints = np.stack([matrices[i] for i in skin.joints])
    if skin.inverseBindMatrices is not None:
        inverse = read(model, skin.inverseBindMatrices).reshape(-1, 4, 4).transpose(0, 2, 1)
        if len(inverse) != len(joints):
            raise ValueError("inverse bind matrix count does not match joint count")
        joints = joints @ inverse
    ids = read(model, attributes.JOINTS_0)
    weights = normalized(model, attributes.WEIGHTS_0)
    total = weights.sum(axis=1, keepdims=True)
    if ids.max() >= len(joints) or (weights < 0).any() or (total < 1e-8).any():
        raise ValueError("invalid joint references or blend weights")
    return np.einsum("vhij,vh->vij", joints[ids], weights / total)


def geometry(model, matrices, node_id, primitive):
    if primitive.mode not in (None, gltf.TRIANGLES):
        raise ValueError("triangulate the source mesh before export")
    node = model.nodes[node_id]
    attr = primitive.attributes
    points = read(model, attr.POSITION)
    uv = normalized(model, attr.TEXCOORD_0) if attr.TEXCOORD_0 is not None else np.zeros((len(points), 2))
    order = np.arange(len(points)) if primitive.indices is None else read(model, primitive.indices).ravel()
    if order.dtype.kind not in "ui" or len(order) % 3 or len(order) == 0 or order.max() >= len(points):
        raise ValueError("expected valid triangle indices")
    faces = order.reshape(-1, 3).copy()
    if node.skin is None:
        matrix = matrices[node_id]
    else:
        matrix = skin_matrices(model, matrices, model.skins[node.skin], attr)
    linear = matrix[..., :3, :3]
    xyz = np.einsum("...ij,...j->...i", linear, points) + matrix[..., :3, 3]
    xyz = xyz[:, [0, 2, 1]] * [1, -1, 1]
    a, b, c = xyz[faces].transpose(1, 0, 2)
    cross = np.cross(b - a, c - a)
    visible = np.linalg.norm(cross, axis=1) > 1e-10
    faces = faces[visible]
    if not len(faces):
        raise ValueError(f"{node.name} has no non-degenerate triangles")
    if attr.NORMAL is None:
        normal = np.zeros_like(xyz)
        for corner in faces.T:
            np.add.at(normal, corner, cross[visible])
    else:
        normal = np.einsum("...ji,...j->...i", np.linalg.inv(linear), read(model, attr.NORMAL))
        normal = normal[:, [0, 2, 1]] * [1, -1, 1]
    normal = unit(normal)
    inverse = (cross[visible] * normal[faces].mean(axis=1)).sum(axis=1) < 0
    faces[inverse] = faces[inverse, ::-1]
    if not np.isfinite(np.column_stack((xyz, normal, uv))).all():
        raise ValueError(f"{node.name} has invalid geometry")
    return xyz, normal, uv, faces


def albedo(model, primitive, uv, styles, heights):
    material = model.materials[primitive.material] if primitive.material is not None else gltf.Material()
    pbr = material.pbrMetallicRoughness or gltf.PbrMetallicRoughness()
    style = styles.get(material.name, {})
    name = style.get("surface", "Paint")
    if name not in MATERIALS:
        raise ValueError(f"{material.name} uses unrecognized surface {name!r}")
    factor = np.array(pbr.baseColorFactor or (1, 1, 1, 1))
    rgb = np.broadcast_to(np.maximum(factor[:3], 0) ** (1 / 2.2), (len(uv), 3)).copy()
    if primitive.attributes.COLOR_0 is not None:
        rgb *= normalized(model, primitive.attributes.COLOR_0)[:, :3] ** (1 / 2.2)
    if "color" in style:
        color = np.asarray(style["color"], dtype=float)
        if color.shape != (3,) or not ((color >= 0) & (color <= 255)).all():
            raise ValueError(f"{material.name} requires three color bytes")
        rgb[:] = color / 255
    elif pbr.baseColorTexture is not None:
        texture = pbr.baseColorTexture
        if texture.texCoord or primitive.attributes.TEXCOORD_0 is None:
            raise ValueError("use TEXCOORD_0 for embedded textures")
        source = model.images[model.textures[texture.index].source]
        if source.bufferView is None:
            raise ValueError("embed texture in the input GLB")
        data = model.bufferViews[source.bufferView]
        start = data.byteOffset or 0
        with Image.open(io.BytesIO(model.binary_blob()[start:start + data.byteLength])) as image:
            pixels = np.asarray(image.convert("RGB"), dtype=float) / 255
        coords = np.where((uv < 0) | (uv > 1), uv % 1, uv)
        rgb *= sample(pixels, coords * (np.asarray(pixels.shape[1::-1]) - 1))
    if not np.isfinite(rgb).all():
        raise ValueError("invalid base color")
    weight = 0 if style.get("tint") else 255
    if name == "Breeze":
        wind = np.asarray(style.get("wind"), dtype=float)
        if wind.shape != (2,) or not np.isfinite(wind).all() or wind[0] == wind[1]:
            raise ValueError(f"{material.name} requires wind heights [free, fixed]")
        if style.get("tint"):
            raise ValueError(f"{material.name} cannot combine wind weights with tint")
        free, fixed = wind
        weight = np.round(255 * np.clip((heights - fixed) / (free - fixed), 0, 1))
    elif "wind" in style:
        raise ValueError(f"{material.name} wind weights require the Breeze surface")
    return np.clip(np.round(rgb * 255), 0, 255), MATERIALS[name], weight


def encode(model, options=None):
    options = options or {}
    unknown = options.keys() - {"materials", "pivot", "scale"}
    if unknown:
        raise ValueError(f"unrecognized mesh options {sorted(unknown)}")
    style = options.get("materials", {})
    missing = style.keys() - {material.name for material in model.materials}
    if missing:
        raise ValueError(f"unmatched materials {sorted(missing)}")
    for material, settings in style.items():
        if settings.keys() - {"surface", "tint", "color", "wind"}:
            raise ValueError(f"unrecognized options on {material}")
    matrices = scene_matrices(model)
    batches = []
    triangles = []
    count = 0
    for i, node in enumerate(model.nodes):
        if i not in matrices or node.mesh is None:
            continue
        for primitive in model.meshes[node.mesh].primitives:
            positions, normal, uv, faces = geometry(model, matrices, i, primitive)
            rgb, material, weight = albedo(model, primitive, uv, style, positions[:, 2])
            vertices = np.zeros(len(positions), dtype=VERTEX)
            vertices["pos"] = positions
            vertices["normal"] = normal
            vertices["uv"] = uv
            vertices["surface"] = material
            vertices["color"][:, :3] = rgb
            vertices["color"][:, 3] = weight
            compact, remap = np.unique(vertices[faces].ravel(), return_inverse=True)
            batches.append(compact)
            triangles.append(remap.ravel() + count)
            count += len(compact)
    if not batches:
        raise ValueError("the active scene contains no meshes")
    data = np.concatenate(batches)
    indices = np.concatenate(triangles).astype("<u4")
    if len(data) > 1 << 20 or len(indices) > 3 << 21:
        raise ValueError("mesh is too large for the arena renderer")
    scale = np.broadcast_to(np.asarray(options.get("scale", 1), dtype=float), (3,))
    if not (np.isfinite(scale) & (scale > 0)).all():
        raise ValueError("use a positive scale")
    pivot = options.get("pivot", "source")
    positions = data["pos"]
    if pivot != "source":
        if pivot not in ("center", "bottom_center"):
            raise ValueError("pivot must be source, center or bottom_center")
        anchor = (positions.min(axis=0) + positions.max(axis=0)) / 2
        if pivot == "bottom_center":
            anchor[2] = positions[:, 2].min()
        positions -= anchor
    positions *= scale
    data["normal"] = unit(data["normal"] / scale)
    coords = np.column_stack((positions, data["uv"], data["normal"]))
    if not (np.abs(coords) <= 65536).all() or (np.linalg.norm(data["normal"], axis=1) < 0.99).any():
        raise ValueError("invalid OBMS vertex")
    header = struct.pack("<4sII", b"OBMS", len(data), len(indices))
    return header + data.tobytes() + indices.tobytes()


def sources(root):
    paths = {}
    identifiers = {}
    files = [root] if root.is_file() else sorted(root.rglob("*"))
    for path in files:
        if path.suffix.lower() not in (".glb", ".sculta") or not path.is_file():
            continue
        key = path.relative_to(root if root.is_dir() else root.parent).with_suffix("")
        if not all(re.fullmatch(r"[a-zA-Z0-9_-][a-zA-Z0-9_.-]*", part) for part in key.parts):
            raise ValueError(f"invalid model name {key}")
        identifier = key.as_posix().lower()
        if identifier in identifiers:
            raise ValueError(f"{identifiers[identifier]} and {path} share identifier {identifier}")
        identifiers[identifier] = path
        paths[key] = path
    if not paths:
        raise ValueError(f"no GLB or Sculta sources in {root}")
    return paths


def compile_meshes(root, destination, work, tool):
    if root.is_dir() and (work == root or root in work.parents):
        raise ValueError("the work directory must be outside the source directory")
    for key, path in sources(root).items():
        metadata = path.with_suffix(".mesh.json")
        options = json.loads(metadata.read_text(encoding="utf-8")) if metadata.is_file() else {}
        if path.suffix.lower() == ".sculta":
            stage = work / key
            stage.mkdir(exist_ok=True, parents=True)
            generated = sculta(tool, stage, path.read_text(encoding="utf-8"), key.name,
                               scene=True, source_dir=path.parent)
            rig = bind(generated)
            rig.save(stage / f"{key.name}_bound.glb")
            model = rig.model
        else:
            model = gltf.GLTF2().load_binary(str(path))
        data = encode(model, options)
        target = destination / f"{key}.obms"
        target.parent.mkdir(exist_ok=True, parents=True)
        target.write_bytes(data)
        print(f"{key.as_posix()}  {len(data):,} bytes")


def main():
    parser = argparse.ArgumentParser(description="Bake Sculta and GLB scenery into an arena mesh library")
    parser.add_argument("source", type=Path)
    parser.add_argument("--out", type=Path, default=ROOT / "content/meshes")
    parser.add_argument("--work", type=Path, default=ROOT.parent / "build/rust/tmp/studio/meshes")
    parser.add_argument("--sculta", type=Path, default=os.environ.get("SCULTA", shutil.which("sculta") or DEFAULT_TOOL))
    args = parser.parse_args()
    compile_meshes(args.source.resolve(), args.out.resolve(), args.work.resolve(), args.sculta.resolve())


if __name__ == "__main__":
    main()
