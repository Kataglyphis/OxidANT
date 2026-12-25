"""The f64 model of screen_reflection.slang, with clip y down as box_cull's: a mirrored ray over a pyramid of depths."""
import math
from collections.abc import Callable, Sequence
from dataclasses import dataclass

from shader_model import (
    Model,
    Num,
    Real,
    Vec,
    below,
    clamp,
    dot,
    real,
    rmax,
    rmin,
    saturate,
    visit,
)

SSR_THICKNESS = 0.03
SSR_OWN_SURFACE = 0.002
SSR_NUDGE = 0.01
SSR_DRIFT = 1e-5
SSR_ENDLESS = 1e9
SSR_EDGE = 0.1
SSR_ROUGHNESS_FADE = 0.25
SSR_FACING = 0.2
SSR_LOBE = 3.4

Pixel = tuple[int, int]
Depths = Callable[[Pixel, int], Real]


@dataclass
class Ray:
    start: Vec
    step: Vec
    reach: Real


def ssr_level_size(size: Pixel, level: int) -> Pixel:
    return max(size[0] >> level, 1), max(size[1] >> level, 1)


def ssr_last_source(texel: Pixel, size: Pixel, source: Pixel) -> Pixel:
    def last(at: int, side: int, source_side: int) -> int:
        if at + 1 >= side:
            if source_side - 1 > at * 2 + 1:
                visit("an odd side's last texel")
            return source_side - 1
        return min(at * 2 + 1, source_side - 1)

    return last(texel[0], size[0], source[0]), last(texel[1], size[1], source[1])


def sign(x: Real) -> float:
    return float((x.v > 0.0) - (x.v < 0.0))


def ssr_texel(ray: Ray, t: Num, size: Pixel, level: int) -> Pixel:
    count, found = ssr_level_size(size, level), []
    for axis in range(2):
        at = ray.start.c[axis] + ray.step.c[axis] * t + real(SSR_NUDGE) * sign(ray.step.c[axis])
        if 0.0 < at.v < size[axis]:
            Model.margins.append(("a pixel's edge", abs(at.v - round(at.v)) / max(1.0, at.v)))
        pixel = min(max(math.floor(at.v), 0), size[axis] - 1)
        found.append(min(pixel >> level, count[axis] - 1))
    return found[0], found[1]


def ssr_way(border: Num, start: Real, step: Real) -> Real:
    if step.v == 0.0:
        visit("along a side")
        return real(SSR_ENDLESS)
    return (real(border) - start) / step


def length(v: Vec) -> Real:
    return Real(math.sqrt(dot(v, v).v))


def ssr_ray(origin: Vec, way: Vec, size: Pixel) -> Ray:
    ndc = origin.xyz / origin.w
    off = way.xyz - ndc * way.w
    uv = ndc.xy * 0.5 + 0.5
    across = [(((ndc.c[k] + off.c[k]) * 0.5 + 0.5) - uv.c[k]) * float(size[k]) for k in range(2)]
    widest = Real(max(abs(c.v) for c in across))
    start = Vec(uv.x * float(size[0]), uv.y * float(size[1]), ndc.z)
    if not below(length(way) * 1e-4, widest, "a ray along the view"):
        visit("a ray along the view")
        return Ray(start, Vec(0.0, 0.0, 0.0), real(0.0))
    step = Vec(*(0.0 if abs(c.v) < SSR_DRIFT * widest.v else c for c in across), off.z) / widest
    border = rmin(*(ssr_way(float(size[k]) if step.c[k].v > 0.0 else 0.0, start.c[k], step.c[k]) for k in range(2)))
    reach = border
    if step.z.v > 0.0:
        reach = rmin(reach, (1.0 - start.z) / step.z)
        if reach.v < border.v:
            visit("to the near plane")
    if way.w.v > 0.0:
        reach = rmin(reach, widest / way.w)
        if reach.v < border.v:
            visit("into the distance")
    if reach.v == border.v:
        visit("to the picture's border")
    return Ray(start, step, rmax(reach, 0.0))


