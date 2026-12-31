"""The f64 model of traced_occlusion.slang over traced_occlusion_test.slang's scene: a pixel's rays, and their mean over frames."""
import math
from collections.abc import Sequence
from dataclasses import dataclass, replace

import shader_model_denoise as sd
import shader_model_estimator as se
import shader_model_gtao as sg
import shader_model_shadow as ss
from shader_model import Num, Real, Vec, below, dot, normalize, real, rmax, visit

SURFACE_OFFSET = 1e-4
OFFSET = 2e-4
KEPT_STILL = 255.0
SETTLES = 32
KEPT_CHANGED = 8.0
SAME_PLACE = 0.01
FARTHEST = 1e4


@dataclass
class Frame:
    size: Sequence[int]
    rays: int
    first: int
    changed: int
    sun: Vec
    reach: Real
    infinity: Real
    last_clip: Sequence[Vec]
    has_last: bool


@dataclass
class Wall:
    """A plane that stops what runs against its normal: xyz and its distance from the origin."""

    plane: Vec

    def nearest(self, origin: Vec, direction: Vec, reach: Num) -> Real:
        towards = dot(self.plane.xyz, direction)
        if not below(towards, 0.0, "along the wall"):
            return real(reach)
        along = (self.plane.w - dot(self.plane.xyz, origin)) / towards
        met = below(0.0, along, "the wall behind the point") and below(along, reach, "the reach")
        visit("the wall is met" if met else "the wall is missed")
        return along if met else real(reach)

    def blocked(self, origin: Vec, direction: Vec) -> bool:
        return self.nearest(origin, direction, FARTHEST).v < FARTHEST


@dataclass
class Seen:
    """The depth of a flat surface, `behind` times as great from column `edge` on; its eye looks along -z."""

    size: Sequence[int]
    flat: Vec
    edge: int
    behind: Real
    eye: Vec

    def depth(self, x: int, y: int) -> Real:
        if not (0 <= x < self.size[0] and 0 <= y < self.size[1]):
            visit("past the picture's rim")
            return Real(sg.NO_TEXEL)
        shown = self.flat.x + self.flat.y * float(x) + self.flat.z * float(y)
        return shown * self.behind if x >= self.edge else shown

    def position(self, x: int, y: int, depth: Real) -> Vec:
        return self.eye + Vec(0.05 * Real(float(x - 8)), 0.05 * Real(float(8 - y)), -1.0) / depth


def noisy(frame: Frame) -> list[bool]:
    return [frame.sun.w.v > 0.0, frame.reach.v > 0.0]


def sample(wall: Wall, origin: Vec, normal: Vec, frame: Frame, pixel_index: int, index: int) -> Vec:
    rng = se.path_rng_seed(pixel_index, index)
    at_sun, rng = se.rng_next_pair(rng)
    at_sky, rng = se.rng_next_pair(rng)
    sun, sky = Real(1.0), Real(1.0)
    if frame.sun.w.v >= 0.0:
        l = ss.sun_disk_direction(frame.sun.xyz, frame.sun.w, ss.unit_disk_point(at_sun))
        if not below(0.0, dot(normal, l), "the surface's own shadow"):
            visit("turned away from the sun")
            sun = Real(0.0)
        elif wall.blocked(origin, l):
            visit("in the shadow")
            sun = Real(0.0)
        else:
            visit("in the sun")
    else:
        visit("no traced shadows")
    if frame.reach.v > 0.0:
        found = wall.nearest(origin, normalize(se.cosine_direction(normal, at_sky)), frame.reach)
        sky = 1.0 - sg.falloff(found, frame.reach)
    else:
        visit("no traced occlusion")
    return Vec(sun, sky)


def found(wall: Wall, seen: Seen, frame: Frame, x: int, y: int) -> tuple[Vec, Vec]:
    depth = seen.depth(x, y)
    if depth.v <= 0.0:
        visit("the sky")
        return Vec(1.0, 1.0), Vec(0.0, 0.0, 1.0)
    p = seen.position(x, y, depth)
    n = sg.surface_normal(seen.depth, seen.position, (x, y), depth, sg.nearness(depth, frame.infinity), seen.eye)
    origin = p + n * (SURFACE_OFFSET + OFFSET * sg.length(p - seen.eye))
    total = Vec(0.0, 0.0)
    for i in range(max(frame.rays, 1)):
        total = total + sample(wall, origin, n, frame, y * frame.size[0] + x, frame.first + i)
    return total / float(max(frame.rays, 1)), n


def kept(x: int, y: int, place: Vec, frames_since_change: int) -> float:
    if frames_since_change < SETTLES:
        visit("just changed")
        return KEPT_CHANGED
    off = [Real(abs((c - (float(t) + 0.5)).v)) for c, t in zip(place.c, (x, y), strict=True)]
    still = below(rmax(*off), SAME_PLACE, "the same place")
    visit("a still view" if still else "a moved view")
    return KEPT_STILL if still else sd.KEPT


def joined(now: sd.Wall, last: sd.Wall, x: int, y: int, frame: Frame, share: int) -> sd.Light:
    if not noisy(frame)[share]:
        visit("a share without noise")
        return now.light(x, y)
    place = sd.place(frame.last_clip, now.surface(x, y).position, frame.size)
    shown = now.light(x, y).light.x
    o = sd.begun(now, x, y, Vec(shown, shown * shown), last, place, frame.has_last, kept(x, y, place, frame.changed))
    whole = math.floor(o.samples.v + 0.5)
    below(o.samples, whole - 0.5, "the count's rounding")
    below(o.samples, whole + 0.5, "the count's rounding")
    return replace(o, samples=Real(float(whole)))
