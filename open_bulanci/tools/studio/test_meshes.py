import contextlib
import io
import json
from pathlib import Path
import struct
from tempfile import TemporaryDirectory
import unittest

import numpy as np
import pygltflib as gltf

import meshes
from rig import bind, Export
from scenery import VERTEX, WINDOW


def model():
    scene = Export()
    doc = scene.model
    points = [[0, 0, 0], [1, 0, 0], [0, 1, 1]]
    normals = np.tile([0, -0.707107, 0.707107], (3, 1))
    attr = gltf.Attributes(POSITION=scene.attribute(points, "VEC3"),
                           NORMAL=scene.attribute(normals, "VEC3"),
                           TEXCOORD_0=scene.attribute([[0, 1], [1, 1], [0, 0]], "VEC2"))
    primitive = gltf.Primitive(attributes=attr, material=scene.material("bulb", [1, 0, 0], 0))
    doc.meshes = [gltf.Mesh(primitives=[primitive])]
    doc.nodes = [gltf.Node(children=[1], translation=[3, 4, 5]),
                 gltf.Node(mesh=0, scale=[-2, 1, 3]),
                 gltf.Node(mesh=0)]
    doc.scenes = [gltf.Scene(nodes=[0])]
    doc.set_binary_blob(bytes(scene.content))
    return scene


def unpack(data):
    magic, count, n = struct.unpack_from("<4sII", data)
    if magic != b"OBMS" or len(data) != 12 + count * VERTEX.itemsize + n * 4:
        raise ValueError("broken OBMS file")
    vertices = np.frombuffer(data, dtype=VERTEX, offset=12, count=count)
    indices = np.frombuffer(data, dtype="<u4", offset=12 + count * VERTEX.itemsize)
    return vertices, indices.reshape(-1, 3)


