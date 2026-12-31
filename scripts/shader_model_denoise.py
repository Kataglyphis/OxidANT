"""The f64 model of denoise.slang: a path tracer's young mean, joined with the last view's and filtered along the surfaces."""
import math
import struct
from collections.abc import Sequence
from dataclasses import dataclass, field, replace

from shader_model import (
    Real,
    Vec,
    below,
    clamp,
    dot,
    each,
    floor,
    lerp,
    mul_mat_vec,
    normalize,
    pow_,
    rmax,
    rmin,
    saturate,
    sqrt,
    visit,
)
from shader_model_post import exp

KEPT = 64.0
FORGOTTEN = 512.0
TRUSTED = 16.0
REACH = 3.0
PLANE = 0.01
LEAST = 0.02


@dataclass
class Surface:
    position: Vec
    normal: Vec
    distance: Real
    hit: bool
    whole: Real = field(default_factory=lambda: Real(1.0))


@dataclass
class Light:
    light: Vec
    variance: Real
    samples: Real


@dataclass
class Wall:
    """denoise_test.slang's MottledWall."""

    extent: Sequence[int]
    edge: int
    sky: int
    normal_near: Vec
    normal_far: Vec
    distances: Vec
    wholes: Vec
    tone: Light
    ripple: Real

    def surface(self, x: int, y: int) -> Surface:
        near = x < self.edge
        distance = self.distances.x if near else self.distances.y
        return Surface(Vec(0.02 * Real(float(x)), 0.02 * Real(float(y)), -distance),
                       self.normal_near if near else self.normal_far, distance, y >= self.sky,
                       self.wholes.x if near else self.wholes.y)

    def light(self, x: int, y: int) -> Light:
        shade = 1.0 + self.ripple * float((5 * x + 3 * y) & 7)
        return Light(self.tone.light * shade, self.tone.variance * (1.0 + 0.25 * Real(float((x + 2 * y) & 3))), self.tone.samples)

    def holds(self, x: int, y: int) -> bool:
        inside = 0 <= x < self.extent[0] and 0 <= y < self.extent[1]
        if not inside:
            visit("past the picture's rim")
        return inside


def dark() -> Light:
    return Light(Vec(0.0, 0.0, 0.0), Real(0.0), Real(0.0))


def surface(rows: Sequence[Vec], ndc: Vec, depth: Real, normal: Vec) -> Surface:
    at = mul_mat_vec(rows, Vec(ndc.x, ndc.y, depth, 1.0))
    hit = depth.v != 0.0
    visit("a surface" if hit else "the sky")
    return Surface(at.xyz / at.w, normal, 1.0 / at.w, hit)


def place(rows: Sequence[Vec], position: Vec, size: Sequence[int]) -> Vec:
    clip = mul_mat_vec(rows, Vec(position.x, position.y, position.z, 1.0))
    if not below(0.0, clip.w, "behind the last eye"):
        visit("behind the last eye")
        return Vec(-1e6, -1e6)
    ndc = clip.xy / clip.w
    return Vec((ndc.x * 0.5 + 0.5) * float(size[0]), (0.5 - ndc.y * 0.5) * float(size[1]))


def half(word: int) -> Real:
    return Real(struct.unpack("<e", struct.pack("<H", word & 0xFFFF))[0])


def unpack_light(words: Sequence[int]) -> Vec:
    deviation = half(words[1] >> 16)
    return Vec(half(words[0]), half(words[0] >> 16), half(words[1]), deviation * deviation)


def unpack_normal(word: int) -> Vec:
    x, y = (Real(float(word >> shift & 0xFFF)) / 2047.0 - 1.0 for shift in (0, 12))
    z = 1.0 - Real(abs(x.v)) - Real(abs(y.v))
    if z.v < 0.0:
        visit("a normal on the octahedron's far half")
    under = rmax(-z, 0.0)
    n = normalize(Vec(x + (under if x.v < 0.0 else -under), y + (under if y.v < 0.0 else -under), z))
    return Vec(n.x, n.y, n.z, float(word >> 24))


