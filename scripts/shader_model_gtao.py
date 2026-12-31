"""The f64 model of gtao.slang: the light between two horizons, and the filters that keep to one surface."""
import math
from collections.abc import Callable, Sequence
from dataclasses import dataclass, replace

from shader_model import (
    Num,
    Real,
    Vec,
    bayer_rank,
    below,
    clamp,
    cross,
    dot,
    floor,
    normalize,
    real,
    rmax,
    rmin,
    saturate,
    sqrt,
    visit,
)

FALLOFF = 0.615
SURFACE_TOLERANCE = 0.01
NO_TEXEL = 1e6
STEPS = 8
JUMP = 0.3
GAP = 1.5
BODY_RISE = 0.1
BODY_DEPTH = 3.0


def length(v: Vec) -> Real:
    return sqrt(dot(v, v))


def magnitude(x: Real) -> Real:
    return Real(abs(x.v))


def site(texel: list[int], last: list[int]) -> list[int]:
    return [min(2 * t + 1, end) for t, end in zip(texel, last, strict=True)]


def slope(before: Vec, center: Real, after: Vec, tolerance: Real) -> Real:
    behind = magnitude(2.0 * before.x - before.y - center)
    ahead = magnitude(2.0 * after.x - after.y - center)
    if below(tolerance, rmin(behind, ahead), "the slope's tolerance"):
        visit("no neighbour in the surface's plane")
        return real(0.0)
    last_step, next_step = center - before.x, after.x - center
    # Over a plane both sides say the same, so a device may take either there: no branch margin.
    if abs(last_step.v - next_step.v) < 1e-6:
        visit("a plane")
        return last_step
    if below(ahead, behind, "the slope's side"):
        visit("the side ahead")
        return next_step
    visit("the side behind")
    return last_step


def depth_slope(depth: Callable[[int, int], Real], texel: Sequence[int], step: Sequence[int], center: Real, tolerance: Real) -> Real:
    (x, y), (dx, dy) = texel, step
    before, after = (Vec(depth(x + s * dx, y + s * dy), depth(x + 2 * s * dx, y + 2 * s * dy)) for s in (-1, 1))
    return slope(before, center, after, tolerance)


def surface_normal(depth: Callable[[int, int], Real], position: Callable[[int, int, Real], Vec], texel: Sequence[int],
                   center: Real, near: Real, eye: Vec) -> Vec:
    """gtao_normal at a texel of depth `center`."""
    (x, y), tolerance, p = texel, SURFACE_TOLERANCE * near, position(*texel, center)
    across = position(x + 1, y, center + depth_slope(depth, texel, (1, 0), center, tolerance)) - p
    along = position(x, y + 1, center + depth_slope(depth, texel, (0, 1), center, tolerance)) - p
    n = normalize(cross(across, along))
    if below(0.0, dot(n, p - eye), "the side towards the eye"):
        visit("turned towards the eye")
        return -n
    return n


def slice_of(to_eye: Vec, normal: Vec, direction: Vec) -> tuple[Vec, Vec]:
    """The slice's tangent and the normal's projection into it."""
    tangent = normalize(direction - to_eye * dot(direction, to_eye))
    return tangent, Vec(dot(normal, to_eye), dot(normal, tangent))


def falloff(distance: Real, radius: Real) -> Real:
    weight = saturate((radius - distance) / (radius * FALLOFF))
    visit("full" if weight.v == 1.0 else "out of reach" if weight.v == 0.0 else "fading")
    return weight


def rise(offset: Vec, normal: Vec, to_eye: Vec, radius: Real) -> Vec:
    distance = length(offset)
    risen, front = (dot(offset, axis) / rmax(distance, 1e-6) for axis in (normal, to_eye))
    stands = saturate(risen / BODY_RISE)
    visit("the surface itself" if stands.v == 0.0 else "before the surface" if stands.v == 1.0 else "hardly over it")
    under = falloff(dot(offset, normal), radius) * falloff(distance, BODY_DEPTH * radius)
    return Vec(risen, falloff(distance, radius), (front + 1.0) * stands - 1.0, under)


