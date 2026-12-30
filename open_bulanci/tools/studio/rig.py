import io
import itertools

import numpy as np
from PIL import Image
import pygltflib as gltf
from scipy.spatial.transform import Rotation

from geometry import mesh, read
from shape import unit
from texturing import fade


def transform(node, override=None):
    if node.matrix:
        return np.array(node.matrix).reshape(4, 4).T
    values = override or {}
    pos = values.get("translation", node.translation or [0, 0, 0])
    quaternion = values.get("rotation", node.rotation or [0, 0, 0, 1])
    scale = values.get("scale", node.scale or [1, 1, 1])
    mat = np.eye(4)
    mat[:3, :3] = Rotation.from_quat(quaternion).as_matrix() @ np.diag(scale)
    mat[:3, 3] = pos
    return mat


def world(model, pose=None):
    matrices = np.empty((len(model.nodes), 4, 4))
    parent = {}

    def visit(i, base):
        node = model.nodes[i]
        matrices[i] = base @ transform(node, pose.get(i) if pose else None)
        for child in node.children:
            parent[child] = i
            visit(child, matrices[i])

    for node in model.scenes[0].nodes:
        visit(node, np.eye(4))
    return matrices, parent


class Export:
    def __init__(self):
        self.model = gltf.GLTF2(asset=gltf.Asset(generator="Open Bulánci • Sculta skin binder"))
        self.content = bytearray()

    def append(self, data, target=None):
        views = self.model.bufferViews
        views.append(gltf.BufferView(buffer=0, byteLength=len(data), byteOffset=len(self.content), target=target))
        self.content.extend(data)
        self.content.extend(bytes(-len(data) % 4))
        return len(views) - 1

    def attribute(self, array, kind, dtype=gltf.FLOAT, target=gltf.ARRAY_BUFFER, bounds=False):
        data = np.asarray(array, dtype={gltf.FLOAT: "<f4", gltf.UNSIGNED_SHORT: "<u2", gltf.UNSIGNED_INT: "<u4"}[dtype])
        access = gltf.Accessor(bufferView=self.append(data.tobytes(), target), componentType=dtype,
                               count=len(data), type=kind, byteOffset=0)
        if bounds:
            access.min = np.atleast_1d(data.min(axis=0)).tolist()
            access.max = np.atleast_1d(data.max(axis=0)).tolist()
        self.model.accessors.append(access)
        return len(self.model.accessors) - 1

    def material(self, name, rgb, metal, texture=None):
        pbr = gltf.PbrMetallicRoughness(baseColorFactor=[*rgb, 1], metallicFactor=metal,
                                        roughnessFactor=0.87 - 0.51 * metal)
        if texture is not None:
            buf = io.BytesIO()
            Image.fromarray(texture).save(buf, format="PNG")
            self.model.images.append(gltf.Image(name="Printed cotton", bufferView=self.append(buf.getvalue()),
                                                mimeType="image/png"))
            self.model.textures.append(gltf.Texture(source=len(self.model.images) - 1))
            pbr.baseColorTexture = gltf.TextureInfo(index=len(self.model.textures) - 1)
        self.model.materials.append(gltf.Material(name=name, pbrMetallicRoughness=pbr))
        return len(self.model.materials) - 1

    def save(self, path):
        self.model.buffers = [gltf.Buffer(byteLength=len(self.content))]
        self.model.set_binary_blob(bytes(self.content))
        self.model.save_binary(str(path))


def influences(positions, bones, joint, body):
    count = len(positions)
    joints = np.zeros((count, 4), dtype=np.uint16)
    weights = np.zeros((count, 4))
    joints[:, 0] = joint
    weights[:, 0] = 1
    if body:
        x, y, z = positions.T
        joints[:, 1] = bones["Brow"]
        joints[:, 2] = np.where(x < 0, bones["RightFoot"], bones["LeftFoot"])
        joints[:, 3] = np.where(x < 0, bones["RightHand"], bones["LeftHand"])
        weights[:, 1] = fade(y, 0.29, 0.59)
        weights[:, 2] = (1 - fade(y, 0.06, 0.22)) * fade(abs(x), 0.02, 0.26)
        weights[:, 3] = 0.35 * fade(z, 0.04, 0.2) * fade(abs(x), 0.13, 0.26) * (1 - fade(abs(y - 0.24), 0.04, 0.13))
        weights[:, 0] = 1 - weights[:, 1:].sum(axis=1)
    if {"Hoist", "Field", "Fly"} <= bones.keys() and joint in (bones["Hoist"], bones["Field"], bones["Fly"]):
        x = positions[:, 0]
        joints[:, :3] = [bones["Hoist"], bones["Field"], bones["Fly"]]
        weights[:, 0] = 1 - fade(x, 0.05, 0.36)
        weights[:, 2] = fade(x, 0.36, 0.68)
        weights[:, 1] = 1 - weights[:, 0] - weights[:, 2]
    joints[weights == 0] = 0
    return joints, weights