def luma(light: Vec) -> Real:
    return dot(light, Vec(0.2126, 0.7152, 0.0722))


def albedo(base: Vec, metallic: Real, reflectance: Vec, fog_left: Vec) -> Vec:
    own = each(lambda c: clamp(c, LEAST, 1.0), base * (1.0 - metallic) + reflectance)
    return Vec(*(lerp(Vec(1.0), Vec(o), left).x for o, left in zip(own.c, fog_left.c, strict=True)))


def light_of(radiance: Vec, base: Vec) -> Vec:
    return radiance / each(lambda c: rmax(c, LEAST), base)


def added(total: Sequence[Vec], radiance: Vec, base: Vec, normal: Vec) -> list[Vec]:
    """The guide's albedo and normal sums with one more sample."""
    there = luma(light_of(radiance, base))
    more = (Vec(base.x, base.y, base.z, there * there), Vec(normal.x, normal.y, normal.z, there))
    return [a + b for a, b in zip(total, more, strict=True)]


def averaged(mean: Sequence[Vec], held: Real, total: Sequence[Vec], samples: float) -> list[Vec]:
    return [(b + a * held) / (held + samples) for a, b in zip(mean, total, strict=True)]


def shown(traced: Vec, depth: Real, base: Vec, light: Vec) -> Vec:
    return traced if depth.v == 0.0 else light * each(lambda c: rmax(c, LEAST), base)


def mean_variance(moments: Vec, samples: Real) -> Real:
    return rmax(moments.y - moments.x * moments.x, 0.0) / rmax(samples, 1.0)


def same_surface(a: Surface, b: Surface) -> Real:
    if not a.hit or not b.hit:
        return Real(0.0)
    facing = saturate(dot(a.normal, b.normal))
    off = Real(abs(dot(a.normal, b.position - a.position).v)) / (PLANE * a.distance)
    return pow_(facing, 64.0) * exp(-off)


def on_plane(centre: Vec, position: Vec, normal: Vec, distance: Real) -> bool:
    return not below(PLANE * distance, Real(abs(dot(normal, centre - position).v)), "off the plane")


def whole(mean_normal: Vec) -> Real:
    return saturate(10.0 * sqrt(dot(mean_normal, mean_normal)) - 9.0)


def same_light(a: Real, b: Real, variance: Real) -> Real:
    return exp(-Real(abs((a - b).v)) / (REACH * sqrt(variance) + 1e-5))


def joined(now: Light, before: Light, most: float = KEPT) -> Light:
    kept = rmin(before.samples, most) * saturate(1.0 - now.samples / FORGOTTEN)
    if kept.v == 0.0:
        visit("nothing left of the views before")
    share = now.samples / rmax(now.samples + kept, 1.0)
    left = 1.0 - share
    return Light(lerp(before.light, now.light, share), share * share * now.variance + left * left * before.variance,
                 now.samples + kept)


def before(last: Wall, at_place: Vec, now: Surface) -> Light:
    at = at_place - 0.5
    corner = each(floor, at)
    for c in at.c:
        below(corner.c[0], c, "the place against its texels") if c is at.c[0] else below(corner.c[1], c, "the place against its rows")
    part = at - corner
    o, total = dark(), Real(0.0)
    for i in range(4):
        dx, dy = i & 1, i >> 1
        x, y = int(corner.x.v) + dx, int(corner.y.v) + dy
        if not last.holds(x, y):
            continue
        weight = (part.x if dx else 1.0 - part.x) * (part.y if dy else 1.0 - part.y)
        weight = weight * same_surface(now, last.surface(x, y))
        tap = last.light(x, y)
        o = Light(o.light + tap.light * weight, o.variance + tap.variance * weight, o.samples + tap.samples * weight)
        total = total + weight
    if below(total, 0.1, "a sliver of the surface"):
        visit("the last view did not see it")
        return dark()
    visit("the last view saw it")
    return Light(o.light / total, o.variance / total, o.samples)


