"""specular_aa's cases and evaluation for generate-shader-vectors.py."""
import shader_model as sm
import shader_model_specular_aa as ss
from shader_vector_format import (
    SMOOTH,
    Draw,
    Module,
    Values,
    flat,
    merged,
    one,
    out,
    ports,
)


def evaluate_specular_aa(i: Values) -> dict[str, list[float]]:
    return {"roughness_over_pixel": flat(ss.roughness_over_pixel(one(i, "roughness"), sm.vec3(i["across"]), sm.vec3(i["down"])))}


def specular_aa_cases() -> list[tuple[str, Values]]:
    base: Values = {"roughness": [0.1], "across": [0.1, 0.05, 0.0], "down": [0.0, 0.08, 0.02]}
    rows: list[tuple[str, Values]] = [
        ("a small ball's sharp lobe", {}),
        ("a flat surface keeps its roughness", {"across": [0.0] * 3, "down": [0.0] * 3, "roughness": [0.3]}),
        ("a silhouette is held to the limit", {"across": [0.9, -0.6, 0.2]}),
        ("a matte surface hardly changes", {"roughness": [1.0]}),
        ("a mirror", {"roughness": [0.0]}),
    ]
    draw = Draw(103)
    rows += [(f"seeded pixel {index}", {
        "roughness": [draw.num(0.05, 1.0)], "across": draw.nums(-0.3, 0.3), "down": draw.nums(-0.3, 0.3),
    }) for index in range(8)]
    return merged(base, rows)


MODULES = [
    Module("specular_aa", ports("roughness across:3 down:3"), [out("roughness_over_pixel", 1, SMOOTH)],
           evaluate_specular_aa, specular_aa_cases(), {"held to the limit", "widened by its normals"}),
]