def ssr_leaves(ray: Ray, texel: Pixel, size: Pixel, level: int) -> Real:
    count, ways = ssr_level_size(size, level), []
    for axis in range(2):
        low = texel[axis] << level
        high = size[axis] if texel[axis] + 1 >= count[axis] else low + (1 << level)
        step = ray.step.c[axis]
        ways.append(ssr_way(float(high if step.v > 0.0 else low), ray.start.c[axis], step))
    return rmin(ways[0], ways[1])


def ssr_plane(inv_view_proj: Sequence[Vec], position: Vec, n: Vec) -> Vec:
    plane = Vec(*n.c, -dot(n, position))
    return Vec(*(dot(plane, Vec(*(row.c[k] for row in inv_view_proj))) for k in range(4)))


def ssr_rise(plane: Vec, uv: Vec, depth: Real) -> Real:
    return dot(plane, Vec(uv.x * 2.0 - 1.0, uv.y * 2.0 - 1.0, depth, 1.0))


def ssr_back(depth: Real, infinity: Real) -> Real:
    return infinity + (depth - infinity) / (real(1.0) + SSR_THICKNESS)


def farther(a: Real, b: Real, label: str) -> bool:
    """`a < b` for two depths, whose rounding goes with their size."""
    Model.margins.append((label, abs(a.v - b.v) / max(abs(a.v), abs(b.v), 1e-6)))
    return a.v < b.v


def ssr_march(depths: Depths, size: Pixel, levels: int, ray: Ray, plane: Vec, infinity: Real,
              steps: int) -> tuple[Vec, Real]:
    level = 0
    t = ssr_leaves(ray, ssr_texel(ray, 0.0, size, 0), size, 0)
    for _ in range(steps):
        # The walk's last way ends at the reach itself, on every device.
        if t.v == ray.reach.v or ray.reach.v == 0.0 or not below(t, ray.reach, "the ray's end"):
            break
        texel = ssr_texel(ray, t, size, level)
        ahead = rmax(rmin(ssr_leaves(ray, texel, size, level), ray.reach), t)
        enters, leaves = ray.start.z + ray.step.z * t, ray.start.z + ray.step.z * ahead
        nearest = depths(texel, level)
        if farther(nearest, rmin(enters, leaves), "before a texel"):
            t, level = ahead, min(level + 1, levels - 1)
            continue
        falls = clamp((nearest - ray.start.z) / ray.step.z, t, ahead) if enters.v > nearest.v else t
        if level > 0:
            t, level = falls, level - 1
            continue
        back = ssr_back(nearest, infinity)
        met = rmin(rmax(enters, leaves), nearest)
        uv = Vec(*(real(float(texel[k]) + 0.5) / float(size[k]) for k in range(2)))
        if nearest.v <= 0.0:
            visit("the sky")
        elif not farther(back, met, "a surface's back"):
            visit("behind")
        elif not below(SSR_OWN_SURFACE, ssr_rise(plane, uv, nearest), "over the mirror's plane"):
            visit("the mirror itself")
        else:
            share = saturate(2.0 * (met - back) / (nearest - back))
            visit("a hit" if share.v == 1.0 else "just behind")
            return ray.start + ray.step * falls, share
        t = ahead
    else:
        visit("no steps left")
    return ray.start, real(0.0)


def ssr_roughness_share(roughness: Real, limit: Real) -> Real:
    return saturate((limit - roughness) / rmax(limit * SSR_ROUGHNESS_FADE, 1e-4))


def ssr_hit_share(uv: Vec, facing: Real) -> Real:
    inside = [saturate(rmin(c, 1.0 - c) / SSR_EDGE) for c in uv.c]
    return inside[0] * inside[1] * saturate(facing / SSR_FACING)


def ssr_level(roughness: Real, run: Real, pixel: Real) -> Real:
    return Real(math.log2(rmax(roughness * roughness * SSR_LOBE * run / rmax(pixel, 1e-6), 1.0).v))
