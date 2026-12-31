"""sheen's cases and evaluation for generate-shader-vectors.py."""
import shader_model as sm
import shader_model_sheen as ss
from shader_vector_format import (
    CHAINED,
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


def evaluate_sheen(i: Values) -> dict[str, list[float]]:
    cosine, roughness = one(i, "cosine"), one(i, "roughness")
    return {
        "sheen_distribution": flat(ss.sheen_distribution(cosine, roughness)),
        "sheen_hiding": flat(ss.sheen_hiding(cosine, roughness)),
        "sheen_lobe": flat(ss.sheen_lobe(*(sm.vec3(i[name]) for name in ("n", "v", "l")), roughness)),
        "sheen_energy": [ss.sheen_integral(i["cosine"][0], i["roughness"][0])],
    }


def sheen_cases() -> list[tuple[str, Values]]:
    base: Values = {
        "n": [0.0, 1.0, 0.0], "v": unit(0.8, 0.4, 0.3), "l": unit(-0.4, 0.3, 0.6), "cosine": [0.4], "roughness": [0.5],
    }
    rows: list[tuple[str, Values]] = [
        ("velvet from the side", {}),
        ("a felt's wide lobe, seen head on", {"roughness": [1.0], "cosine": [1.0]}),
        ("a felt's wide lobe at the horizon", {"roughness": [1.0], "cosine": [0.02]}),
        ("a satin rim at a grazing angle", {"roughness": [0.3], "cosine": [0.05], "v": unit(1.0, 0.06, 0.1)}),
        ("the smoothest lobe drawn, at its rim", {"roughness": [0.07], "cosine": [0.025], "l": unit(0.9, 0.05, -0.2)}),
        ("the smoothest lobe drawn, off its rim", {"roughness": [0.07], "cosine": [0.3]}),
        ("a view along the normal", {"v": [0.0, 1.0, 0.0], "cosine": [0.98]}),
        ("a light below the surface", {"l": unit(0.3, -0.5, 0.2)}),
        ("a view past the horizon keeps the floor", {"v": unit(1.0, -0.05, 0.1), "roughness": [0.8], "cosine": [0.15]}),
    ]
    draw = Draw(43)
    for index in range(7):
        n = draw.direction()
        rows.append((f"seeded sheen {index}", {
            "n": n, "v": draw.direction(n), "l": draw.direction(n), "cosine": [draw.num(0.02, 0.98)],
            "roughness": [draw.num(0.25, 1.0)]}))
    return merged(base, rows)


MODULES = [
    Module("sheen", ports("n:3 v:3 l:3 cosine roughness"), [
        out("sheen_distribution", 1, CHAINED), out("sheen_hiding", 1, CHAINED), out("sheen_lobe", 1, CHAINED),
        out("sheen_energy", 1, (0.0075, 0.0)),
    ], evaluate_sheen, sheen_cases(), {"a grazing direction's hiding", "no sheen from below"}),
]
