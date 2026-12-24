"""The f64 model of layered_brdf.slang and layered_bounce.slang, and of surface_lighting.slang's layers."""
from collections.abc import Callable
from dataclasses import dataclass, replace

import shader_model as sm
import shader_model_estimator as se
from shader_model import Real, Surface, Vec, below, dot, normalize, real, rmax, visit

PLAIN_DIELECTRIC = (0.04, 0.04, 0.04, 1.0)
LUMA = (0.2126, 0.7152, 0.0722)


@dataclass(frozen=True)
class Layers:
    coat: Real
    coat_roughness: Real
    coat_normal: Vec
    coat_energy: Vec


def no_layers() -> Layers:
    return Layers(Real(0.0), Real(0.0), Vec(0.0, 0.0, 0.0), Vec(0.0, 0.0))


def has_layers(layers: Layers) -> bool:
    return layers.coat.v > 0.0


def material_layers(lobes: Vec, vertex_normal: Vec) -> Layers:
    return replace(no_layers(), coat=lobes.x, coat_roughness=sm.min_roughness(lobes.y), coat_normal=vertex_normal)


# ---- common/layered_brdf.slang ----


def coat_albedo(layers: Layers) -> Real:
    return layers.coat * sm.specular_albedo(layers.coat_energy, Vec(*PLAIN_DIELECTRIC)).x


def coat_transmission(layers: Layers) -> Real:
    return 1.0 - coat_albedo(layers)


def layers_toward(layers: Layers, n: Vec, v: Vec, roughness: Real) -> tuple[Layers, Vec]:
    """The layers with their view-dependent terms, and the base's energy."""
    if layers.coat.v > 0.0:
        visit("coated")
        if below(dot(layers.coat_normal, v), 1e-4, "the coat's normal against the viewer"):
            visit("the shading normal carries the coat")
            layers = replace(layers, coat_normal=n)
        facing = dot(layers.coat_normal, v)
        layers = replace(layers, coat_energy=sm.ggx_energy(facing, layers.coat_roughness))
    return layers, sm.ggx_energy(dot(n, v), roughness)


def layers_face(layers: Layers, n: Vec, l: Vec) -> bool:
    if below(0.0, dot(n, l), "the light against the surface"):
        return True
    if layers.coat.v > 0.0 and below(0.0, dot(layers.coat_normal, l), "the light against the coat"):
        visit("only the coat faces the light")
        return True
    return False


def coat_surface(s: Surface, layers: Layers) -> Surface:
    """The coat by itself: a black dielectric."""
    return replace(s, n=layers.coat_normal, albedo=Vec(0.0, 0.0, 0.0), metallic=Real(0.0),
                   roughness=layers.coat_roughness, reflectance=Vec(*PLAIN_DIELECTRIC))


def layered_brdf(s: Surface, radiance: Vec, layers: Layers, sampled: bool) -> Vec:
    remap = sm.smith_k_sampled if sampled else sm.smith_k_analytic
    base = sm.brdf_smith_k(s, radiance, remap(s.roughness))
    if not layers.coat.v > 0.0:
        visit("no coat")
        return base
    coat = sm.brdf_smith_k(coat_surface(s, layers), radiance, remap(layers.coat_roughness))
    return base * coat_transmission(layers) + coat * layers.coat


def layered_direct(s: Surface, radiance: Vec, layers: Layers) -> Vec:
    return layered_brdf(s, radiance, layers, sampled=False)


def layered_sampled(s: Surface, layers: Layers) -> Vec:
    return layered_brdf(s, Vec(1.0, 1.0, 1.0), layers, sampled=True)


def layered_ambient(s: Surface, energy: Vec, layers: Layers, light: Callable[[Surface, Vec], Vec]) -> Vec:
    """ambient.slang's, over `light`, which gives a surface its share of the sky."""
    base = light(s, energy)
    if not layers.coat.v > 0.0:
        return base
    return base * coat_transmission(layers) + light(coat_surface(s, layers), layers.coat_energy) * layers.coat


