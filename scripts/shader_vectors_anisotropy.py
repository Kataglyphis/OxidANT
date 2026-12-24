"""anisotropy's cases and evaluation for generate-shader-vectors.py."""
import shader_model as sm
import shader_model_anisotropy as an
from shader_vector_format import (
    CHAINED,
    SMOOTH,
    Draw,
    Module,
    Values,
    flat,
    merged,
    one,
    out,
    ports,
    unit,
)


def evaluate_anisotropy(i: Values) -> dict[str, list[float]]:
    n, stretch, world_v, albedo = (sm.vec3(i[name]) for name in ("n", "stretch", "v", "albedo"))
    metallic, roughness, strength = (one(i, name) for name in ("metallic", "roughness", "strength"))
    reflectance, radiance = sm.Vec(*i["reflectance"]), sm.vec3(i["radiance"])
    alpha = an.stretched_alpha(roughness, strength)
    v, l = an.stretched_frame(n, stretch, world_v), an.stretched_frame(n, stretch, sm.vec3(i["l"]))
    h, energy = sm.normalize(v + l), an.stretched_energy(v, alpha)
    return {
        "stretched_alpha": flat(alpha),
        "stretched_frame": flat(l),
        "stretched_distribution": flat(an.stretched_distribution(h, alpha)),
        "stretched_roughness": flat(an.stretched_roughness(l, alpha)),
        "stretched_masking": flat(an.stretched_masking(l, alpha, sampled=True)),
        "stretched_masking.analytic": flat(an.stretched_masking(l, alpha, sampled=False)),
        "stretched_normal": flat(an.stretched_normal(v, alpha, sm.Vec(*i["u"]))),
        "stretched_pdf": flat(an.stretched_pdf(v, h, alpha)),
        "stretched_energy": flat(energy),
        "stretched_energy.integral": flat(an.stretched_energy(v, alpha, samples=2048)),
        "stretched_brdf": flat(an.stretched_brdf(v, l, albedo, metallic, alpha, reflectance, radiance, energy, sampled=True)),
        "stretched_brdf.analytic": flat(
            an.stretched_brdf(v, l, albedo, metallic, alpha, reflectance, radiance, energy, sampled=False)),
        "stretched_mirror_normal": flat(an.stretched_mirror_normal(n, world_v, stretch, roughness, strength)),
    }


def anisotropy_cases() -> list[tuple[str, Values]]:
    base: Values = {
        "n": [0.0, 1.0, 0.0], "stretch": [1.0, 0.0, 0.0], "v": unit(0.3, 0.8, 0.4), "l": unit(-0.6, 0.7, -0.3),
        "albedo": [0.9, 0.6, 0.3], "metallic": [1.0], "roughness": [0.4], "strength": [0.7],
        "reflectance": [0.9, 0.6, 0.3, 1.0], "radiance": [2.0, 2.0, 1.0], "u": [0.3, 0.7],
    }
    rows: list[tuple[str, Values]] = [
        ("brushed copper", {}),
        ("the same turned a quarter: the highlight lies across", {"stretch": [0.0, 0.0, 1.0]}),
        ("a round lobe at strength 0", {"strength": [0.0]}),
        ("a full stretch: the widest lobe there is", {"strength": [1.0], "roughness": [0.3]}),
        ("a rough surface has little to stretch", {"roughness": [1.0]}),
        ("a roughness below the floor", {"roughness": [0.01], "l": unit(-0.32, 0.8, -0.4)}),
        ("a view and a light along the normal", {"v": [0.0, 1.0, 0.0], "l": [0.0, 1.0, 0.0]}),
        ("a view along the grooves keeps the normal", {"v": [0.0, 0.0, 1.0], "l": unit(0.1, 0.9, -0.5)}),
        ("a grazing view along the stretch", {"v": unit(1.0, 0.08, 0.1)}),
        ("a grazing view across the stretch", {"v": unit(0.1, 0.08, 1.0), "roughness": [0.6]}),
        ("a light below the surface", {"l": unit(0.3, -0.5, 0.2)}),
        ("a brushed dielectric", {"metallic": [0.0], "reflectance": [0.04, 0.04, 0.04, 1.0]}),
    ]
    draw = Draw(46)
    for index in range(6):
        n = draw.direction()
        rows.append((f"seeded stretch {index}", {
            "n": n, "stretch": across(n, draw), "v": draw.direction(n), "l": draw.direction(n), "albedo": draw.nums(0.0, 1.0),
            "metallic": [draw.num(0.0, 1.0)], "roughness": [draw.num(0.25, 1.0)], "strength": [draw.num(0.1, 1.0)],
            "u": draw.nums(0.05, 0.95, 2)}))
    return merged(base, rows)


def across(n: list[float], draw: Draw) -> list[float]:
    """A direction at right angles to `n`."""
    other = draw.direction()
    return unit(n[1] * other[2] - n[2] * other[1], n[2] * other[0] - n[0] * other[2], n[0] * other[1] - n[1] * other[0])


MODULES = [
    Module("anisotropy", ports("n:3 stretch:3 v:3 l:3 albedo:3 metallic roughness strength reflectance:4 radiance:3 u:2"), [
        out("stretched_alpha", 2, SMOOTH), out("stretched_frame", 3, SMOOTH), out("stretched_distribution", 1, CHAINED),
        out("stretched_roughness", 1, CHAINED), out("stretched_masking", 1, CHAINED),
        out("stretched_masking.analytic", 1, CHAINED), out("stretched_normal", 3, CHAINED), out("stretched_pdf", 1, CHAINED),
        out("stretched_energy", 2, CHAINED),
        # Against 2048 samples, which the shader's 32 meet to about a fiftieth.
        out("stretched_energy.integral", 2, (0.01, 0.02)),
        out("stretched_brdf", 3, CHAINED), out("stretched_brdf.analytic", 3, CHAINED),
        out("stretched_mirror_normal", 3, CHAINED),
    ], evaluate_anisotropy, anisotropy_cases(), {
        "along the normal", "light below the stretched lobe", "a view along the grooves"}),
]