class MeshImport(unittest.TestCase):
    def test_sculpted_surfaces_keep_their_colors_winding_and_uvs(self):
        art = meshes.ROOT / "content/meshes"
        for key, path in meshes.sources(meshes.ROOT / "tools/studio/meshes").items():
            with self.subTest(name=key):
                vertices, triangles = unpack((art / f"{key}.obms").read_bytes())
                descriptor = path.with_suffix(".mesh.json")
                settings = json.loads(descriptor.read_text()) if descriptor.is_file() else {}
                definitions = settings.get("materials", {})
                mapped = np.zeros(len(vertices), dtype=bool)
                for name, material in definitions.items():
                    mask = vertices["surface"] == meshes.MATERIALS[material["surface"]]
                    if "color" in material:
                        mask &= (vertices["color"][:, :3] == material["color"]).all(axis=1)
                    if material["surface"] != "Breeze":
                        mask &= vertices["color"][:, 3] == (0 if material.get("tint") else 255)
                    self.assertTrue(mask.any(), name)
                    mapped |= mask
                if definitions:
                    self.assertTrue(mapped.all())
                self.assertFalse(np.ptp(vertices["surface"][triangles], axis=1).any())
                a, b, c = vertices["pos"][triangles].transpose(1, 0, 2)
                normals = vertices["normal"][triangles].mean(axis=1)
                self.assertTrue(((np.cross(b - a, c - a) * normals).sum(axis=1) > 0).all())
                a, b, c = vertices["uv"][triangles].transpose(1, 0, 2)
                area = np.linalg.det(np.stack([b - a, c - a], axis=-1))
                self.assertTrue((abs(area) > 1e-10).all())

    def test_cloth_weights_follow_source_heights_before_mesh_transform(self):
        doc = model().model
        cloth = {"surface": "Breeze", "wind": [4, 5]}
        options = {"materials": {"bulb": cloth}, "scale": 3, "pivot": "bottom_center"}
        for wind, low, high in (([4, 5], 255, 0), ([3, 5], 128, 0), ([4.25, 4.75], 255, 0),
                                ([5, 4], 0, 255), ([4, 6], 255, 128)):
            cloth["wind"] = wind
            data, _ = unpack(meshes.encode(doc, options))
            self.assertTrue((data["surface"] == 89).all())
            expected = np.where(data["pos"][:, 2] == 0, low, high)
            np.testing.assert_array_equal(data["color"][:, 3], expected)
        for wind in (None, [5], [5, 5], [4, float("inf")]):
            cloth["wind"] = wind
            with self.assertRaisesRegex(ValueError, "wind heights"):
                meshes.encode(doc, options)
        cloth["wind"] = [4, 5]
        cloth["tint"] = True
        with self.assertRaisesRegex(ValueError, "tint"):
            meshes.encode(doc, options)
        cloth["surface"] = "Paint"
        with self.assertRaisesRegex(ValueError, "Breeze"):
            meshes.encode(doc, options)

    def test_ungrouped_mesh_receives_a_root_and_keeps_its_bind_pose(self):
        source = model()
        doc = source.model
        doc.nodes = [gltf.Node(mesh=0, translation=[3, 5, 6])]
        doc.meshes[0].primitives[0].indices = source.attribute([0, 1, 2], "SCALAR", gltf.UNSIGNED_INT,
                                                             gltf.ELEMENT_ARRAY_BUFFER)
        with TemporaryDirectory() as work:
            path = Path(work) / "standalone.glb"
            source.save(path)
            bound = bind(path)
            bound.save(Path(work) / "bound.glb")
            self.assertEqual(len(bound.model.skins[0].joints), 1)
            self.assertEqual(meshes.encode(bound.model), meshes.encode(doc))

    def test_accessors_cannot_read_into_an_adjacent_buffer_view(self):
        doc = model().model
        doc.accessors[0].byteOffset = 4
        with self.assertRaisesRegex(ValueError, "buffer range"):
            meshes.encode(doc)

    def test_active_scene_nodes_and_mirrored_nonuniform_normals(self):
        data, triangles = unpack(meshes.encode(model().model))
        self.assertEqual(len(triangles), 1)
        np.testing.assert_array_equal(data["pos"].min(axis=0), [1, -8, 4])
        np.testing.assert_array_equal(data["pos"].max(axis=0), [3, -5, 5])
        self.assertEqual(len(np.unique(data["uv"], axis=0)), 3)
        face = triangles[0]
        a, b, c = data["pos"][face]
        normal = np.cross(b - a, c - a)
        normal /= np.linalg.norm(normal)
        np.testing.assert_allclose(data["normal"], np.broadcast_to(normal, (3, 3)), atol=1e-6)

    def test_nested_source_registers_without_code_or_manifest_entries(self):
        with TemporaryDirectory() as work:
            root = Path(work)
            folder = root / "sources/factory"
            folder.mkdir(parents=True)
            model().save(folder / "brass-stud.glb")
            options = {"pivot": "bottom_center", "scale": [1, 2, 3],
                       "materials": {"bulb": {"surface": "Window", "color": [193, 104, 35], "tint": True}}}
            (folder / "brass-stud.mesh.json").write_text(json.dumps(options))
            with contextlib.redirect_stdout(io.StringIO()):
                meshes.compile_meshes(folder.parent, root / "assets", root / "work", None)
            data, _ = unpack((root / "assets/factory/brass-stud.obms").read_bytes())
            np.testing.assert_array_equal(data["pos"].min(axis=0), [-1, -3, 0])
            np.testing.assert_array_equal(data["pos"].max(axis=0), [1, 3, 3])
            self.assertTrue((data["surface"] == WINDOW).all())
            self.assertTrue((data["color"] == [193, 104, 35, 0]).all())
            for name in ("Brass-Stud.sculta", "brass-stud.sculta"):
                alternative = folder / name
                alternative.touch()
                with self.assertRaisesRegex(ValueError, "share identifier"):
                    meshes.sources(folder.parent)
                alternative.unlink()

    def test_bad_material_and_recursive_nodes_are_rejected(self):
        doc = model().model
        with self.assertRaisesRegex(ValueError, "surface"):
            meshes.encode(doc, {"materials": {"bulb": {"surface": "Missing"}}})
        doc.nodes[1].children = [0]
        with self.assertRaisesRegex(ValueError, "repeated"):
            meshes.encode(doc)

    def test_bind_pose_of_studio_assets_retains_all_material_primitives(self):
        doc = gltf.GLTF2().load_binary(str(meshes.ROOT / "assets/studio/models/pillow.glb"))
        data, triangles = unpack(meshes.encode(doc))
        self.assertTrue(np.isfinite(data["pos"]).all())
        self.assertTrue((triangles < len(data)).all())
        self.assertGreater(len(np.unique(data["color"], axis=0)), 20)
        self.assertGreater(len(triangles), 1000)
