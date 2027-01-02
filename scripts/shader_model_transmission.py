"""The f64 model of transmission.slang: a lobe through the surface, the bending of a body and what it absorbs."""
from dataclasses import dataclass, replace

import shader_model as sm
from shader_model import Real, Vec, below, dot, normalize, real, rmax, visit
from shader_model_clouds import abs_, exp_
from shader_model_post import log2

CLEAR_DENSITY = 1e12
CLEAR_ALPHA = 1e-4


@dataclass(frozen=True)
class Glass:
    """The part of SurfaceLayers that transmission.slang fills and reads."""

    transmission: Real
    through_alpha: Real
    thickness: Real
    bend: Real
    absorption: Vec
    through: Vec
    dispersion: Real = Real(0.0)


def no_glass() -> Glass:
    return Glass(Real(0.0), Real(0.0), Real(0.0), Real(1.0), Vec(0.0, 0.0, 0.0), Vec(0.0, 0.0, 0.0))


def lay_glass(glass: Vec, absorption: Vec, roughness: Real, front_face: bool) -> Glass:
    body = glass.x.v > 0.0 and glass.z.v > 0.0
    bend = (glass.y if front_face else 1.0 / glass.y) if body else Real(1.0)
    turned = 0.5 * abs_(1.0 - 1.0 / bend) if body else Real(1.0)
    alpha = roughness * roughness * turned
    # The renderers clamp to the least roughness, so a smooth surface meets it exactly, which no rounding moves.
    clear = not roughness.v > sm.val(sm.MIN_ROUGHNESS) or below(alpha, CLEAR_ALPHA, "a clear body's lobe")
    visit(("a body" if body else "a thin wall") + (" of clear glass" if clear else ", frosted"))
    return Glass(glass.x, Real(0.0) if clear else alpha, glass.z, bend, absorption.xyz if front_face else Vec(0.0, 0.0, 0.0),
                 Vec(0.0, 0.0, 0.0), glass.w if body else Real(0.0))


def take_color(glass: Glass, channel: int) -> Glass:
    """KHR_materials_dispersion: red and blue lie half a spread of (index - 1) * 0.05 * dispersion off the middle index."""
    if not glass.dispersion.v > 0.0:
        return glass
    inside = glass.bend.v < 1.0
    index = 1.0 / glass.bend if inside else glass.bend
    offset = (index - 1.0) * 0.05 * glass.dispersion * 0.5
    index = [index - offset, index, index + offset][channel]
    visit("dispersed")
    if below(index, 1.0, "no colour bends the other way"):
        index = Real(1.0)
    return replace(glass, bend=1.0 / index if inside else index)


def drawn_color(throughput: Vec, u: Real) -> int:
    shares = [throughput.x, throughput.y, throughput.z]
    place = u * (shares[0] + shares[1] + shares[2])
    if below(place, shares[0], "red or not"):
        return 0
    return 1 if below(place, shares[0] + shares[1], "green or blue") else 2


def glass_toward(glass: Glass, n: Vec, v: Vec) -> Glass:
    """The transmitted direction from Snell's law as a sum along the surface and down through it, turned back to the viewer."""
    cosine = rmax(dot(n, v), 1e-4)
    along = (v - n * cosine) / glass.bend
    shrunk = 1.0 / (glass.bend * glass.bend)
    beyond = (1.0 - shrunk) + shrunk * cosine * cosine
    # A thin wall bends nothing, so what is left is a square, which no rounding makes 0.
    if glass.bend.v != 1.0 and not below(0.0, beyond, "total reflection"):
        visit("total reflection")
        return replace(glass, through=Vec(0.0, 0.0, 0.0))
    return replace(glass, through=normalize(along + n * sm.sqrt(beyond)))


def leads(glass: Glass) -> bool:
    """Whether there is a way through: past total reflection `through` is exactly 0, which no rounding moves."""
    return any(c.v != 0.0 for c in glass.through.c)


def lets_out(glass: Glass, n: Vec) -> bool:
    return leads(glass) and below(0.0, dot(n, glass.through), "no angle outside")


def goes_through(glass: Glass, n: Vec, l: Vec) -> bool:
    return glass.transmission.v > 0.0 and below(dot(n, l), 0.0, "the light against a transmissive surface")


def dielectric_seen(dielectric: Vec, glass: Glass, n: Vec) -> Vec:
    if not glass.transmission.v > 0.0 or not glass.bend.v < 1.0:
        return dielectric
    visit("seen from inside")
    if not lets_out(glass, n):
        return Vec(1.0, 1.0, 1.0, 1.0)
    f = sm.fresnel_schlick(dot(n, glass.through), dielectric)
    return Vec(f.x, f.y, f.z, rmax(f.x, rmax(f.y, f.z)))


def through_share(albedo: Vec, metallic: Real, reflectance: Vec, energy: Vec, glass: Glass) -> Vec:
    kept = sm.each(sm.saturate, 1.0 - sm.specular_albedo(energy, reflectance))
    return kept * (1.0 - metallic) * glass.transmission * albedo


def narrow_mirror_density(n: Vec, u: Vec, l: Vec, alpha: Real) -> Real:
    """D G1 / (4 n.u): GGX over the visible normals, by the tangent of the half vector's angle."""
    h = u + l
    if below(dot(h, h), 1e-12, "no half vector") or not below(0.0, dot(n, h), "a half vector behind the surface"):
        visit("no microfacet mirrors it")
        return Real(0.0)
    h = normalize(h)
    aside = sm.cross(n, h)
    a2 = alpha * alpha
    spread = dot(n, h) * dot(n, h) * a2 + dot(aside, aside)
    down = rmax(dot(n, u), 1e-4)
    g1 = 2.0 * down / (down + sm.sqrt(a2 + (1.0 - a2) * down * down))
    return a2 / (real(sm.PI) * spread * spread) * g1 / (4.0 * down)


def through_density(glass: Glass, n: Vec, l: Vec) -> Real:
    down = -dot(n, l)
    if not below(0.0, down, "the light against the surface's far side") or not glass.through_alpha.v > 0.0:
        visit("no density")
        return Real(0.0)
    if not lets_out(glass, n):
        return Real(0.0)
    visit("a frosted lobe")
    return (narrow_mirror_density(n, glass.through, l + n * (2.0 * down), glass.through_alpha)
            + narrow_mirror_density(n, glass.through, l, glass.through_alpha))


def medium_along(glass: Glass, n: Vec, l: Vec, medium: Vec) -> Vec:
    if goes_through(glass, n, l) and glass.thickness.v > 0.0:
        visit("into a body")
        return glass.absorption
    return medium


def body_left(absorption: Vec, length: Real) -> Vec:
    return sm.each(lambda channel: exp_(-channel * length), absorption)


def behind_level(glass: Glass, focal: Real, beyond: Real) -> Real:
    bends = real(1.41421356) * glass.bend if glass.thickness.v > 0.0 else Real(1.0)
    return log2(1.0 + 1.2 * focal * (2.0 * glass.through_alpha * bends) * sm.saturate(beyond))
