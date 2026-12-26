"""The reference model of common/ray_cone.slang."""
import math
from dataclasses import dataclass

from shader_model import PI, Real, Vec, below, cross, dot, rmax, rmin, sqrt, visit
from shader_model_clouds import abs_

LOBE_SHARE = 0.125
MIN_COSINE = 0.01
MAX_TAPS = 16


@dataclass
class Cone:
    width: Real
    spread: Real


@dataclass
class Ray:
    origin: Vec
    direction: Vec
    length: Real

    def end(self) -> Vec:
        return self.origin + self.direction * self.length


@dataclass
class Triangle:
    """Two edges from the first vertex, in the world and in both UV sets."""

    edge1: Vec
    edge2: Vec
    uv_edge1: Vec
    uv_edge2: Vec


def length(v: Vec) -> Real:
    return sqrt(dot(v, v))


def camera_cone(ray: Ray, beside: Ray, share: Real) -> Cone:
    near, far = length(ray.origin - beside.origin), length(ray.end() - beside.end())
    return Cone(near * share, (far - near) / rmax(ray.length, 1e-6) * share)


def bounced_cone(cone: Cone, t: Real, pdf: Real) -> Cone:
    """A disk of 1 / pdf steradians, a unit away, an eighth of it."""
    return Cone(cone.width + cone.spread * t, cone.spread + 2.0 * LOBE_SHARE / sqrt(PI * rmax(pdf, 1e-4)))


def uv_step(step: Vec, triangle: Triangle) -> Vec:
    """`step` in the triangle's own coordinates, over its edges in UV."""
    normal = cross(triangle.edge1, triangle.edge2)
    area = dot(normal, normal)
    if area.v < 1e-30:
        visit("no area")
        return Vec(0.0, 0.0, 0.0, 0.0)
    return triangle.uv_edge1 * (dot(normal, cross(step, triangle.edge2)) / area) \
        + triangle.uv_edge2 * (dot(normal, cross(triangle.edge1, step)) / area)


def cone_footprint(cone: Cone, t: Real, direction: Vec, triangle: Triangle) -> tuple[Vec, Vec]:
    width = cone.width + cone.spread * t
    normal = cross(triangle.edge1, triangle.edge2)
    normal = normal * (1.0 / rmax(length(normal), 1e-20))
    across = cross(normal, direction)
    if dot(across, across).v < 1e-8:
        visit("straight on")
        across = triangle.edge1
    across = across * (width / rmax(length(across), 1e-20))
    cosine = abs_(dot(normal, direction))
    if cosine.v < MIN_COSINE:
        visit("edge-on")
    along = cross(across, normal) * (1.0 / rmax(cosine, MIN_COSINE))
    return uv_step(across, triangle), uv_step(along, triangle)


@dataclass
class Taps:
    first: Vec
    step: Vec
    level: Real
    count: int


def cone_taps(across: Vec, along: Vec, texels: Vec) -> Taps:
    """The short axis gives the level; the points along the long one lie that far apart, give or take a half."""
    wide, long = length(across * texels), length(along * texels)
    longest, shortest = rmax(wide, long), rmin(wide, long)
    width = rmax(rmax(shortest, longest / MAX_TAPS), 1.0)
    if width.v == 1.0:
        visit("within a texel")
    if longest.v > shortest.v * MAX_TAPS:
        visit("more than the most points")
    ratio = (longest / width).v
    below(ratio % 1.0, 0.5, "tap count")
    count = max(math.floor(ratio + 0.5), 1)
    step = Vec(0.0, 0.0)
    if count > 1:
        step = (across if below(long, wide, "long axis") else along) * (1.0 / count)
    return Taps(step * (0.5 - 0.5 * count), step, Real(math.log2(width.v)), count)
