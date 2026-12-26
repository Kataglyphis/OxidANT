"""The f64 model of layered_brdf.slang and layered_bounce.slang, and of surface_lighting.slang's layers."""
from collections.abc import Callable
from dataclasses import dataclass, replace

import shader_model as sm
import shader_model_anisotropy as an
import shader_model_estimator as se
import shader_model_sheen as ss
import shader_model_transmission as tr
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
    anisotropy: Real
    stretch: Vec
    stretch_alpha: Vec
    glass: tr.Glass
    # lay_film's row: how much of the film shows, its index, its nanometres.
    film: Vec


def no_layers() -> Layers:
    return Layers(Real(0.0), Real(0.0), Vec(0.0, 0.0, 0.0), Vec(0.0, 0.0), Vec(0.0, 0.0, 0.0), Real(0.0), Real(0.0),
                  Real(0.0), Vec(0.0, 0.0, 0.0), Vec(0.0, 0.0), tr.no_glass(), Vec(0.0, 1.0, 0.0))


def has_sheen(layers: Layers) -> bool:
    return max(c.v for c in layers.sheen.c) > 0.0


def has_layers(layers: Layers) -> bool:
    return layers.coat.v > 0.0 or has_sheen(layers) or layers.anisotropy.v > 0.0 or layers.glass.transmission.v > 0.0 \
        or layers.film.x.v > 0.0


def material_layers(lobes: Vec, sheen: Vec, normal: Vec, tangent: Vec, front_face: bool = True) -> Layers:
    t = sm.normalize_or(tangent.xyz - normal * dot(normal, tangent.xyz), Vec(0.0, 0.0, 0.0))
    stretch = t * sm.cos(lobes.w) + sm.cross(normal, t) * (sm.sin(lobes.w) * tangent.w)
    return replace(no_layers(), coat=lobes.x, coat_roughness=sm.min_roughness(lobes.y),
                   coat_normal=normal if front_face else -normal, sheen=sheen.xyz,
                   sheen_roughness=rmax(sheen.w, ss.MIN_SHEEN_ROUGHNESS), anisotropy=lobes.z, stretch=stretch)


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


def layers_transmission(layers: Layers) -> Real:
    return coat_transmission(layers) * sheen_transmission(layers)


def layered_albedo(base: Vec, layers: Layers) -> Vec:
    return base * layers_transmission(layers) + sheen_albedo(layers) * coat_transmission(layers) + coat_albedo(layers)


def coat_toward(layers: Layers, n: Vec, v: Vec) -> Layers:
    if not layers.coat.v > 0.0:
        return layers
    visit("coated")
    if below(dot(layers.coat_normal, v), 1e-4, "the coat's normal against the viewer"):
        visit("the shading normal carries the coat")
        layers = replace(layers, coat_normal=n)
    facing = dot(layers.coat_normal, v)
    return replace(layers, coat_energy=sm.ggx_energy(facing, layers.coat_roughness))


def layers_toward(layers: Layers, n: Vec, v: Vec, roughness: Real) -> tuple[Layers, Vec]:
    """The layers with their view-dependent terms, and the base's energy."""
    layers = coat_toward(layers, n, v)
    if has_sheen(layers):
        visit("sheen")
        layers = replace(layers, sheen_seen=ss.sheen_energy(dot(n, v), layers.sheen_roughness))
    if layers.glass.transmission.v > 0.0:
        visit("a transmissive base")
        layers = replace(layers, glass=tr.glass_toward(layers.glass, n, v))
    if layers.anisotropy.v > 0.0:
        stretch = layers.stretch - n * dot(n, layers.stretch)
        if below(dot(stretch, stretch), 1e-4, "the stretch along the normal"):
            visit("no direction to stretch along")
            layers = replace(layers, anisotropy=Real(0.0))
        else:
            visit("a stretched base")
            layers = replace(layers, stretch=normalize(stretch),
                             stretch_alpha=an.stretched_alpha(roughness, layers.anisotropy))
            return layers, an.stretched_energy(an.stretched_frame(n, layers.stretch, v), layers.stretch_alpha)
    return layers, sm.ggx_energy(dot(n, v), roughness)


def layers_face(layers: Layers, n: Vec, l: Vec) -> bool:
    if below(0.0, dot(n, l), "the light against the surface"):
        return True
    if tr.goes_through(layers.glass, n, l):
        visit("light from behind")
        return True
    if layers.coat.v > 0.0 and below(0.0, dot(layers.coat_normal, l), "the light against the coat"):
        visit("only the coat faces the light")
        return True
    return False


