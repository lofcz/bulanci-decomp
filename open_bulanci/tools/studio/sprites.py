from dataclasses import dataclass
import io

import numpy as np
from PIL import Image
import pygltflib as gltf
from scipy import ndimage
from scipy.spatial.transform import Rotation

from geometry import read
import raster
from rig import world
from shape import unit
from texturing import sample


FRAME = 128
TEXELS_PER_PIXEL = 2
CELL = FRAME * TEXELS_PER_PIXEL
FOOT = np.array([CELL // 2, 3 * CELL // 4])
UNIT = 68 * TEXELS_PER_PIXEL
VIEWS = 8
ELEVATION = 29
PASSES = ("", "_normals", "_depth", "_regions")


@dataclass
class Pose:
    vertices: np.ndarray
    normals: np.ndarray
    uv: np.ndarray
    materials: np.ndarray
    triangles: np.ndarray
    anchors: dict
    texture: np.ndarray | None

    def append(self, item, anchor):
        offset = len(self.vertices)
        return Pose(
            np.vstack((self.vertices, item.vertices + anchor)),
            np.vstack((self.normals, item.normals)),
            np.vstack((self.uv, item.uv)),
            np.vstack((self.materials, item.materials)),
            np.vstack((self.triangles, item.triangles + offset)),
            self.anchors,
            self.texture,
        )


def actor_frame(model, clip=None, key=0):
    pose = {}
    if clip:
        animation = next(a for a in model.animations if a.name == clip)
        for channel in animation.channels:
            track = animation.samplers[channel.sampler]
            target = channel.target
            pose.setdefault(target.node, {})[target.path] = read(model, track.output)[key]
    transforms, _ = world(model, pose)
    skin = model.skins[0]
    inverse = read(model, skin.inverseBindMatrices).reshape(-1, 4, 4).transpose(0, 2, 1)
    matrices = transforms[skin.joints] @ inverse
    positions, normals, coords, colors, triangles = [], [], [], [], []
    offset = 0
    texture = None
    for part in model.meshes[0].primitives:
        attr = part.attributes
        joints = read(model, attr.JOINTS_0)
        weights = read(model, attr.WEIGHTS_0)
        mats = np.einsum("vhij,vh->vij", matrices[joints], weights)
        points = read(model, attr.POSITION)
        positions.append(np.einsum("vij,vj->vi", mats[:, :3, :3], points) + mats[:, :3, 3])
        normals.append(unit(np.einsum("vij,vj->vi", mats[:, :3, :3], read(model, attr.NORMAL))))
        coords.append(read(model, attr.TEXCOORD_0))
        triangles.append(offset + read(model, part.indices).reshape(-1, 3))
        offset += len(points)
        material = model.materials[part.material]
        style = material.pbrMetallicRoughness
        rgb = np.power(style.baseColorFactor[:3], 1 / 2.2)
        painted = style.baseColorTexture is not None
        if painted:
            slot = model.textures[style.baseColorTexture.index].source
            raw = model.bufferViews[model.images[slot].bufferView]
            encoded = model.binary_blob()[raw.byteOffset:raw.byteOffset + raw.byteLength]
            texture = np.array(Image.open(io.BytesIO(encoded)).convert("RGBA"), np.float32) / 255.0
        data = np.array([*rgb, material.name == "Cloth", style.metallicFactor, painted])
        colors.append(np.broadcast_to(data, (len(points), 6)))
    anchors = {model.nodes[i].name: transforms[i, :3, 3] for i in skin.joints}
    return Pose(*(np.concatenate(array) for array in (positions, normals, coords, colors, triangles)), anchors, texture)


def camera(index):
    azimuth = Rotation.from_euler("y", 90 - index * 45, degrees=True)
    view = Rotation.from_euler("x", ELEVATION, degrees=True)
    return (view * azimuth).as_matrix()


def project(points, basis, size=UNIT, origin=FOOT):
    return points @ basis.T * [size, -size, 1] + [*origin, 0]


def bake(pose, index, quality=2, size=UNIT, origin=FOOT):
    side = CELL * quality
    basis = camera(index)
    positions = project(pose.vertices, basis, size, origin) * [quality, quality, 1]
    normal = pose.normals @ basis.T
    attrs = np.column_stack((normal, pose.uv, pose.materials))
    depth, pixels = raster.render((side, side), positions, pose.triangles, attrs)
    covered = np.isfinite(depth)
    if not covered.any():
        raise ValueError("Empty pose")
    n = unit(pixels[covered, :3])
    rgb = pixels[covered, 5:8]
    region = pixels[covered, 8:10]
    textured = pixels[covered, 10] > 0.5
    if textured.any():
        uv = pixels[covered, 3:5][textured] * pose.texture.shape[0] - 0.5
        ink = sample(pose.texture, uv)
        rgb[textured] = ink[:, :3]
        region[textured, 0] = ink[:, 3]
    tint, metal = region.T
    diffuse = np.clip(n @ [-0.38, 0.54, 0.74], 0, 1)
    specular = np.maximum(0, n @ [-0.29, 0.346, 0.892]) ** 16
    gain = 0.72 + 0.34 * diffuse + 0.44 * metal * specular
    edge = ndimage.distance_transform_edt(covered)[covered]
    outline = np.clip(edge / (TEXELS_PER_PIXEL * quality) - 0.38, 0, 1)
    gain *= 0.31 + 0.69 * outline
    image = rgb * gain[:, None]
    rel_depth = np.clip((depth[covered] - 0.2) / 2 + 0.5, 0, 1)
    fields = np.zeros((side, side, 11), dtype=np.float32)
    fields[covered] = np.column_stack((image, n, rel_depth, tint, metal, 1 - np.maximum(tint, metal), np.ones_like(tint)))
    total = fields.reshape(CELL, quality, CELL, quality, 11).mean(axis=(1, 3))
    coverage = total[:, :, 10:11].copy()
    total /= np.maximum(coverage, 1e-8)
    rgba = np.zeros((4, CELL, CELL, 4), dtype=np.float32)
    rgba[0, :, :, :3] = total[:, :, :3]
    rgba[1, :, :, :3] = 0.5 + 0.5 * unit(total[:, :, 3:6])
    rgba[2, :, :, :3] = total[:, :, 6:9]
    rgba[3, :, :, :3] = total[:, :, 7:10]
    rgba[:, :, :, 3:] = coverage
    return np.uint8(np.round(np.clip(rgba, 0, 1) * 255))


def atlas(path, poses, **options):
    sheets = np.empty((len(PASSES), CELL * len(poses), CELL * VIEWS, 4), dtype=np.uint8)
    for row, pose in enumerate(poses):
        for column in range(VIEWS):
            block = bake(pose, column, **options)
            y = row * CELL
            x = column * CELL
            sheets[:, y:y + CELL, x:x + CELL] = block
    for suffix, image in zip(PASSES, sheets):
        Image.fromarray(image).save(path.with_name(path.name + suffix + ".png"))


def load(path):
    return gltf.GLTF2().load_binary(str(path))
