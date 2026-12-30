import numpy as np
from PIL import Image
from scipy import ndimage

import raster
from shape import unit


def fade(value, low, high):
    q = np.clip((value - low) / (high - low), 0, 1)
    return q * q * (3 - 2 * q)


def extend(data, valid):
    if not valid.any():
        raise ValueError("No visible texels")
    nearest = ndimage.distance_transform_edt(~valid, return_distances=False, return_indices=True)
    return data[tuple(nearest)]


def sample(data, xy):
    horizontal, vertical = xy.T
    return np.stack([
        ndimage.map_coordinates(channel, (vertical, horizontal), order=1, mode="nearest")
        for channel in np.moveaxis(data, 2, 0)
    ], axis=1)


def wrap_eyes(x, y, z):
    side = np.abs(x)
    brow = fade(y, 0.37, 0.47) * (1 - fade(y, 0.616, 0.749))
    temple = np.maximum(0, side - 0.055)
    recession = np.maximum(0, 0.156 - z)
    arc = (0.32 * recession - 0.48 * temple) * brow * fade(side, 0.05, 0.23)
    lid = fade(side, 0.032, 0.089) * fade(y, 0.333, 0.448) * (1 - fade(y, 0.61, 0.67))
    lift = np.clip(0.566 - y, -0.028, 0.12) * 0.43 * lid
    return x + np.sign(x) * arc, y + lift, brow * fade(z, -0.063, -0.016)


class Turnaround:
    def __init__(self, path):
        self.views = []
        sheet = np.array(Image.open(path / "turn.png").convert("RGB"), np.float32)
        parts = np.array(Image.open(path / "parts.png").convert("RGB"), np.float32) / 255
        depth = np.array(Image.open(path / "depth.png").convert("L"), np.float32)
        if sheet.shape[:2] != (1024, 1024) or parts.shape != sheet.shape or depth.shape != sheet.shape[:2]:
            raise ValueError("The four-view turnaround, segmentation and depth sheets must each be 1024×1024")
        for index in range(4):
            y, x = divmod(index, 2)
            cell = np.s_[512*y:512*y+512, 512*x:512*x+512]
            mask = parts[cell]
            valid = ndimage.binary_erosion(mask.max(axis=-1) > 0.6, iterations=4)
            color = extend(sheet[cell], valid)
            region = extend(mask, valid)
            red, green, blue = np.moveaxis(region, 2, 0)
            cloth = red * (1 - green) * (1 - blue)
            field = ndimage.gaussian_filter(extend(depth[cell], valid), 2)
            dy, dx = np.gradient(field)
            view = np.dstack((color, cloth, -dx, dy))
            gloves = (green > 0.6) & (blue < 0.5)
            buttons = (blue > 0.6) & (green < 0.5) & (red < 0.5)
            replace = np.ones(valid.shape, bool) if index else gloves | buttons
            plain = valid & ndimage.binary_erosion(cloth > 0.8, iterations=10)
            clean = ndimage.gaussian_filter(extend(view, plain), (3.5, 3.5, 0))
            blend = ndimage.gaussian_filter(ndimage.binary_dilation(replace, iterations=6).astype(float), 1.5)
            view += (clean - view) * blend[..., None]
            self.views.append(view)

    def transfer(self, positions):
        x, y, z = positions.T
        front = z > -0.07
        left = x > 0
        face_u, face_v, brow = wrap_eyes(x, y, z)
        atlas = np.zeros((len(positions), self.views[0].shape[-1]))
        profile = np.zeros_like(atlas)
        for index, mask in enumerate((front, left, ~front, ~left)):
            u = (face_u, -z, -x, z)[index][mask]
            if index % 2:
                target = profile
                h = 228 if index == 1 else 284
                screen = np.column_stack((u * 420 + h, 470 - 420 * y[mask]))
            else:
                target = atlas
                v = face_v if index == 0 else y
                screen = np.column_stack((u * 408 + 256, 463 - 405 * v[mask]))
            target[mask] = sample(self.views[index], screen)
        face_weight = fade(np.abs(z + 0.072), 0.035, 0.16)
        face_weight = np.maximum(face_weight, 1 - fade(np.abs(x), 0.16, 0.35))
        face_weight = np.maximum(face_weight, brow)
        data = profile + (atlas - profile) * face_weight[:, None]
        albedo = data[:, :3].copy()
        mask = data[:, 3:4]
        neutral = albedo.mean(axis=1, keepdims=True) * 1.045
        albedo += (neutral - albedo) * mask * 0.88
        albedo = np.clip((albedo - 164) * 1.085 + 159, 0, 255)
        slope = np.clip(data[:, 4:6] / 3.2, -1, 1)
        slope[:, 0] *= np.where(front, 1, -1)
        front_detail = np.column_stack((slope[:, 0], slope[:, 1], np.zeros_like(x)))
        side_detail = np.column_stack((np.zeros_like(x), slope[:, 1], profile[:, 4] * np.where(left, -1, 1) / 3.2))
        modulation = side_detail + (front_detail - side_detail) * face_weight[:, None]
        return albedo, mask, np.clip(modulation, -1, 1)

    def texture(self, shape, size=768):
        uv = np.column_stack((shape.uv * size, np.zeros(len(shape.uv))))
        depth, grid = raster.render((size, size), uv, shape.triangles, shape.positions)
        coverage = np.isfinite(depth)
        image = np.zeros((size, size, 4), dtype=np.uint8)
        colors, tint, _ = self.transfer(grid[coverage])
        image[coverage] = np.round(np.column_stack((colors, tint * 255)))
        return extend(image, coverage)

    def shade(self, mesh):
        _, _, bump = self.transfer(mesh.positions)
        tangent = bump - mesh.normals * np.sum(bump * mesh.normals, axis=-1, keepdims=True)
        return unit(mesh.normals + tangent * 0.29)
