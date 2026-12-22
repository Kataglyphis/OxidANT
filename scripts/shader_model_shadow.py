"""The f64 model of soft_shadow.slang and sun_disk.slang."""
from collections.abc import Callable
from dataclasses import dataclass

import shader_model as sm
import shader_model_estimator as se
from shader_model import (
    Real,
    Vec,
    below,
    cos,
    dot,
    normalize,
    pow_,
    rmax,
    rmin,
    sin,
    sqrt,
    visit,
)

# ---- common/soft_shadow.slang ----

SOFT_SEARCH_TAPS = 24
SOFT_NEAR_TAPS = 8
SOFT_FILTER_TAPS = 32
SOFT_CONE_SHARE = 0.8


@dataclass
class Taps:
    """A map as shadow_pcf.slang's IShadowTaps reads it."""

    lit: Callable[[Vec, Real], Real]
    depth: Callable[[Vec], Real]


def golden_turn(direction: Vec) -> Vec:
    c, s = -0.7373688781, 0.6754902943
    return Vec(direction.x * c - direction.y * s, direction.x * s + direction.y * c)


def pcf_disk_radius(radius: int) -> Real:
    return 2.0 * sqrt(Real(float(radius * (radius + 1))) / 3.0)


def search_radius(index: int, slack: Real, widest: Real) -> Real:
    if index < SOFT_NEAR_TAPS:
        return slack * sqrt(Real(float(index) + 0.5) / float(SOFT_NEAR_TAPS))
    step = Real(float(index - SOFT_NEAR_TAPS) + 0.5) / float(SOFT_SEARCH_TAPS - SOFT_NEAR_TAPS)
    return slack * pow_(widest / slack, step)


def blocker_gap(taps: Taps, uv: Vec, reference: Real, slope: Vec, offset: Vec) -> Real | None:
    """How far a tap's blocker lies before the receiver's plane, or None without one."""
    plane, held = rmin(reference + dot(slope, offset), 1.0), taps.depth(uv + offset)
    # The cap and a cleared texel are both exactly 1, which no rounding moves apart.
    if plane.v == 1.0 and held.v == 1.0:
        visit("nothing blocks past the far plane")
        return None
    gap = plane - held
    return gap if below(0.0, gap, "a blocker before the receiver") else None


def soft_visibility(taps: Taps, uv: Vec, texel: Real, reference: Real, slope: Vec, reach: Real, least: Real) -> Real:
    slack = least + texel
    widest = rmax(reach * reference, least) + texel
    gaps, weights, turn, opened = Real(0.0), Real(0.0), Vec(1.0, 0.0), 0
    for i in range(SOFT_SEARCH_TAPS):
        r = search_radius(i, slack, widest)
        gap = blocker_gap(taps, uv, reference, slope, turn * r)
        turn = golden_turn(turn)
        if gap is None:
            opened += i < SOFT_NEAR_TAPS
            continue
        cone = (reach * gap + slack) / r
        visit("a blocker outside its cone" if cone.v < 1.0 else "a blocker inside its cone")
        share = rmin(cone, 1.0)
        share = share * share
        share = share * share
        gaps, weights = gaps + share * gap, weights + share
    if weights.v == 0.0:
        visit("no blocker")
        return Real(1.0)
    radius = rmax(reach * gaps / weights, least)
    visit("the penumbra sets the disk" if radius.v > least.v else "the least disk")
    visit("covered" if opened == 0 else "in the open" if opened == SOFT_NEAR_TAPS else "at a cover's edge")
    lit, turn = Real(0.0), Vec(1.0, 0.0)
    for i in range(SOFT_FILTER_TAPS):
        r = radius * sqrt(Real(float(i) + 0.5) / float(SOFT_FILTER_TAPS))
        offset = turn * r
        turn = golden_turn(turn)
        cone = SOFT_CONE_SHARE * (opened / SOFT_NEAR_TAPS) * rmax(r - slack, 0.0) / reach
        lit = lit + taps.lit(uv + offset, rmin(reference + dot(slope, offset), 1.0) - cone)
    return lit / float(SOFT_FILTER_TAPS)


# ---- common/sun_disk.slang ----

SUN_RIM_RAYS = 4
SUN_RAYS = 16


def unit_disk_point(u: Vec) -> Vec:
    angle = 2.0 * sm.PI * u.y
    return Vec(cos(angle), sin(angle)) * sqrt(u.x)


def sun_disk_direction(l: Vec, tan_radius: Real, at: Vec) -> Vec:
    t, b = se.orthonormal_basis(l)
    return normalize(l + (t * at.x + b * at.y) * tan_radius)


def sun_ray_count(tan_radius: Real) -> int:
    return SUN_RAYS if tan_radius.v > 0.0 else 1


def sun_ray_point(index: int, turn: Real) -> Vec:
    if index < SUN_RIM_RAYS:
        visit("a ray near the rim")
        return unit_disk_point(Vec(1.0 - 0.5 * float(SUN_RIM_RAYS) / float(SUN_RAYS),
                                   (float(index) + turn) / float(SUN_RIM_RAYS)))
    visit("a ray inside the disk")
    inner = Real(float(index - SUN_RIM_RAYS))
    around = inner * 0.6180339887 + turn
    return unit_disk_point(Vec((inner + 0.5) / float(SUN_RAYS), around - sm.floor(around)))


def sun_rays_agree(traced: int, lit: int) -> bool:
    return traced == SUN_RIM_RAYS + 1 and lit in (0, traced)