def horizon(normal: Vec, risen: Real) -> Real:
    in_plane = rmax(length(normal), 1e-6)
    n = normal / in_plane
    sine = saturate(risen / in_plane)
    visit("under the surface" if risen.v < 0.0 else "straight up" if sine.v == 1.0 else "raised")
    return n.x * sine - n.y * sqrt(1.0 - sine * sine)


def arc(x: Num) -> Real:
    x = real(x)
    a = Real(abs(x.v))
    rest = 1.0 - a
    found = rest * sqrt(rest) * (0.5 * real(math.pi) + a * (0.3559525 + a * (0.0114644 * a - 0.0521626)))
    # Both sides meet at 0, so a device may take either there: no branch margin.
    return real(math.pi) - found if x.v < 0.0 else found


def visible(normal: Vec, found: Real) -> Real:
    h = clamp(found, -1.0, 1.0)
    return 0.5 * (normal.x * (1.0 - h * h) + normal.y * arc(h))


def visible_way(normal: Vec, found: Real) -> Vec:
    """visible's light times where each part of it comes from."""
    h = clamp(found, -1.0, 1.0)
    across = sqrt(1.0 - h * h)
    mixed, cubed = across * across * across, h * h * h
    return Vec(normal.x * (1.0 - cubed) + normal.y * mixed, normal.x * mixed + normal.y * (2.0 - 3.0 * h + cubed)) / 3.0


@dataclass
class Walk:
    raised: Real
    left: Real
    share: Real
    hidden: Real
    fronts: Vec
    unders: Vec
    open: Real
    way: Vec


def walk(normal: Vec) -> Walk:
    flat = horizon(normal, real(0.0))
    return Walk(real(0.0), visible(normal, flat), real(1.0), real(0.0), Vec(-1.0, -1.0), Vec(0.0, 0.0), flat, Vec(0.0, 0.0))


def left_beside(walked: Walk, normal: Vec, front: Num) -> Real:
    """The light left over the horizon and beside a body that goes on behind its front."""
    return rmin(walked.left, visible(normal, rmax(horizon(normal, walked.raised), front)))


def step(last: Walk, normal: Vec, risen: Vec) -> Walk:
    walked = replace(last, raised=rmax(last.raised, risen.x), share=risen.y)
    mean, most = 0.5 * (rmax(last.share, risen.y) + risen.y), 2.0 * risen.y
    visit("a share of its own" if most.v < mean.v else "the mean of two shares")
    over = left_beside(walked, normal, -1.0)
    front = rmin(risen.z, rmin(last.fronts.x, last.fronts.y))
    left = left_beside(walked, normal, front)
    visit("a body before the point" if left.v < over.v else "nothing or a wire before the point")
    under = rmax(risen.w, rmax(last.unders.x, last.unders.y))
    hidden = last.hidden + (last.left - over) * rmin(mean, most) + (over - left) * under
    raised = rmax(last.open, horizon(normal, walked.raised))
    behind = rmax(raised, front)
    ways = [visible_way(normal, h) for h in (last.open, raised, behind)]
    way = last.way + (ways[0] - ways[1]) * rmin(mean, most) + (ways[1] - ways[2]) * under
    return replace(walked, left=left, hidden=hidden, fronts=Vec(risen.z, last.fronts.x),
                   unders=Vec(risen.w, last.unders.x), open=behind, way=way)


def end(walked: Walk, normal: Vec) -> Real:
    """The light a finished walk lost, with the body that it broke off on."""
    two = left_beside(walked, normal, rmin(walked.fronts.x, walked.fronts.y))
    one = left_beside(walked, normal, walked.fronts.x)
    visit("two samples on a body at the end" if two.v < walked.left.v else
          "one sample on a body at the end" if one.v < two.v else "no body at the end")
    return (walked.hidden + (walked.left - two) * rmax(walked.unders.x, walked.unders.y)
            + 0.5 * (two - one) * walked.unders.x)


