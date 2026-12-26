"""The reference model of common/bvh_walk.slang: walk_bvh's hit is the best of every triangle tested in turn."""
from collections.abc import Callable, Sequence
from dataclasses import dataclass

import shader_model as sm
from shader_model import Real, Vec, below, cross, dot, real

NO_HIT = 0xFFFFFFFF
FAR = 3.0e38
EXIT_SCALE = 1.000001


@dataclass
class Hit:
    t: Real
    instance: int
    triangle: int
    barycentrics: Vec


@dataclass
class Ray:
    origin: Vec
    direction: Vec
    tmin: Real
    tmax: Real


def nudge(c: Real) -> Real:
    if abs(c.v) > sm.f32(1e-30):
        return c
    sm.visit("zero component")
    return real(-1e-30 if c.v < 0.0 else 1e-30)


def safe_inverse(d: Vec) -> Vec:
    return Vec(*(1.0 / nudge(c) for c in d.c))


def box_entry(lo: Vec, hi: Vec, origin: Vec, inv: Vec, tmin: Real, tmax: Real) -> Real:
    ends = [(a, b) if a.v < b.v else (b, a) for a, b in zip(((lo - origin) * inv).c, ((hi - origin) * inv).c, strict=True)]
    enter = max((*(near for near, _ in ends), tmin), key=lambda x: x.v)
    leave = min((*(far for _, far in ends), tmax), key=lambda x: x.v) * EXIT_SCALE
    if below(leave, enter, "box edge"):
        sm.visit("box missed")
        return real(FAR)
    return enter


def longest_axis(d: Vec) -> int:
    x, y, z = (abs(c.v) for c in d.c)
    if z >= x and z >= y:
        return 2
    return 0 if x >= y else 1


def axis_last(v: Vec, axis: int) -> Vec:
    return (v.yzx, v.zxy, v)[axis]


def ray_slant(d: Vec, axis: int) -> Vec:
    along = axis_last(d, axis)
    steep = 1.0 / nudge(along.z)
    return Vec(along.x * steep, along.y * steep, steep)


def seen_corner(p: Vec, o: Vec, slant: Vec, axis: int) -> Vec:
    c = axis_last(p - o, axis)
    return Vec(c.x - slant.x * c.z, c.y - slant.y * c.z, c.z * slant.z)


def edge_side(a: Vec, b: Vec) -> Real:
    turned = (b.x.v, b.y.v) < (a.x.v, a.y.v)
    first, last = (b, a) if turned else (a, b)
    area = first.x * last.y - first.y * last.x
    if area.v == 0.0:
        sm.visit("on an edge")
        area = real(1e-30)
    else:
        below(area, 0.0, "an edge")
    return -area if turned else area


def intersect_triangle(o: Vec, d: Vec, corners: Sequence[Vec]) -> Vec:
    axis = longest_axis(d)
    sm.visit(f"axis {axis}")
    slant = ray_slant(d, axis)
    a, b, c = (seen_corner(p, o, slant, axis) for p in corners)
    w = Vec(edge_side(b, c), edge_side(c, a), edge_side(a, b))
    if not (min(x.v for x in w.c) > 0.0 or max(x.v for x in w.c) < 0.0):
        sm.visit("missed")
        return Vec(-1.0, 0.0, 0.0)
    inv = 1.0 / (w.x + w.y + w.z)
    return Vec(dot(w, Vec(a.z, b.z, c.z)) * inv, w.y * inv, w.z * inv)


def trace_closer(t: Real, instance: int, triangle: int, best: Hit) -> bool:
    if t.v == best.t.v:
        sm.visit("tie")
        return (instance, triangle) < (best.instance, best.triangle)
    return below(t, best.t, "a distance against the best one")


def trace_miss(tmax: Real) -> Hit:
    return Hit(tmax, NO_HIT, 0, Vec(0.0, 0.0))


# An instance's ray in its own space, and a mesh's triangle: its corners, and whether it lets a hit on that side through.
Enter = Callable[[Ray], tuple[Vec, Vec]]
Triangle = tuple[Sequence[Vec], Callable[[Vec, bool], bool]]


def walk_bvh(instances: Sequence[Enter], mesh: Sequence[Triangle], ray: Ray) -> Hit:
    best = trace_miss(ray.tmax)
    for instance, enter in enumerate(instances):
        origin, direction = enter(ray)
        for triangle, (corners, lets_through) in enumerate(mesh):
            hit = intersect_triangle(origin, direction, corners)
            if below(hit.x, ray.tmin, "tmin") or not trace_closer(hit.x, instance, triangle, best):
                continue
            normal = cross(corners[1] - corners[0], corners[2] - corners[0])
            if lets_through(hit.yz, dot(normal, direction).v < 0.0):
                sm.visit("let through")
                continue
            best = Hit(hit.x, instance, triangle, hit.yz)
    return best