def spread(wall: Wall, x: int, y: int) -> Real:
    centre = wall.surface(x, y)
    moments, total = Vec(0.0, 0.0), Real(0.0)
    for i in range(25):
        tx, ty = x + i % 5 - 2, y + i // 5 - 2
        if not wall.holds(tx, ty):
            continue
        there_at = wall.surface(tx, ty)
        weight = same_surface(centre, there_at) * there_at.whole
        there = luma(wall.light(tx, ty).light)
        moments = moments + Vec(there, there * there) * weight
        total = total + weight
    moments = moments / rmax(total, 1.0)
    return rmax(moments.y - moments.x * moments.x, 0.0)


def steadied(wall: Wall, x: int, y: int) -> Real:
    total, weights = Real(0.0), Real(0.0)
    for i in range(9):
        dx, dy = i % 3 - 1, i // 3 - 1
        if not wall.holds(x + dx, y + dy):
            continue
        weight = Real((2.0 if dx == 0 else 1.0) * (2.0 if dy == 0 else 1.0))
        total = total + wall.light(x + dx, y + dy).variance * weight
        weights = weights + weight
    return total / weights


def filtered(wall: Wall, x: int, y: int, apart: int) -> Light:
    here, centre = wall.surface(x, y), wall.light(x, y)
    if not here.hit:
        visit("the sky is not filtered")
        return centre
    variance, shade = steadied(wall, x, y), luma(centre.light)
    light, spreads, total = Vec(0.0, 0.0, 0.0), Real(0.0), Real(0.0)
    share = (6.0, 4.0, 1.0)
    for i in range(25):
        dx, dy = i % 5 - 2, i // 5 - 2
        tx, ty = x + dx * apart, y + dy * apart
        if not wall.holds(tx, ty):
            continue
        there = wall.light(tx, ty)
        weight = Real(share[abs(dx)] * share[abs(dy)])
        if (dx, dy) != (0, 0):
            around = wall.surface(tx, ty)
            weight = weight * (same_surface(here, around) * around.whole * same_light(shade, luma(there.light), variance))
        light = light + there.light * weight
        spreads = spreads + there.variance * weight * weight
        total = total + weight
    return Light(light / total, spreads / (total * total), centre.samples)


def settled(found: Wall, own: Wall, x: int, y: int) -> Light:
    here, o, mine = found.surface(x, y), found.light(x, y), own.light(x, y)
    if not here.hit:
        return o
    apart, noise = Real(0.0), Real(0.0)
    for i in range(9):
        tx, ty = x + i % 3 - 1, y + i // 3 - 1
        if not found.holds(tx, ty):
            continue
        around, there = found.surface(tx, ty), own.light(tx, ty)
        weight = same_surface(here, around) * around.whole
        off = luma(each(lambda c: rmax(c, -c), there.light - found.light(tx, ty).light))
        apart = apart + off * off * weight
        noise = noise + there.variance * weight
    sure = saturate(1.0 - noise / rmax(apart, 1e-12))
    visit("the pixels know better" if sure.v > 0.0 else "noise explains it")
    if here.whole.v < 1.0:
        visit("another surface shares the pixel")
    sure = rmax(1.0 - here.whole, sure) * (1.0 - 1.0 / rmax(mine.samples, 1.0))
    return replace(o, light=o.light + (mine.light - o.light) * sure)


def begun(now: Wall, x: int, y: int, moments: Vec, last: Wall, at_place: Vec, has_last: bool, most: float = KEPT) -> Light:
    o, here = now.light(x, y), now.surface(x, y)
    if not here.hit:
        return o
    o = replace(o, variance=mean_variance(moments, o.samples))
    if below(o.samples, TRUSTED, "the samples a spread takes"):
        visit("too few samples to trust")
        o = replace(o, variance=rmax(o.variance, spread(now, x, y)))
    if not has_last:
        visit("no last view")
        return o
    return joined(o, before(last, at_place, here), most)


def octahedral(normal: Vec, samples: Real) -> Vec:
    """What packing and unpacking leave of them, but for the rounding."""
    n = normalize(normal)
    return Vec(n.x, n.y, n.z, math.floor(min(samples.v, 255.0)))
