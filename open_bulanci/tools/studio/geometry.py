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
    if index is None or not 0 <= index < len(model.accessors):
        raise ValueError(f"invalid GLB accessor {index}")
    access = model.accessors[index]
    if access.sparse or access.bufferView is None or not 0 <= access.bufferView < len(model.bufferViews):
        raise ValueError(f"expected a dense GLB accessor at {index}")
    view = model.bufferViews[access.bufferView]
    dtype = {gltf.FLOAT: "<f4", gltf.UNSIGNED_SHORT: "<u2", gltf.UNSIGNED_INT: "<u4",
             gltf.UNSIGNED_BYTE: "u1"}.get(access.componentType)
    columns = {"SCALAR": 1, "VEC2": 2, "VEC3": 3, "VEC4": 4, "MAT4": 16}.get(access.type)
    if dtype is None or not columns:
        raise ValueError(f"unsupported GLB accessor format at {index}")
    blob = model.binary_blob()
    begin = view.byteOffset or 0
    offset = access.byteOffset or 0
    component = np.dtype(dtype).itemsize
    width = component * columns
    stride = view.byteStride or width
    if (view.buffer != 0 or not blob or begin < 0 or begin + view.byteLength > len(blob)
            or offset < 0 or access.count < 1 or stride < width or stride % component
            or offset + (access.count - 1) * stride + width > view.byteLength):
        raise ValueError(f"invalid GLB buffer range for accessor {index}")
    return np.ndarray((access.count, columns), dtype=dtype, offset=begin + offset,
                      buffer=blob, strides=(stride, component)).copy()


def mesh(model, shape=0):
    primitive = model.meshes[shape].primitives[0]
    fields = primitive.attributes
    return Mesh(
        read(model, fields.POSITION),
        read(model, fields.NORMAL),
        read(model, fields.TEXCOORD_0),
        read(model, primitive.indices).reshape(-1, 3)
    )
