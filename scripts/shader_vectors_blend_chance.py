"""blend_chance's cases and evaluation for generate-shader-vectors.py."""
import shader_model_blend_chance as bc
from shader_model_estimator import PathRng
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
    word,
)

# Past the exact borders of the fixed choices, a rounded alpha never decides.
EIGHTHS = [k / 8.0 for k in range(9)]


def evaluate_blend_chance(i: Values) -> dict[str, list[float]]:
    rng = PathRng(*(int(w) for w in i["rng"]))
    choice = bc.blend_choice(rng, word(i, "ray"))
    alpha = one(i, "alpha").v
    return {
        "blend_choice": flat(choice),
        "passes_blend": flat(bc.passes_blend(word(i, "choice"), word(i, "mesh"), word(i, "primitive"), alpha)),
        "passes_blend.chosen": flat(bc.passes_blend(choice, word(i, "mesh"), word(i, "primitive"), alpha)),
        "behind_blend": flat(bc.behind_blend(one(i, "t"))),
    }


def blend_chance_cases() -> list[tuple[str, Values]]:
    base: Values = {"rng": [7, 3, 4], "ray": [0], "choice": [bc.EVERY], "mesh": [2], "primitive": [11], "alpha": [0.25],
                    "t": [4.0]}
    rows: list[tuple[str, Values]] = [
        ("a shadow meets thin glass", {}),
        ("a shadow meets what covers nothing", {"alpha": [0.0]}),
        ("a pixel's depth passes thin glass", {"choice": [bc.MOST]}),
        ("half covered is not most", {"choice": [bc.MOST], "alpha": [0.5]}),
        ("a pixel's depth meets thick glass", {"choice": [bc.MOST], "alpha": [0.75]}),
        ("raster draws thin glass", {"choice": [bc.SEEN]}),
        ("nothing to draw", {"choice": [bc.SEEN], "alpha": [0.0]}),
        ("a solid surface stops every ray", {"choice": [0x9E3779B9], "alpha": [1.0]}),
        ("what covers nothing stops none", {"choice": [0x9E3779B9], "alpha": [0.0]}),
        ("the path's next ray chooses anew", {"ray": [1]}),
        ("the last dimensions wrap", {"rng": [0xFFFFFFFF, 0xFFFFFFFF, 0xFFFFFFFF], "ray": [3], "t": [900.0]}),
    ]
    draw = Draw(52)
    for index in range(9):
        rows.append((f"seeded {index}", {
            "rng": [draw.whole(0, 1 << 30), draw.whole(0, 4096), draw.whole(0, 64)], "ray": [draw.whole(0, 3)],
            "choice": [draw.whole(0, 1 << 30) | 4], "mesh": [draw.whole(0, 90)], "primitive": [draw.whole(0, 90000)],
            "alpha": [EIGHTHS[draw.whole(1, 7)]], "t": [draw.num(0.0, 300.0)]}))
    return merged(base, rows)


MODULES = [
    Module("blend_chance", ports("rng:3/u32 ray/u32 choice/u32 mesh/u32 primitive/u32 alpha t"), [
        out("blend_choice", 1), out("passes_blend", 1), out("passes_blend.chosen", 1), out("behind_blend", 1, SMOOTH),
    ], evaluate_blend_chance, blend_chance_cases(), {
        "every one", "most", "all that is seen", "passed by chance", "met by chance"}),
]
