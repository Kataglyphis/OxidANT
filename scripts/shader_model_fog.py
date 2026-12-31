"""The f64 model of fog.slang: air that thins with height, the light it scatters, its shadows, and the far air."""
import math
from collections.abc import Callable
from dataclasses import dataclass

from shader_model import (
    PI,
    Real,
    Vec,
    clamp,
    dot,
    real,
    rmax,
    rmin,
    saturate,
    sqrt,
    visit,
)
from shader_model_clouds import exp_

COLUMNS, ROWS, SLICES = 160, 96, 64
SLICE_SAMPLES = 4
SLICE_GROWTH = 3.0
SKY_HEIGHTS = 1e6
# What the far air's four rows are.
FAR_AIR = ("takes", "molecules", "haze", "glow")


@dataclass
class Fog:
    density: Real
    eye_height: Real
    inverse_height: Real
    reach: Real
    sky: Vec
    anisotropy: Real
    eye: Vec
    shade: Real
    axis: Vec
    corner: Vec
    across: Vec
    down: Vec
    to_sun: Vec
    sun: Vec
    far_takes: Vec
    far_molecules: Vec
    far_haze: Vec
    far_glow: Vec


def log_(x: Real) -> Real:
    return Real(math.log(x.v))


def phase_hg(cos_theta: Real, g: Real) -> Real:
    """volumetric_clouds.slang's."""
    denom = 1.0 + g * g - 2.0 * g * cos_theta
    return (1.0 / (4.0 * PI)) * ((1.0 - g * g) / (denom * sqrt(denom)))


def air(height: Real) -> Real:
    return exp_(-rmax(height, 0.0))


def air_below(height: Real) -> Real:
    return rmin(height, 0.0) - air(height)


def hardly(climb: Real) -> bool:
    """Both formulas agree at the limit, so a device may take either there: no branch margin."""
    level = abs(climb.v) < 1e-2
    visit("a ray that hardly climbs" if level else "a ray that climbs or falls")
    return level


def optical_depth(fog: Fog, rise: Real, distance: Real) -> Real:
    climb = rise * distance * fog.inverse_height
    if hardly(climb):
        mean = air(fog.eye_height + 0.5 * climb)
    else:
        mean = (air_below(fog.eye_height + climb) - air_below(fog.eye_height)) / climb
    return fog.density * distance * mean


def distance_to(fog: Fog, rise: Real, depth: Real) -> Real:
    rise_in_heights = rise * fog.inverse_height
    climb = depth / rmax(fog.density * air(fog.eye_height), 1e-30) * rise_in_heights
    if hardly(climb):
        return depth / rmax(fog.density * air(fog.eye_height + 0.5 * climb), 1e-30)
    below = air_below(fog.eye_height) + depth * rise_in_heights / fog.density
    # The two meet at the base with the same slope: no branch margin.
    if below.v < -1.0:
        visit("an end below the base")
        height = below + 1.0
    else:
        visit("an end above the base")
        height = -log_(rmax(-below, 1e-30))
    return (height - fog.eye_height) / rise_in_heights


def drawn_distance(fog: Fog, rise: Real, distance: Real, u: Real) -> Real:
    hidden = 1.0 - exp_(-optical_depth(fog, rise, distance))
    return clamp(distance_to(fog, rise, -log_(rmax(1.0 - u * hidden, 1e-7))), 0.0, distance)


def glow(fog: Fog, d: Vec) -> Vec:
    return fog.sun * phase_hg(dot(d, fog.to_sun), fog.anisotropy)


def sky_distance(fog: Fog) -> Real:
    return SKY_HEIGHTS / fog.inverse_height


def slice_depth(fog: Fog, at: Real) -> Real:
    along = (at + 0.5) / (SLICES - 0.5)
    return fog.reach * (exp_(SLICE_GROWTH * along) - 1.0) / (exp_(real(SLICE_GROWTH)) - 1.0)


def point(fog: Fog, uv: Vec, depth: Real) -> Vec:
    return fog.eye + (fog.corner + fog.across.xyz * uv.x + fog.down.xyz * uv.y) * depth