def end_way(walked: Walk, normal: Vec) -> Vec:
    """Where the light that end tells came from."""
    one = rmax(walked.open, walked.fronts.x)
    ways = [visible_way(normal, h) for h in (walked.open, rmax(walked.open, rmin(walked.fronts.x, walked.fronts.y)), one)]
    return (walked.way + (ways[0] - ways[1]) * rmax(walked.unders.x, walked.unders.y)
            + (ways[1] - ways[2]) * (0.5 * walked.unders.x))


def jumps(last: Walk, risen: Vec) -> bool:
    # A sample on the surface itself rises by exactly nothing: no branch margin.
    if risen.x.v == last.raised.v or not below(last.raised, risen.x, "the horizon's rise"):
        return False
    return below(JUMP, last.share - risen.y, "the share's fall")


def walk_side(meets: Callable[[Real], Vec], normal: Vec, reach: Real, shift: Real) -> Walk:
    """The walk along one side: where a sample jumps, the next ones halve the gap to the last."""
    walked = walk(normal)
    ahead, at, beyond, steps = Vec(0.0, 1.0, -1.0, 0.0), real(0.0), real(0.0), 0
    for _ in range(STEPS):
        search = beyond.v != at.v and below(GAP, beyond - at, "the search's end") and jumps(walked, ahead)
        distance = 0.5 * (at + beyond)
        if not search:
            walked = step(walked, normal, ahead)
            at = beyond
            t = (real(float(steps)) + shift) / float(STEPS)
            distance = rmax(reach * t * sqrt(t), float(steps) + 1.0)
            steps += 1
        risen = meets(distance)
        if search and not jumps(walked, risen):
            visit("the gap closes from below")
            walked, at = step(walked, normal, risen), distance
        else:
            visit("the gap closes from beyond" if search else "a step ahead")
            ahead, beyond = risen, distance
    return step(walked, normal, ahead)


def noise(x: int, y: int) -> Vec:
    rank = Real(float(bayer_rank(x, y) >> 2))
    shift = 0.5 + rank * 0.61803399
    return Vec((rank + 0.5) / 16.0, shift - floor(shift))


def blur_weight(x: int, y: int) -> Real:
    return real(0.5 if abs(x) == 2 else 1.0) * (0.5 if abs(y) == 2 else 1.0)


def nearness(depth: Real, infinity: Real) -> Real:
    return rmax(depth - infinity, 1e-7)


def same_surface(near: Real, expected: Real) -> Real:
    strayed = (near / rmax(expected, 1e-7) - 1.0) / SURFACE_TOLERANCE
    visit("another surface" if abs(strayed.v) > 10.0 else "the same surface")
    return 1.0 / (1.0 + strayed * strayed)


def upsample(values: Callable[[int, int], tuple[Vec, Real]], pixel: list[int], half_size: list[int], near: Real,
             open_value: Vec) -> Vec:
    base = [(c - 1) >> 1 for c in pixel]
    f = [0.5 * float((c - 1) & 1) for c in pixel]
    total, weights = open_value * 0.0, real(0.0)
    low, high = real(NO_TEXEL), real(0.0)
    for i in range(4):
        corner = (i & 1, i >> 1)
        axis = [real(f[k] if corner[k] else 1.0 - f[k]) for k in range(2)]
        texel = [base[k] + corner[k] for k in range(2)]
        held = [min(max(texel[k], 0), half_size[k] - 1) for k in range(2)]
        value, surface = values(*held)
        weight = axis[0] * axis[1] * same_surface(surface, near)
        total = total + value * weight
        weights = weights + weight
        if held != texel:
            visit("past the target's edge")
        low = rmin(low, real(0.0) if held != texel else surface)
        high = rmax(high, real(NO_TEXEL) if held != texel else surface)
    slack = 0.5 * (high - low)
    met = same_surface(rmin(rmax(near, low - slack), high + slack), near)
    visit("a wire between the texels" if met.v < 0.1 else "a surface the texels lie on")
    return open_value * (1.0 - met) + total / weights * met