def bind(source, turnaround=None):
    scene = gltf.GLTF2().load_binary(str(source))
    roots = scene.scenes[0].nodes
    if len(roots) != 1 or scene.nodes[roots[0]].mesh is not None:
        scene.scenes[0].nodes = [len(scene.nodes)]
        scene.nodes.append(gltf.Node(name="Root", children=roots))
    root = scene.scenes[0].nodes[0]
    transforms, parents = world(scene)
    out = Export()
    model = out.model
    joints = [root] + [i for i, n in enumerate(scene.nodes) if i != root and n.mesh is None]
    bones = {scene.nodes[j].name: i for i, j in enumerate(joints)}
    inverse = np.linalg.inv(transforms[joints]).transpose(0, 2, 1)
    for i in joints:
        node = scene.nodes[i]
        children = [joints.index(c) for c in node.children if c in joints]
        model.nodes.append(gltf.Node(name=node.name, translation=node.translation, rotation=node.rotation,
                                     scale=node.scale, matrix=node.matrix, children=children))
    model.skins = [gltf.Skin(name=source.stem, joints=list(range(len(joints))), skeleton=0,
                            inverseBindMatrices=out.attribute(inverse, "MAT4", target=None))]
    model.scenes = [gltf.Scene(nodes=[0, len(joints)])]
    model.scene = 0
    model.meshes = [gltf.Mesh(name=source.stem)]
    model.nodes.append(gltf.Node(name=source.stem, mesh=0, skin=0))
    materials = {}
    for i, node in enumerate(scene.nodes):
        if node.mesh is None:
            continue
        shape = mesh(scene, node.mesh)
        matrix = transforms[i]
        shape.positions = shape.positions @ matrix[:3, :3].T + matrix[:3, 3]
        shape.normals = unit(shape.normals @ np.linalg.inv(matrix[:3, :3]))
        body = node.name == "body" and turnaround is not None
        if body:
            shape.normals = turnaround.shade(shape)
            material = out.material("Print", [1, 1, 1], 0, turnaround.texture(shape))
        else:
            surface = scene.meshes[node.mesh].primitives[0].material
            if surface not in materials:
                style = scene.materials[surface]
                pbr = style.pbrMetallicRoughness
                materials[surface] = out.material(style.name, pbr.baseColorFactor[:3], pbr.metallicFactor or 0)
            material = materials[surface]
        skeleton, weights = influences(shape.positions, bones, joints.index(parents[i]), body)
        attributes = gltf.Attributes(
            POSITION=out.attribute(shape.positions, "VEC3", bounds=True),
            NORMAL=out.attribute(shape.normals, "VEC3"), TEXCOORD_0=out.attribute(shape.uv, "VEC2"),
            JOINTS_0=out.attribute(skeleton, "VEC4", gltf.UNSIGNED_SHORT),
            WEIGHTS_0=out.attribute(weights, "VEC4")
        )
        index_type = gltf.UNSIGNED_INT if shape.triangles.max() >= 65535 else gltf.UNSIGNED_SHORT
        indices = out.attribute(shape.triangles.ravel(), "SCALAR", index_type, gltf.ELEMENT_ARRAY_BUFFER)
        model.meshes[0].primitives.append(gltf.Primitive(attributes=attributes, indices=indices, material=material))
    return out


