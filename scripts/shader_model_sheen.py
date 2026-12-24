"""The reference model of common/sheen.slang."""
import math
from functools import cache

import shader_model as sm
from shader_model import (
    Num,
    Real,
    Vec,
    below,
    clamp,
    dot,
    normalize,
    pow_,
    real,
    rmax,
    sqrt,
    visit,
)
from shader_model_post import exp

# constants.slang's floor.
MIN_SHEEN_ROUGHNESS = 0.07
# sheen_energy's coefficients of w^0 to w^5, each over 1, u, u^2 and u^3.
ENERGY = (
    (-1.1347, -1.70413, -0.94464, -0.43809), (0.67766, 2.00546, 1.42707, 0.49435),
    (0.02774, -1.88762, -1.37972, -0.24627), (0.33842, 1.52066, 1.5649, 0.45194),
    (-1.14409, -2.02662, -1.08437, -0.11654), (0.6205, 1.22595, 0.19793, -0.2126),
)


def mixed(a: float, b: float, t: Real) -> Real:
    """shader_model.lerp for scalars."""
    return real(a) * (1.0 - t) + real(b) * t


def sheen_distribution(n_dot_h: Real, roughness: Real) -> Real:
    power = 1.0 / (roughness * roughness)
    return (2.0 + power) * pow_(rmax(1.0 - n_dot_h * n_dot_h, 1e-7), 0.5 * power) / (2.0 * real(sm.PI))


def sheen_hiding(cosine: Num, roughness: Real) -> Real:
    smoothness = 1.0 - roughness * roughness
    t = smoothness * smoothness
    a, b, c, d, e = (mixed(rough, smooth, t) for rough, smooth in (
        (21.5473, 25.3245), (3.82987, 3.32435), (0.19823, 0.16801), (-1.97760, -1.27393), (-4.32054, -4.85967)))

    def curve(x: Num) -> Real:
        return a / (1.0 + b * pow_(real(x), c)) + d * x + e

    x = clamp(cosine, 1e-4, 1.0)
    if below(x, 0.5, "the hiding's middle"):
        visit("a grazing direction's hiding")
        return exp(curve(x))
    return exp(2.0 * curve(0.5) - curve(rmax(1.0 - x, 1e-7)))


def sheen_lobe(n: Vec, v: Vec, l: Vec, roughness: Real) -> Real:
    n_dot_l = dot(n, l)
    if not below(0.0, n_dot_l, "the light against the sheen"):
        visit("no sheen from below")
        return Real(0.0)
    n_dot_v = rmax(dot(n, v), 1e-4)
    hiding = 1.0 + sheen_hiding(n_dot_v, roughness) + sheen_hiding(n_dot_l, roughness)
    return sheen_distribution(sm.saturate(dot(n, normalize(v + l))), roughness) / (hiding * 4.0 * n_dot_v)


def sheen_energy(n_dot_v: Real, roughness: Real) -> Real:
    u = 2.0 * sqrt(clamp(n_dot_v, 1e-4, 1.0)) - 1.0
    w = 2.7 * sqrt(clamp(roughness, MIN_SHEEN_ROUGHNESS, 1.0)) - 1.7
    c = Vec(*ENERGY[-1])
    for row in reversed(ENERGY[:-1]):
        c = c * w + Vec(*row)
    return exp(dot(c, Vec(1.0, u, u * u, u * u * u)))


@cache
def sheen_integral(n_dot_v: float, roughness: float, rings: int = 160, spokes: int = 96) -> float:
    """sheen_lobe over the hemisphere, which sheen_energy fits: midpoints in the angle off the normal and around it."""
    mu = max(n_dot_v, 1e-4)
    r = real(max(roughness, MIN_SHEEN_ROUGHNESS))
    side, power = math.sqrt(1.0 - mu * mu), 1.0 / (r.v * r.v)
    towards = sheen_hiding(mu, r).v
    total = 0.0
    for ring in range(rings):
        theta = (ring + 0.5) / rings * math.pi / 2.0
        s, z = math.sin(theta), math.cos(theta)
        hiding = 1.0 + towards + sheen_hiding(z, r).v
        around = 0.0
        for spoke in range(spokes):
            half = (s * math.cos((spoke + 0.5) / spokes * math.pi) + side, z + mu)
            across = s * math.sin((spoke + 0.5) / spokes * math.pi)
            off = half[0] * half[0] + across * across
            around += (off / (off + half[1] * half[1])) ** (0.5 * power)
        total += s * around / hiding
    scale = (2.0 + power) / (2.0 * math.pi) / (4.0 * mu)
    return total * scale * (math.pi / 2.0 / rings) * (2.0 * math.pi / spokes)