def coat_surface(s: Surface, layers: Layers) -> Surface:
    """The coat by itself: a black dielectric."""
    return replace(s, n=layers.coat_normal, albedo=Vec(0.0, 0.0, 0.0), metallic=Real(0.0),
                   roughness=layers.coat_roughness, reflectance=Vec(*PLAIN_DIELECTRIC))


def base_brdf(s: Surface, radiance: Vec, energy: Vec, layers: Layers, sampled: bool) -> Vec:
    if layers.anisotropy.v > 0.0:
        v, l = (an.stretched_frame(s.n, layers.stretch, direction) for direction in (s.v, s.l))
        return an.stretched_brdf(v, l, s.albedo, s.metallic, layers.stretch_alpha, s.reflectance, radiance, energy, sampled)
    return sm.brdf_smith_k(s, radiance, (sm.smith_k_sampled if sampled else sm.smith_k_analytic)(s.roughness))


def layered_brdf(s: Surface, radiance: Vec, energy: Vec, layers: Layers, sampled: bool) -> Vec:
    remap = sm.smith_k_sampled if sampled else sm.smith_k_analytic
    if tr.goes_through(layers.glass, s.n, s.l):
        share = tr.through_share(s.albedo, s.metallic, s.reflectance, energy, layers.glass)
        base = share * radiance * tr.through_density(layers.glass, s.n, s.l)
    else:
        scattering = replace(s, albedo=s.albedo * (1.0 - layers.glass.transmission))
        base = base_brdf(scattering, radiance, energy, layers, sampled)
    if has_sheen(layers):
        lobe = ss.sheen_lobe(s.n, s.v, s.l, layers.sheen_roughness)
        base = base * sheen_transmission(layers) + layers.sheen * radiance * (lobe / rmax(layers.sheen_seen, 1.0))
    if not layers.coat.v > 0.0:
        visit("no coat")
        return base
    if not below(0.0, dot(layers.coat_normal, s.l), "the light against the coat's far side"):
        return base * coat_transmission(layers)
    coat = sm.brdf_smith_k(coat_surface(s, layers), radiance, remap(layers.coat_roughness))
    return base * coat_transmission(layers) + coat * layers.coat


def layered_view_through(s: Surface, energy: Vec, layers: Layers) -> Vec:
    glass = layers.glass
    if not tr.leads(glass):
        return Vec(0.0, 0.0, 0.0)
    left = tr.through_share(s.albedo, s.metallic, s.reflectance, energy, glass) * layers_transmission(layers)
    if not glass.thickness.v > 0.0:
        return left
    visit("through a body")
    return left * left * tr.body_left(glass.absorption, glass.thickness)


def layered_direct(s: Surface, radiance: Vec, energy: Vec, layers: Layers) -> Vec:
    return layered_brdf(s, radiance, energy, layers, sampled=False)


def layered_sampled(s: Surface, energy: Vec, layers: Layers) -> Vec:
    return layered_brdf(s, Vec(1.0, 1.0, 1.0), energy, layers, sampled=True)


SkyLight = Callable[[Surface, Vec, Vec, Vec], tuple[Vec, Vec, Vec]]


def bent_normal(n: Vec, way: Vec) -> Vec:
    left = n * (2.0 / 3.0) - way
    lift = sm.rmax(0.05 - sm.dot(left, n), 0.0)
    if lift.v > 0.0:
        sm.visit("a way from under the surface")
    return sm.normalize(left + n * lift)


def surface_sky(s: Surface, energy: Vec, layers: Layers, sky: SkyLight, bent: Vec) -> tuple[Vec, Vec, Vec]:
    """ambient.slang's, over `sky`: the irradiance about a way, reflection and energy of a surface and its mirror's normal."""
    if layers.anisotropy.v > 0.0:
        mirror = an.stretched_mirror_normal(s.n, s.v, layers.stretch, s.roughness, layers.anisotropy)
        return (*sky(s, energy, mirror, bent)[:2], energy)
    return sky(s, energy, s.n, bent)


