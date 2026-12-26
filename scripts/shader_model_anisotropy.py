"""The reference model of common/anisotropy.slang."""
import shader_model as sm
import shader_model_estimator as se
from shader_model import (
    Num,
    Real,
    Vec,
    below,
    cross,
    dot,
    lerp,
    normalize,
    real,
    rmax,
    sqrt,
    visit,
)

SAMPLES = 32
FIRST_TURN = 0.90625


def stretched_alpha(roughness: Real, strength: Real) -> Vec:
    r = sm.min_roughness(roughness)
    across, share = r * r, strength * strength
    return Vec(across * (1.0 - share) + 1.0 * share, across)


def stretched_frame(n: Vec, stretch: Vec, direction: Vec) -> Vec:
    return Vec(dot(direction, stretch), dot(direction, cross(n, stretch)), dot(direction, n))


def stretched_distribution(h: Vec, alpha: Vec) -> Real:
    x, y = h.x / alpha.x, h.y / alpha.y
    d = x * x + y * y + h.z * h.z
    return 1.0 / (sm.PI * alpha.x * alpha.y * d * d)


def stretched_roughness(direction: Vec, alpha: Vec) -> Real:
    x, y = direction.x * direction.x, direction.y * direction.y
    aside = x + y
    if aside.v > 1e-12:
        wide = (alpha.x * alpha.x * x + alpha.y * alpha.y * y) / aside
    else:
        visit("along the normal")
        wide = alpha.x * alpha.y
    return sqrt(sqrt(wide))


def stretched_masking(direction: Vec, alpha: Vec, sampled: bool) -> Real:
    roughness = stretched_roughness(direction, alpha)
    k = sm.smith_k_sampled(roughness) if sampled else sm.smith_k_analytic(roughness)
    cosine = rmax(direction.z, 1e-4)
    return cosine / (cosine * (1.0 - k) + k)


def stretched_normal(v: Vec, alpha: Vec, u: Vec) -> Vec:
    h = se.sample_ggx_visible_normal(normalize(Vec(alpha.x * v.x, alpha.y * v.y, v.z)), real(1.0), u)
    return normalize(Vec(alpha.x * h.x, alpha.y * h.y, h.z))


def view_reach(v: Vec, alpha: Vec) -> Real:
    """Smith's exact masking of `v` is 2 v.z over v.z and this."""
    x, y = alpha.x * v.x, alpha.y * v.y
    return sqrt(x * x + y * y + v.z * v.z)


def stretched_pdf(v: Vec, h: Vec, alpha: Vec) -> Real:
    seen = Vec(v.x, v.y, rmax(v.z, 1e-4))
    return stretched_distribution(h, alpha) / (2.0 * (seen.z + view_reach(seen, alpha)))


def stretched_energy(v: Vec, alpha: Vec, samples: int = SAMPLES) -> Vec:
    view = Vec(v.x, v.y, rmax(v.z, 1e-4))
    kept = Vec(0.0, 0.0)
    for i in range(samples):
        turn = real(float(i)) * 0.6180340 + FIRST_TURN
        u = Vec((float(i) + 0.5) / real(float(samples)), turn - float(int(turn.v)))
        h = stretched_normal(view, alpha, u)
        v_dot_h = dot(view, h)
        l = h * (2.0 * v_dot_h) - view
        if l.z.v <= 0.0:
            continue
        grazing = sm.pow_(sm.clamp(1.0 - v_dot_h, 0.0, 1.0), 5.0)
        kept = kept + Vec(1.0 - grazing, grazing) * stretched_masking(l, alpha, sampled=True)
    exact = 2.0 * view.z / (view.z + view_reach(view, alpha))
    return kept * (stretched_masking(view, alpha, sampled=True) / (exact * float(samples)))


def stretched_brdf(v: Vec, l: Vec, albedo: Vec, metallic: Real, alpha: Vec, reflectance: Vec, radiance: Vec, energy: Vec,
                   sampled: bool) -> Vec:
    if not below(0.0, l.z, "the light against the stretched lobe"):
        visit("light below the stretched lobe")
        return Vec(0.0, 0.0, 0.0)
    h = normalize(v + l)
    masking = stretched_masking(v, alpha, sampled) * stretched_masking(l, alpha, sampled)
    shape = stretched_distribution(h, alpha) * masking / rmax(4.0 * rmax(v.z, 1e-4) * l.z, 1e-6)
    fresnel = sm.fresnel_schlick(rmax(dot(h, v), 0.0), reflectance)
    specular = sm.multiscatter_gain(energy, reflectance) * fresnel * shape
    left = sm.each(sm.saturate, 1.0 - sm.specular_albedo(energy, reflectance))
    return (left * (1.0 - metallic) * sm.lambert_diffuse(albedo) + specular) * radiance * l.z


def stretched_mirror_normal(n: Vec, v: Vec, stretch: Vec, roughness: Real, strength: Num) -> Vec:
    across = cross(n, stretch)
    band = v - across * dot(across, v)
    if below(dot(band, band), 1e-4, "the view against the grooves"):
        visit("a view along the grooves")
        return n
    even = 1.0 - strength * (1.0 - roughness)
    even = even * even
    return normalize(lerp(normalize(band), n, even * even))
