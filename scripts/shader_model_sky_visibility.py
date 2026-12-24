"""The f64 model of sky_visibility.slang, over sky_visibility_test.slang's EchoVolume."""
from collections.abc import Callable

from shader_model import (
    Num,
    Real,
    Vec,
    below,
    dot,
    normalize,
    real,
    reflect,
    saturate,
    visit,
)


def scalar_lerp(a: Num, b: Num, t: Num) -> Real:
    return real(a) + (real(b) - real(a)) * t


def echo_texel(base: Vec, place: Vec) -> Vec:
    across, up, along = Vec(0.3, -0.2, 0.1, 0.25), Vec(-0.1, 0.2, 0.3, -0.3), Vec(-0.4, 0.3, -0.2, 0.2)
    return base + across * place.x + up * place.y + along * place.z


def sky_mean_height(height: Real) -> Real:
    return scalar_lerp(0.4244132, 2.0 / 3.0, height * height)


def sky_shares(sky: Vec, ground: Vec, lit: Vec, toward: Vec, high: Real, reach: Real) -> Vec:
    half_moments = Vec(1.0, reach * toward.x, 2.0 * (high - 0.5), reach * toward.z)
    around = Vec(1.0, reach * toward.x, reach * toward.y, reach * toward.z)
    lit_share = saturate(dot(lit, around)) * (1.0 / 0.3)
    return Vec(saturate(dot(sky, half_moments)), saturate(dot(ground, half_moments)), lit_share)


def sloped_texel(base: Vec, place: Vec) -> Vec:
    """ambient_test.slang's SlopedVolume."""
    return base + Vec(0.0, 0.1, 0.2, -0.1) * place.z


def cube_seen(base: Vec, position: Vec, n: Vec, v: Vec, roughness: Real) -> tuple[Vec, Vec]:
    """sky_seen in ambient_test.slang's cube of ten units over its SlopedVolume."""
    rows = [Vec(0.1, 0.0, 0.0, 0.5), Vec(0.0, 0.1, 0.0, 0.5), Vec(0.0, 0.0, 0.1, 0.5)]
    return sky_seen(base, rows, Vec(10.0, 10.0, 10.0, 0.5), position, n, v, roughness, sloped_texel)


def sky_seen(base: Vec, rows: list[Vec], extent_cell: Vec, position: Vec, n: Vec, v: Vec,
             roughness: Real, texel: Callable[[Vec, Vec], Vec] = echo_texel) -> tuple[Vec, Vec]:
    """The shares about the normal and about the mirror direction."""
    cell = extent_cell.c[3]
    if cell.v <= 0.0:
        visit("no grid")
        return Vec(1.0, 1.0, 0.0), Vec(1.0, 1.0, 0.0)
    extent = Vec(*extent_cell.c[:3])

    def turned(d: Vec) -> Vec:
        return normalize(Vec(*(dot(Vec(*row.c[:3]) * edge, d) for row, edge in zip(rows, extent.c, strict=True))))

    normal, mirror = turned(n), turned(reflect(-v, n))
    at = Vec(*position.c, 1.0)
    place = [dot(row, at) + axis * (0.5 * cell / edge)
             for row, axis, edge in zip(rows, normal.c, extent.c, strict=True)]
    rim = 0.5 * cell / extent.z
    if below(place[2], rim, "the near rim"):
        visit("near rim")
        place[2] = rim
    elif below(1.0 - rim, place[2], "the far rim"):
        visit("far rim")
        place[2] = 1.0 - rim
    sky, ground, lit = (texel(base, Vec(place[0], place[1], (place[2] + float(part)) / 3.0)) for part in range(3))
    diffuse = sky_shares(sky, ground, lit, normal, sky_mean_height(normal.y), real(2.0 / 3.0))
    height = scalar_lerp(abs_(mirror.y), sky_mean_height(mirror.y), roughness)
    return diffuse, sky_shares(sky, ground, lit, mirror, height, scalar_lerp(1.0, 2.0 / 3.0, roughness))


def abs_(x: Real) -> Real:
    return x if x.v >= 0.0 else -x