def layered_ambient(s: Surface, energy: Vec, layers: Layers, sky: SkyLight, bent: Vec | None = None) -> Vec:
    bent = bent or s.n

    def lit(of: Surface, light: tuple[Vec, Vec, Vec]) -> Vec:
        return sm.ambient_split_sum(light[0], light[1], of.albedo, of.metallic, of.reflectance, light[2])

    s = replace(s, albedo=s.albedo * (1.0 - layers.glass.transmission))
    light = surface_sky(s, energy, layers, sky, bent)
    base = lit(s, light)
    if has_sheen(layers):
        base = base * sheen_transmission(layers) + sheen_albedo(layers) * light[0]
    if not layers.coat.v > 0.0:
        return base
    coat = coat_surface(s, layers)
    lacquer = lit(coat, sky(coat, layers.coat_energy, coat.n, coat.n))
    return base * coat_transmission(layers) + lacquer * layers.coat


# ---- common/layered_bounce.slang ----


def layered_chances(s: Surface, energy: Vec, layers: Layers) -> Vec:
    luma = Vec(*LUMA)
    mirrored = sm.specular_albedo(energy, s.reflectance)
    passed = sm.each(sm.saturate, 1.0 - mirrored) * (1.0 - s.metallic) * s.albedo
    scattered = passed * (1.0 - layers.glass.transmission)
    under_coat = coat_transmission(layers)
    under_all = layers_transmission(layers)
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
    through = under_all * dot(passed * layers.glass.transmission, luma)
    kept = rmax(through, 0.1) if through.v > 0.0 else Real(0.0)
    return Vec(*chances) / (chances[0] + chances[1] + chances[2] + chances[3] + kept)


def through_chance(chances: Vec, layers: Layers) -> Real:
    if not layers.glass.transmission.v > 0.0 or not tr.leads(layers.glass):
        return Real(0.0)
    return sm.saturate(1.0 - (chances.x + chances.y + chances.z + chances.w))


def base_pdf(s: Surface, h: Vec, layers: Layers) -> Real:
    if layers.anisotropy.v > 0.0:
        v, local = (an.stretched_frame(s.n, layers.stretch, direction) for direction in (s.v, h))
        return an.stretched_pdf(v, local, layers.stretch_alpha)
    return se.ggx_visible_normal_pdf(rmax(dot(s.n, s.v), 1e-4), rmax(dot(s.n, h), 0.0), s.roughness * s.roughness)


def layered_pdf(s: Surface, l: Vec, layers: Layers, chances: Vec) -> Real:
    h = normalize(s.v + l)
    pdf = chances.z * rmax(dot(s.n, l), 0.0) / sm.PI
    if below(0.0, dot(s.n, h), "the half vector against the base"):
        pdf = pdf + chances.y * base_pdf(s, h, layers)
    else:
        visit("a half vector behind the base's normal")
    if below(0.0, dot(s.n, l), "the light against the sheen's hemisphere"):
        pdf = pdf + chances.w / (2.0 * real(sm.PI))
    n, alpha = layers.coat_normal, layers.coat_roughness * layers.coat_roughness
    if chances.x.v > 0.0 and not below(0.0, dot(n, h), "the half vector against the coat"):
        visit("a half vector behind the coat's normal")
    elif chances.x.v > 0.0:
        pdf = pdf + chances.x * se.ggx_visible_normal_pdf(rmax(dot(n, s.v), 1e-4), rmax(dot(n, h), 0.0), alpha)
    return pdf + through_chance(chances, layers) * tr.through_density(layers.glass, s.n, l)


def mirrored_direction(n: Vec, v: Vec, alpha: Real, u: Vec) -> Vec:
    t, b = se.orthonormal_basis(n)
    h = se.sample_ggx_visible_normal(Vec(dot(v, t), dot(v, b), dot(v, n)), alpha, u)
    return normalize(sm.reflect(-v, t * h.x + b * h.y + n * h.z))


def base_direction(s: Surface, layers: Layers, u: Vec) -> Vec:
    if not layers.anisotropy.v > 0.0:
        return mirrored_direction(s.n, s.v, s.roughness * s.roughness, u)
    h = an.stretched_normal(an.stretched_frame(s.n, layers.stretch, s.v), layers.stretch_alpha, u)
    across = sm.cross(s.n, layers.stretch)
    return normalize(sm.reflect(-s.v, layers.stretch * h.x + across * h.y + s.n * h.z))


def scattered_direction(n: Vec, u: Vec) -> Vec:
    theta = 2.0 * real(sm.PI) * u.x
    z = 2.0 * u.y - 1.0
    r = sm.sqrt(rmax(1.0 - z * z, 0.0))
    direction = n + Vec(r * sm.cos(theta), r * sm.sin(theta), z)
    return normalize(n if below(dot(direction, direction), 1e-8, "lobe tip") else direction)


