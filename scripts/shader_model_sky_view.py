"""The f64 model of sky_view.slang."""
import math
from collections.abc import Callable

from shader_model import (
    Real,
    Vec,
    atan2,
    below,
    clamp,
    cross,
    dot,
    lerp,
    real,
    rmax,
    rmin,
    smoothstep,
    sqrt,
    visit,
)

WIDTH, HEIGHT = 64, 96
HORIZON = HEIGHT // 2
HORIZON_DIP = 0.012538834
SUN_DISK_GAIN = 10.0


def length(v: Vec) -> Real:
    return sqrt(dot(v, v))


def over_horizon(d: Vec) -> Real:
    return atan2(d.y, length(d.xz)) + HORIZON_DIP


def place(d: Vec, sun: Vec) -> Vec:
    apart = d.xz / rmax(length(d.xz), 1e-6) - sun.xz / rmax(length(sun.xz), 1e-6)
    column = rmin(length(apart) * 0.5, 1.0) * float(WIDTH - 1)
    over, last = over_horizon(d), float(HORIZON - 1)
    if below(over, 0.0, "the elevation against the horizon"):
        visit("under the horizon")
        return Vec(column, last - last * sqrt(rmin(-over / (0.5 * math.pi - HORIZON_DIP), 1.0)))
    visit("over the horizon")
    return Vec(column, last + 1.0 + last * sqrt(rmin(over / (0.5 * math.pi + HORIZON_DIP), 1.0)))


def radiance(texel: Callable[[int, int], Vec], d: Vec, sun: Vec) -> Vec:
    at = place(d, sun)
    last_row = HORIZON - 2 if at.y.v < HORIZON else HEIGHT - 2
    x, y = min(math.floor(at.x.v), WIDTH - 2), min(math.floor(at.y.v), last_row)
    along, up = at.x - float(x), at.y - float(y)
    low = lerp(texel(x, y), texel(x + 1, y), along)
    high = lerp(texel(x, y + 1), texel(x + 1, y + 1), along)
    return lerp(low, high, up)


def sun_disk(d: Vec, sun: Vec, light: Vec, tan_radius: Real) -> Vec:
    along = dot(d, sun)
    if tan_radius.v <= 0.0:
        visit("a sun without a size")
        return light * 0.0
    if below(along, 0.0, "the sun's side of the sky"):
        visit("the other side of the sky")
        return light * 0.0
    if over_horizon(d).v < 0.0:
        visit("the ground hides the sun")
        return light * 0.0
    rim = length(cross(d, sun)) / (along * tan_radius)
    visit("on the disk" if rim.v < 0.9 else "on its rim" if rim.v < 1.1 else "beside the disk")
    return light * (SUN_DISK_GAIN * (1.0 - clamp(smoothstep(real(0.9), real(1.1), rim), 0.0, 1.0)))