def place(fog: Fog, position: Vec) -> Vec:
    way = position - fog.eye
    depth = dot(way, fog.axis)
    aside = way / depth - fog.corner
    grown = 1.0 + (exp_(real(SLICE_GROWTH)) - 1.0) * saturate(depth / rmax(fog.reach, 1e-6))
    return Vec(dot(aside, fog.across.xyz) * fog.across.w, dot(aside, fog.down.xyz) * fog.down.w,
               log_(grown) / SLICE_GROWTH * (1.0 - 0.5 / SLICES))


def column(fog: Fog, sunlit: Callable[[Vec, Real], Real], at: Vec) -> list[Real]:
    lit, total, start = Real(0.0), Real(0.0), Real(0.0)
    slices = []
    for index in range(SLICES):
        end = slice_depth(fog, real(float(index)))
        stride = (end - start) / float(SLICE_SAMPLES)
        for i in range(SLICE_SAMPLES):
            depth = start + (float(i) + 0.5) * stride
            moved = Vec(0.7548777, 0.5698403) * float(index * SLICE_SAMPLES + i) + 0.5
            inside = Vec(*(c - math.floor(c.v) for c in moved.c))
            uv = (at + inside) / Vec(float(COLUMNS), float(ROWS))
            position = point(fog, uv, depth)
            way = position - fog.eye
            distance = sqrt(dot(way, way))
            passed = exp_(-optical_depth(fog, way.y / distance, distance))
            weight = stride * air(fog.eye_height + way.y * fog.inverse_height) * passed
            lit = lit + weight * (1.0 + (sunlit(position, depth) - 1.0) * fog.shade)
            total = total + weight
        start = end
        slices.append((lit + 1e-30) / (total + 1e-30))
    return slices


def fogged(fog: Fog, volume: Callable[[Vec], Real], color: Vec, position: Vec) -> Vec:
    # No fog is a density of exactly 0, which no rounding moves.
    if fog.density.v <= 0.0:
        visit("no fog")
        return color
    way = position - fog.eye
    distance = sqrt(dot(way, way))
    d = way / distance
    left = exp_(-optical_depth(fog, d.y, distance))
    left_within, sunlit = Real(1.0), Real(1.0)
    if fog.reach.v > 0.0:
        depth = dot(way, fog.axis)
        # The way ends at the reach from either side alike: no branch margin.
        visit("past the volume" if depth.v > fog.reach.v else "within the volume")
        left_within = exp_(-optical_depth(fog, d.y, distance * rmin(fog.reach / depth, 1.0)))
        sunlit = volume(place(fog, position))
    else:
        visit("no volume")
    lit = sunlit * (1.0 - left_within) + left_within - left
    # hdr_safe leaves what a scene shows as it is; its own vectors hold its limits.
    return color * left + fog.sky * (1.0 - left) + glow(fog, d) * lit


def far_left(fog: Fog, distance: Real) -> Vec:
    return Vec(*(exp_(-c * distance) for c in fog.far_takes.c))


def far_light(fog: Fog, d: Vec) -> Vec:
    """Rayleigh's phase function for the molecules, Cornette and Shanks' for the haze."""
    cosine = dot(d, fog.to_sun)
    g = 0.8
    spread = 1.0 + g * g - 2.0 * g * cosine
    molecules = 3.0 / (16.0 * PI) * (1.0 + cosine * cosine)
    haze = 3.0 / (8.0 * PI) * ((1.0 - g * g) * (1.0 + cosine * cosine)) / ((2.0 + g * g) * (spread * sqrt(spread)))
    return fog.far_molecules * molecules + fog.far_haze * haze + fog.far_glow


def through_far_air(fog: Fog, color: Vec, position: Vec) -> Vec:
    # No far air takes exactly nothing, which no rounding moves.
    if fog.far_takes.x.v <= 0.0:
        visit("no far air")
        return color
    visit("far air")
    way = position - fog.eye
    distance = sqrt(dot(way, way))
    left = far_left(fog, distance)
    return color * left + far_light(fog, way / distance) * (Vec(1.0, 1.0, 1.0) - left)
