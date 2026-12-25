"""The f64 model of box_cull.slang: a box against a plane, and against a pyramid of the farthest depths."""
from collections.abc import Sequence
from dataclasses import dataclass

from shader_model import (
    Model,
    Num,
    Real,
    Vec,
    below,
    dot,
    mul_mat_vec,
    real,
    rmax,
    rmin,
    visit,
)

PLANE_TOLERANCE = 1e-4
MIN_NORMAL_LENGTH_SQUARED = 1e-16
HI_Z_MARGIN = 1e-5
SMALLEST_W = 1e-20
NEAR_DEPTH = 1.0
FAR_DEPTH = 0.0

Pixel = tuple[int, int]


@dataclass
class Footprint:
    lo: Pixel
    hi: Pixel
    nearest: Real
    bounded: bool


def box_known(lo: Vec, hi: Vec) -> bool:
    known = all(a.v <= b.v for a, b in zip(lo.c, hi.c, strict=True))
    if not known:
        visit("unknown bounds")
    return known


def box_outside_plane(plane: Vec, lo: Vec, hi: Vec) -> bool:
    if dot(plane.xyz, plane.xyz).v < MIN_NORMAL_LENGTH_SQUARED:
        visit("a plane without a normal")
        return False
    p = Vec(*(h if n.v >= 0.0 else low for n, low, h in zip(plane.xyz.c, lo.c, hi.c, strict=True)))
    outside = below(dot(plane.xyz, p) + plane.w, -PLANE_TOLERANCE, "a plane's tolerance")
    visit("outside a plane" if outside else "inside a plane")
    return outside


def hi_z_size(depth: Pixel, level: int) -> Pixel:
    return max(depth[0] >> (level + 1), 1), max(depth[1] >> (level + 1), 1)


def hi_z_last_source(texel: Pixel, size: Pixel, source: Pixel) -> Pixel:
    def last(at: int, side: int, source_side: int) -> int:
        if at + 1 >= side:
            if source_side - 1 > at * 2 + 1:
                visit("an odd side's last texel")
            return source_side - 1
        return min(at * 2 + 1, source_side - 1)

    return last(texel[0], size[0], source[0]), last(texel[1], size[1], source[1])


def hi_z_texel(pixel: Pixel, depth: Pixel, level: int) -> Pixel:
    size = hi_z_size(depth, level)
    if pixel[0] >> (level + 1) >= size[0] or pixel[1] >> (level + 1) >= size[1]:
        visit("a pixel past the last pair")
    return min(pixel[0] >> (level + 1), size[0] - 1), min(pixel[1] >> (level + 1), size[1] - 1)


def pixel_of(uv: Num, side: int) -> int:
    """The pixel a clamped uv falls into; a uv on a pixel's edge would leave the pixel to a device's rounding."""
    at = real(uv) * float(side)
    if 0.0 < at.v < side:
        Model.margins.append(("a pixel's edge", abs(at.v - round(at.v)) / max(1.0, at.v)))
    return min(int(at.v), side - 1)


def hi_z_footprint(rows: Sequence[Vec], lo: Vec, hi: Vec, depth: Pixel) -> Footprint:
    bounded, nearest = box_known(lo, hi), real(FAR_DEPTH)
    uv_lo, uv_hi = [real(1.0), real(1.0)], [real(0.0), real(0.0)]
    for corner in range(8):
        # An end stays exact in the kernel's lerp too: its weights are 0 and 1.
        at = Vec(*((hi if corner >> axis & 1 else lo).c[axis] for axis in range(3)), 1.0)
        clip = mul_mat_vec(rows, at)
        if not below(0.0, clip.w, "the camera's plane"):
            visit("behind the camera")
            bounded = False
        w = rmax(clip.w, SMALLEST_W)
        for axis in range(2):
            uv = rmin(rmax(clip.c[axis] / w * 0.5 + 0.5, 0.0), 1.0)
            uv_lo[axis], uv_hi[axis] = rmin(uv_lo[axis], uv), rmax(uv_hi[axis], uv)
        nearest = rmax(nearest, clip.z / w)
    if not bounded:
        return Footprint((0, 0), (depth[0] - 1, depth[1] - 1), real(NEAR_DEPTH), False)
    return Footprint((pixel_of(uv_lo[0], depth[0]), pixel_of(uv_lo[1], depth[1])),
                     (pixel_of(uv_hi[0], depth[0]), pixel_of(uv_hi[1], depth[1])), nearest, True)


def hi_z_level(footprint: Footprint, levels: int) -> int:
    widest = max(footprint.hi[0] - footprint.lo[0], footprint.hi[1] - footprint.lo[1])
    level = 0 if widest < 2 else widest.bit_length() - 1
    if level > levels - 1:
        visit("the last level")
    return min(level, levels - 1)


def hi_z_hides(footprint: Footprint, farthest: Vec) -> bool:
    behind = rmin(rmin(farthest.x, farthest.y), rmin(farthest.z, farthest.w))
    hidden = below(footprint.nearest * (1.0 + real(HI_Z_MARGIN)), behind, "the margin behind a hiding depth")
    if hidden:
        visit("hidden" if footprint.bounded else "no hiding what has no footprint")
    return footprint.bounded and hidden