# ---- common/layered_bounce.slang ----


def layered_chances(s: Surface, energy: Vec, layers: Layers) -> Vec:
    luma = Vec(*LUMA)
    mirrored = sm.specular_albedo(energy, s.reflectance)
    scattered = sm.each(sm.saturate, 1.0 - mirrored) * (1.0 - s.metallic) * s.albedo
    below_coat = coat_transmission(layers)
    shares = (coat_albedo(layers), below_coat * dot(mirrored, luma), below_coat * dot(scattered, luma))
    chances = []
    for share in shares:
        if share.v > 0.0:
            if share.v < 0.1:
                visit("a weak lobe's floor")
            chances.append(rmax(share, 0.1))
        else:
            visit("a lobe that is not there")
            chances.append(Real(0.0))
    return Vec(*chances) / (chances[0] + chances[1] + chances[2])


def layered_pdf(s: Surface, l: Vec, layers: Layers, chances: Vec) -> Real:
    h = normalize(s.v + l)
    base = se.ggx_visible_normal_pdf(rmax(dot(s.n, s.v), 1e-4), rmax(dot(s.n, h), 0.0), s.roughness * s.roughness)
    pdf = chances.y * base + chances.z * rmax(dot(s.n, l), 0.0) / sm.PI
    if chances.x.v > 0.0:
        n, alpha = layers.coat_normal, layers.coat_roughness * layers.coat_roughness
        pdf = pdf + chances.x * se.ggx_visible_normal_pdf(rmax(dot(n, s.v), 1e-4), rmax(dot(n, h), 0.0), alpha)
    return pdf


def mirrored_direction(n: Vec, v: Vec, alpha: Real, u: Vec) -> Vec:
    t, b = se.orthonormal_basis(n)
    h = se.sample_ggx_visible_normal(Vec(dot(v, t), dot(v, b), dot(v, n)), alpha, u)
    return normalize(sm.reflect(-v, t * h.x + b * h.y + n * h.z))


def scattered_direction(n: Vec, u: Vec) -> Vec:
    theta = 2.0 * real(sm.PI) * u.x
    z = 2.0 * u.y - 1.0
    r = sm.sqrt(rmax(1.0 - z * z, 0.0))
    direction = n + Vec(r * sm.cos(theta), r * sm.sin(theta), z)
    return normalize(n if below(dot(direction, direction), 1e-8, "lobe tip") else direction)


def drawn_direction(s: Surface, layers: Layers, chances: Vec, u: Vec) -> Vec:
    glossy = chances.x + chances.y
    if below(u.x, chances.x, "the coat's lobe"):
        visit("coat lobe")
        alpha = layers.coat_roughness * layers.coat_roughness
        return mirrored_direction(layers.coat_normal, s.v, alpha, Vec(u.x / chances.x, u.y))
    if below(u.x, glossy, "the base's lobe"):
        visit("base lobe")
        return mirrored_direction(s.n, s.v, s.roughness * s.roughness, Vec((u.x - chances.x) / chances.y, u.y))
    visit("cosine lobe")
    return scattered_direction(s.n, Vec(sm.saturate((u.x - glossy) / rmax(chances.z, 1e-6)), u.y))


def layered_bounce(s: Surface, face_normal: Vec, energy: Vec, layers: Layers,
                   rng: se.PathRng) -> tuple[Vec, Vec, se.PathRng]:
    """`s.l` is unused; the direction, its weight and the numbers left."""
    if not has_layers(layers):
        visit("no layers")
        return se.sample_bounce(s, face_normal, rng)
    chances = layered_chances(s, energy, layers)
    u, rng = se.rng_next_pair(rng)
    l = drawn_direction(s, layers, chances, u)
    if not below(0.0, dot(face_normal, l), "below the face") or not layers_face(layers, s.n, l):
        visit("the path ends below a surface")
        return l, Vec(0.0, 0.0, 0.0), rng
    return l, layered_sampled(replace(s, l=l), layers) / rmax(layered_pdf(s, l, layers, chances), 1e-6), rng