def through_direction(n: Vec, layers: Layers, u: Vec) -> Vec:
    if not layers.glass.through_alpha.v > 0.0 or not tr.leads(layers.glass):
        return -layers.glass.through
    mirrored = mirrored_direction(n, layers.glass.through, layers.glass.through_alpha, u)
    up = dot(n, mirrored)
    if below(up, 0.0, "a direction that leads down already"):
        visit("a microfacet mirrors down")
        return mirrored
    return mirrored - n * (2.0 * up)


def even_direction(n: Vec, u: Vec) -> Vec:
    t, b = se.orthonormal_basis(n)
    phi = 2.0 * real(sm.PI) * u.x
    across = sm.sqrt(rmax(1.0 - u.y * u.y, 0.0))
    return normalize(t * (across * sm.cos(phi)) + b * (across * sm.sin(phi)) + n * u.y)


def drawn_direction(s: Surface, layers: Layers, chances: Vec, u: Vec) -> Vec:
    glossy = chances.x + chances.y
    through = through_chance(chances, layers)
    if through.v > 0.0 and not below(u.x, 1.0 - through, "the transmitted lobe"):
        visit("transmitted lobe")
        return through_direction(s.n, layers, Vec(sm.saturate((u.x - 1.0 + through) / through), u.y))
    if below(u.x, chances.x, "the coat's lobe"):
        visit("coat lobe")
        alpha = layers.coat_roughness * layers.coat_roughness
        return mirrored_direction(layers.coat_normal, s.v, alpha, Vec(u.x / chances.x, u.y))
    if below(u.x, glossy, "the base's lobe"):
        visit("base lobe")
        return base_direction(s, layers, Vec((u.x - chances.x) / chances.y, u.y))
    if chances.w.v > 0.0 and not below(u.x, glossy + chances.z, "the cosine lobe"):
        visit("sheen lobe")
        return even_direction(s.n, Vec(sm.saturate((u.x - glossy - chances.z) / chances.w), u.y))
    visit("cosine lobe")
    return scattered_direction(s.n, Vec(sm.saturate((u.x - glossy) / rmax(chances.z, 1e-6)), u.y))


def layered_towards(s: Surface, direction: Vec, face_normal: Vec, energy: Vec, layers: Layers) -> tuple[Vec, Vec, Real]:
    """`s.l` is unused; the unit direction, its weight f n.l / pdf and that density."""
    if not has_layers(layers):
        return se.bounce_towards(s, direction, face_normal)
    l = normalize(direction)
    side = -1.0 if tr.goes_through(layers.glass, s.n, l) else 1.0
    if not below(0.0, dot(face_normal, l) * side, "below the face") or not layers_face(layers, s.n, l):
        visit("the path ends below a surface")
        return l, Vec(0.0, 0.0, 0.0), Real(0.0)
    pdf = layered_pdf(s, l, layers, layered_chances(s, energy, layers))
    return l, layered_sampled(replace(s, l=l), energy, layers) / rmax(pdf, 1e-6), pdf


def layered_bounce(s: Surface, face_normal: Vec, energy: Vec, layers: Layers,
                   rng: se.PathRng) -> tuple[Vec, Vec, Real, se.PathRng]:
    """`s.l` is unused; the direction, its weight, its density and the numbers left."""
    if not has_layers(layers):
        visit("no layers")
        return se.sample_bounce(s, face_normal, rng)
    chances = layered_chances(s, energy, layers)
    u, rng = se.rng_next_pair(rng)
    through = through_chance(chances, layers)
    if through.v > 0.0 and not layers.glass.through_alpha.v > 0.0 and not below(u.x, 1.0 - through, "the clear lobe"):
        visit("straight through clear glass")
        direction = through_direction(s.n, layers, u)
        share = tr.through_share(s.albedo, s.metallic, s.reflectance, energy, layers.glass)
        open_side = below(dot(face_normal, direction), 0.0, "the face against the way through")
        weight = share * (layers_transmission(layers) / through) * (1.0 if open_side else 0.0)
        return direction, weight, Real(tr.CLEAR_DENSITY), rng
    return *layered_towards(s, drawn_direction(s, layers, chances, u), face_normal, energy, layers), rng
