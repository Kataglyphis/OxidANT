"""The f64 model of layered_brdf.slang and layered_bounce.slang, and of surface_lighting.slang's layers."""
from collections.abc import Callable
from dataclasses import dataclass, replace

import shader_model as sm
import shader_model_estimator as se
import shader_model_sheen as ss
from shader_model import Real, Surface, Vec, below, dot, normalize, real, rmax, visit

PLAIN_DIELECTRIC = (0.04, 0.04, 0.04, 1.0)
LUMA = (0.2126, 0.7152, 0.0722)


@dataclass(frozen=True)
class Layers:
    coat: Real
    coat_roughness: Real
    coat_normal: Vec
    coat_energy: Vec
    sheen: Vec
    sheen_roughness: Real
    sheen_seen: Real


def no_layers() -> Layers:
    return Layers(Real(0.0), Real(0.0), Vec(0.0, 0.0, 0.0), Vec(0.0, 0.0), Vec(0.0, 0.0, 0.0), Real(0.0), Real(0.0))


def has_sheen(layers: Layers) -> bool:
    return max(c.v for c in layers.sheen.c) > 0.0


def has_layers(layers: Layers) -> bool:
    return layers.coat.v > 0.0 or has_sheen(layers)


def material_layers(lobes: Vec, sheen: Vec, vertex_normal: Vec) -> Layers:
    return replace(no_layers(), coat=lobes.x, coat_roughness=sm.min_roughness(lobes.y), coat_normal=vertex_normal,
                   sheen=sheen.xyz, sheen_roughness=rmax(sheen.w, ss.MIN_SHEEN_ROUGHNESS))


# ---- common/layered_brdf.slang ----


def coat_albedo(layers: Layers) -> Real:
    return layers.coat * sm.specular_albedo(layers.coat_energy, Vec(*PLAIN_DIELECTRIC)).x


def coat_transmission(layers: Layers) -> Real:
    return 1.0 - coat_albedo(layers)


def sheen_albedo(layers: Layers) -> Vec:
    return layers.sheen * sm.rmin(layers.sheen_seen, 1.0)


def sheen_transmission(layers: Layers) -> Real:
    kept = sheen_albedo(layers)
    return 1.0 - rmax(kept.x, rmax(kept.y, kept.z))


def layers_toward(layers: Layers, n: Vec, v: Vec, roughness: Real) -> tuple[Layers, Vec]:
    """The layers with their view-dependent terms, and the base's energy."""
    if layers.coat.v > 0.0:
        visit("coated")
        if below(dot(layers.coat_normal, v), 1e-4, "the coat's normal against the viewer"):
            visit("the shading normal carries the coat")
            layers = replace(layers, coat_normal=n)
        facing = dot(layers.coat_normal, v)
        layers = replace(layers, coat_energy=sm.ggx_energy(facing, layers.coat_roughness))
    if has_sheen(layers):
        visit("sheen")
        layers = replace(layers, sheen_seen=ss.sheen_energy(dot(n, v), layers.sheen_roughness))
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
    if has_sheen(layers):
        lobe = ss.sheen_lobe(s.n, s.v, s.l, layers.sheen_roughness)
        base = base * sheen_transmission(layers) + layers.sheen * radiance * (lobe / rmax(layers.sheen_seen, 1.0))
    if not layers.coat.v > 0.0:
        visit("no coat")
        return base
    coat = sm.brdf_smith_k(coat_surface(s, layers), radiance, remap(layers.coat_roughness))
    return base * coat_transmission(layers) + coat * layers.coat


def layered_direct(s: Surface, radiance: Vec, layers: Layers) -> Vec:
    return layered_brdf(s, radiance, layers, sampled=False)


def layered_sampled(s: Surface, layers: Layers) -> Vec:
    return layered_brdf(s, Vec(1.0, 1.0, 1.0), layers, sampled=True)


SkyLight = Callable[[Surface, Vec], tuple[Vec, Vec, Vec]]


def layered_ambient(s: Surface, energy: Vec, layers: Layers, sky: SkyLight) -> Vec:
    """ambient.slang's, over `sky`, which gives a surface's irradiance, reflection and energy."""

    def lit(of: Surface, light: tuple[Vec, Vec, Vec]) -> Vec:
        return sm.ambient_split_sum(light[0], light[1], of.albedo, of.metallic, of.reflectance, light[2])

    light = sky(s, energy)
    base = lit(s, light)
    if has_sheen(layers):
        base = base * sheen_transmission(layers) + sheen_albedo(layers) * light[0]
    if not layers.coat.v > 0.0:
        return base
    coat = coat_surface(s, layers)
    return base * coat_transmission(layers) + lit(coat, sky(coat, layers.coat_energy)) * layers.coat


# ---- common/layered_bounce.slang ----


def layered_chances(s: Surface, energy: Vec, layers: Layers) -> Vec:
    luma = Vec(*LUMA)
    mirrored = sm.specular_albedo(energy, s.reflectance)
    scattered = sm.each(sm.saturate, 1.0 - mirrored) * (1.0 - s.metallic) * s.albedo
    under_coat = coat_transmission(layers)
    under_all = under_coat * sheen_transmission(layers)
    shares = (coat_albedo(layers), under_all * dot(mirrored, luma), under_all * dot(scattered, luma),
              under_coat * dot(sheen_albedo(layers), luma))
    chances = []
    for share in shares:
        if share.v > 0.0:
            if share.v < 0.1:
                visit("a weak lobe's floor")
            chances.append(rmax(share, 0.1))
        else:
            visit("a lobe that is not there")
            chances.append(Real(0.0))
    return Vec(*chances) / (chances[0] + chances[1] + chances[2] + chances[3])


def layered_pdf(s: Surface, l: Vec, layers: Layers, chances: Vec) -> Real:
    h = normalize(s.v + l)
    base = se.ggx_visible_normal_pdf(rmax(dot(s.n, s.v), 1e-4), rmax(dot(s.n, h), 0.0), s.roughness * s.roughness)
    pdf = chances.y * base + chances.z * rmax(dot(s.n, l), 0.0) / sm.PI
    if below(0.0, dot(s.n, l), "the light against the sheen's hemisphere"):
        pdf = pdf + chances.w / (2.0 * real(sm.PI))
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


def even_direction(n: Vec, u: Vec) -> Vec:
    t, b = se.orthonormal_basis(n)
    phi = 2.0 * real(sm.PI) * u.x
    across = sm.sqrt(rmax(1.0 - u.y * u.y, 0.0))
    return normalize(t * (across * sm.cos(phi)) + b * (across * sm.sin(phi)) + n * u.y)


def drawn_direction(s: Surface, layers: Layers, chances: Vec, u: Vec) -> Vec:
    glossy = chances.x + chances.y
    if below(u.x, chances.x, "the coat's lobe"):
        visit("coat lobe")
        alpha = layers.coat_roughness * layers.coat_roughness
        return mirrored_direction(layers.coat_normal, s.v, alpha, Vec(u.x / chances.x, u.y))
    if below(u.x, glossy, "the base's lobe"):
        visit("base lobe")
        return mirrored_direction(s.n, s.v, s.roughness * s.roughness, Vec((u.x - chances.x) / chances.y, u.y))
    if chances.w.v > 0.0 and not below(u.x, glossy + chances.z, "the cosine lobe"):
        visit("sheen lobe")
        return even_direction(s.n, Vec(sm.saturate((u.x - glossy - chances.z) / chances.w), u.y))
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
