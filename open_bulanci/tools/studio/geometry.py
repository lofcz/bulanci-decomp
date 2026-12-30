from dataclasses import dataclass

import numpy as np
import pygltflib as gltf


@dataclass
class Mesh:
    positions: np.ndarray
    normals: np.ndarray
    uv: np.ndarray
    triangles: np.ndarray


def read(model, index):
    access = model.accessors[index]
    view = model.bufferViews[access.bufferView]
    dtype = {gltf.FLOAT: "<f4", gltf.UNSIGNED_SHORT: "<u2", gltf.UNSIGNED_INT: "<u4",
             gltf.UNSIGNED_BYTE: "u1"}[access.componentType]
    columns = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}[access.type]
    return np.ndarray(
        (access.count, columns),
        dtype=dtype,
        offset=(view.byteOffset or 0) + (access.byteOffset or 0),
        buffer=model.binary_blob(),
        strides=(view.byteStride or np.dtype(dtype).itemsize * columns, np.dtype(dtype).itemsize)
    ).copy()


def mesh(model, shape=0):
    primitive = model.meshes[shape].primitives[0]
    fields = primitive.attributes
    return Mesh(
        read(model, fields.POSITION),
        read(model, fields.NORMAL),
        read(model, fields.TEXCOORD_0),
        read(model, primitive.indices).reshape(-1, 3)
    )