def animate(out, name, frames, frame_time):
    model = out.model
    clip = gltf.Animation(name=name)
    times = out.attribute(np.arange(len(frames)) * frame_time, "SCALAR", bounds=True, target=None)
    for i, node in enumerate(model.nodes):
        keys = [frame.get(node.name, {}) for frame in frames]
        for path in sorted(set(itertools.chain.from_iterable(keys))):
            if path == "translation":
                track = np.array([key.get(path, [0, 0, 0]) for key in keys]) + np.array(node.translation or [0, 0, 0])
                kind = "VEC3"
            elif path == "rotation":
                track = Rotation.from_euler("xyz", [key.get(path, [0, 0, 0]) for key in keys], degrees=True).as_quat()
                kind = "VEC4"
            else:
                raise ValueError(path)
            target = gltf.AnimationChannelTarget(node=i, path=path)
            clip.channels.append(gltf.AnimationChannel(sampler=len(clip.samplers), target=target))
            clip.samplers.append(gltf.AnimationSampler(input=times, output=out.attribute(track, kind, target=None)))
    model.animations.append(clip)


def animate_player(out):
    def step(sign):
        return {
            "Waist": {"rotation": [0, sign * 2, sign * 5], "translation": [0, 0.047, 0]},
            "Brow": {"rotation": [2, sign * -6, sign * -3]},
            "LeftHand": {"translation": [0, -sign * 0.038, -sign * 0.09]},
            "RightHand": {"translation": [0, sign * 0.038, sign * 0.09]},
            "LeftFoot": {"translation": [0, max(0, sign * 0.052), sign * 0.145]},
            "RightFoot": {"translation": [0, max(0, -sign * 0.052), -sign * 0.145]},
        }
    animate(out, "Idle", [{}, {"Brow": {"translation": [0, 0.017, 0]}}, {}], 0.65)
    animate(out, "Walk", [{}, step(1), {}, step(-1), {}], 0.09)
    animate(out, "Dash", [{}, {
        "Waist": {"rotation": [23, 0, -7], "translation": [0, 0.065, 0]},
        "Brow": {"rotation": [10, 0, 0]},
        "LeftHand": {"translation": [0, 0.18, 0.155]},
        "RightHand": {"translation": [0, -0.035, -0.12]},
        "LeftFoot": {"translation": [0, 0, -0.22]},
        "RightFoot": {"translation": [0, 0, -0.12]}
    }, {}], 0.078)
    animate(out, "Aim", [{}, {"Brow": {"rotation": [8, 0, 0]},
                              "RightHand": {"translation": [0.02, 0.03, 0.07]}}, {}], 0.11)
    animate(out, "Throw", [{}, {"RightHand": {"translation": [-0.145, 0.32, 0.04]},
                                "Brow": {"rotation": [-6, -8, 0]}},
                           {"RightHand": {"translation": [0, 0.1, 0.25]}}, {}], 0.12)
    animate(out, "Jump", [{}, {
        "Waist": {"rotation": [-9, 0, 5], "translation": [0, 0.085, 0]},
        "Brow": {"rotation": [-8, -3, -6], "translation": [0, 0.048, 0]},
        "LeftFoot": {"rotation": [-21, 0, -7], "translation": [0, 0.058, 0.196]},
        "RightFoot": {"rotation": [28, 0, 5], "translation": [0, 0.022, -0.151]},
        "LeftHand": {"translation": [0.049, 0.121, 0.036]},
        "RightHand": {"translation": [-0.063, 0.064, 0.079]}
    }, {
        "Waist": {"rotation": [-14, 0, -3], "translation": [0, 0.127, -0.021]},
        "Brow": {"rotation": [3, 0, 5], "translation": [0, -0.035, 0.023]},
        "LeftFoot": {"rotation": [-27, 14, -9], "translation": [0.049, 0.146, 0.223]},
        "RightFoot": {"rotation": [-21, -17, 7], "translation": [-0.033, 0.097, 0.167]},
        "LeftHand": {"translation": [0.108, 0.086, 0.093]},
        "RightHand": {"translation": [-0.113, 0.103, 0.084]}
    }, {
        "Waist": {"rotation": [9, 0, -4], "translation": [0, 0.044, 0]},
        "Brow": {"rotation": [1, 0, 6], "translation": [0, -0.008, 0.012]},
        "LeftFoot": {"rotation": [14, 0, 5], "translation": [0.065, 0.036, -0.086]},
        "RightFoot": {"rotation": [-11, -7, 0], "translation": [-0.036, -0.022, 0.118]},
        "LeftHand": {"translation": [0.124, 0.17, 0.042]},
        "RightHand": {"translation": [-0.126, 0.116, 0.066]}
    }, {}], 1 / 12)
