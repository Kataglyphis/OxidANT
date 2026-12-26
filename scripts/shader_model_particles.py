"""The f64 model of common/particles.slang."""
import struct
from dataclasses import dataclass

from shader_model import (
    PI,
    Real,
    Vec,
    below,
    cos,
    dot,
    pow_,
    rmax,
    saturate,
    sin,
    sqrt,
    visit,
)
from shader_model_estimator import mix_bits, orthonormal_basis
from shader_model_post import exp

SERIES_DRAG = 0.1
FADE_IN, FADE_OUT = 0.1, 0.3
DEAD_KEY = 0xFFFFFFFF


@dataclass
class Source:
    position: Vec
    radius: Real
    axis: Vec
    cos_cone: Real
    speed: Real
    speed_spread: Real
    life: Real
    life_spread: Real


def random(seed: int, serial: int, draw: int) -> Real:
    return Real(float(mix_bits(seed ^ mix_bits(serial ^ mix_bits(draw))) >> 8)) / 16777216.0


def cone_direction(axis: Vec, cos_cone: Real, u: Vec) -> Vec:
    t, b = orthonormal_basis(axis)
    along = 1.0 + (cos_cone - 1.0) * u.x
    aside = sqrt(rmax(1.0 - along * along, 0.0))
    angle = 2.0 * Real(PI) * u.y
    return t * (aside * cos(angle)) + b * (aside * sin(angle)) + axis * along


def birth(source: Source, seed: int, serial: int) -> tuple[Vec, Vec, Real]:
    u = [random(seed, serial, draw) for draw in range(7)]
    out_of_centre = cone_direction(Vec(0.0, 0.0, 1.0), Real(-1.0), Vec(u[1], u[2]))
    from_centre = source.radius * pow_(u[0], 1.0 / 3.0)
    speed = source.speed * (1.0 + source.speed_spread * (2.0 * u[5] - 1.0))
    life = source.life * (1.0 + source.life_spread * (2.0 * u[6] - 1.0))
    aimed = cone_direction(source.axis, source.cos_cone, Vec(u[3], u[4]))
    return source.position + out_of_centre * from_centre, aimed * speed, life


def step(position: Vec, velocity: Vec, gravity: Vec, drag: Real, dt: Real) -> tuple[Vec, Vec]:
    a = drag * dt
    if below(a, SERIES_DRAG, "drag series"):
        visit("hardly any drag")
        first = 1.0 - a / 2.0 * (1.0 - a / 3.0 * (1.0 - a / 4.0))
        second = 0.5 * (1.0 - a / 3.0 * (1.0 - a / 4.0 * (1.0 - a / 5.0)))
    else:
        visit("drag")
        first = (1.0 - exp(-a)) / a
        second = (1.0 - first) / a
    return position + (velocity * first + gravity * (second * dt)) * dt, velocity * exp(-a) + gravity * (first * dt)


def birth_offset(slot: int, first: int, budget: int) -> int:
    if slot < first:
        visit("round the ring")
    return (slot + budget - first) % budget


def envelope(t: Real) -> Real:
    return saturate(t / FADE_IN) * saturate((1.0 - t) / FADE_OUT)


def disk(at: Vec) -> Real:
    inside = saturate(1.0 - dot(at, at))
    return inside * inside


def surface_depth(stored: Real, lens: Vec) -> Real:
    return lens.y / (stored + lens.x)


def fade(depth: Real, surface: Real, near: Real, softness: Real) -> Real:
    soft = rmax(softness, 1e-5)
    return saturate((surface - depth) / soft) * saturate((depth - near) / soft)


def scattered(sun: Vec, sky: Vec) -> Vec:
    return sun / (4.0 * Real(PI)) + sky


def sort_key(alive: bool, depth: Real) -> int:
    if not alive:
        visit("a dead slot")
        return DEAD_KEY
    if depth.v < 0.0:
        visit("behind the eye")
    return DEAD_KEY - 1 - struct.unpack("<I", struct.pack("<f", max(depth.v, 0.0)))[0]


def sorts_before(a: tuple[int, int], b: tuple[int, int]) -> bool:
    if a[0] == b[0]:
        visit("equal keys")
    return a < b


def sort_pair(index: int, half_block: int, flip: bool) -> tuple[int, int]:
    start, inside = index // half_block * half_block * 2, index % half_block
    visit("a flip" if flip else "no flip")
    return start + inside, (start + 2 * half_block - 1 - inside) if flip else start + inside + half_block
