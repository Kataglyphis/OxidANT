"""debug_view's cases and evaluation for generate-shader-vectors.py."""
import shader_model as sm
import shader_model_debug_view as dv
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
    word,
)

INPUTS = "view/u32 n:3 albedo:3 metallic roughness occlusion emissive:3 dielectric:4 view_depth reach cascade/i32"


def evaluate_debug_view(i: Values) -> dict[str, list[float]]:
    surface = dv.Surface(
        sm.vec3(i["n"]), sm.vec3(i["albedo"]), one(i, "metallic"), one(i, "roughness"), one(i, "occlusion"),
        sm.vec3(i["emissive"]), sm.Vec(*i["dielectric"]))
    view_depth, reach, cascade = one(i, "view_depth"), one(i, "reach"), word(i, "cascade")
    return {
        "debug_code": flat(dv.debug_code(surface.n)),
        "debug_nearness": flat(dv.debug_nearness(view_depth, reach)),
        "debug_cascade_code": flat(dv.debug_cascade_code(cascade)),
        "debug_view_color": flat(dv.debug_view_color(word(i, "view"), surface, view_depth, reach, cascade)),
    }


def debug_view_cases() -> list[tuple[str, Values]]:
    base: Values = {
        "view": [dv.BASE_COLOR], "n": unit(0.2, 0.9, -0.3), "albedo": [0.8, 0.5, 0.2], "metallic": [0.3],
        "roughness": [0.6], "occlusion": [0.9], "emissive": [0.1, 0.5, 0.25], "dielectric": [0.09, 0.04, 0.02, 1.0],
        "view_depth": [3.0], "reach": [12.0], "cascade": [0],
    }
    rows: list[tuple[str, Values]] = [
        ("a base colour as light", {}),
        ("a base colour above 1 is held there", {"albedo": [1.5, 1.0, 0.0]}),
        ("a slanted normal", {"view": [dv.NORMAL]}),
        ("a normal straight up", {"view": [dv.NORMAL], "n": [0.0, 1.0, 0.0]}),
        ("a roughness as its code", {"view": [dv.ROUGHNESS]}),
        ("a mirror's roughness lies on the curve's straight part", {"view": [dv.ROUGHNESS], "roughness": [0.02]}),
        ("a metallic share", {"view": [dv.METALLIC]}),
        ("an unlit surface's sign reads as no metal", {"view": [dv.METALLIC], "metallic": [-1.0]}),
        ("a dim emission as light", {"view": [dv.EMISSIVE]}),
        ("a bright emission is held at 1", {"view": [dv.EMISSIVE], "emissive": [12.0, 3.5, 0.25]}),
        ("an occlusion", {"view": [dv.OCCLUSION]}),
        ("a tinted dielectric", {"view": [dv.REFLECTANCE]}),
        ("a quarter of the way to the far end", {"view": [dv.DEPTH]}),
        ("past the far end", {"view": [dv.DEPTH], "view_depth": [15.0]}),
        ("behind the eye, and no reach at all", {"view": [dv.DEPTH], "view_depth": [-1.0], "reach": [0.0]}),
        ("the finest cascade", {"view": [dv.CASCADES]}),
        ("the second cascade", {"view": [dv.CASCADES], "cascade": [1]}),
        ("the third cascade", {"view": [dv.CASCADES], "cascade": [2]}),
        ("no cascade", {"view": [dv.CASCADES], "cascade": [-1]}),
        ("a wireframe's face", {"view": [dv.WIREFRAME]}),
    ]
    draw = Draw(110)
    rows += [(f"seeded surface {view} {again}", {
        "view": [view], "n": draw.direction(), "albedo": draw.nums(0.0, 1.0), "metallic": [draw.num(0.0, 1.0)],
        "roughness": [draw.num(0.05, 1.0)], "occlusion": [draw.num(0.0, 1.0)], "emissive": draw.nums(0.0, 2.0),
        "dielectric": [*draw.nums(0.0, 0.2), 1.0], "view_depth": [draw.num(0.1, 20.0)], "reach": [draw.num(5.0, 25.0)],
        "cascade": [draw.whole(-1, 3)],
    }) for view in range(1, 11) for again in range(2)]
    return merged(base, rows)


MODULES = [
    Module("debug_view", ports(INPUTS), [
        out("debug_code", 3, CHAINED), out("debug_nearness", 1, SMOOTH), out("debug_cascade_code", 3, SMOOTH),
        out("debug_view_color", 3, CHAINED),
    ], evaluate_debug_view, debug_view_cases(), {
        "shown as light", "shown as a code", "decodes the linear segment", "decodes the power segment"}),
]
