"""contact_shadow's cases and evaluation for generate-shader-vectors.py."""
import shader_model as sm
import shader_model_contact as sc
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


def one_caster(i: Values, along: sm.Real) -> sm.Real:
    """contact_shadow_test.slang's OneCaster: the walk sinks behind it by `slope` per share from `front` to `back`."""
    front = one(i, "front")
    if sm.below(front, along, "the caster's front") and sm.below(along, one(i, "back"), "the caster's back"):
        return one(i, "slope") * (along - front)
    return sm.real(-1.0)


def evaluate_contact(i: Values) -> dict[str, list[float]]:
    reach = one(i, "reach")
    return {
        "contact_hidden": flat(sc.hidden(one(i, "buried"), reach, one(i, "along"))),
        "contact_visibility": flat(sc.visibility(lambda along: one_caster(i, along), reach, one(i, "shift"))),
    }


def contact_cases() -> list[tuple[str, Values]]:
    base: Values = {"buried": [0.02], "reach": [0.3], "along": [0.4], "front": [0.35], "back": [2.0], "slope": [0.25],
                    "shift": [0.3]}
    rows: list[tuple[str, Values]] = [
        ("a caster near the surface takes the sun", {}),
        ("before the caster", {"buried": [-0.02], "front": [1.5]}),
        ("a thin caster the light passes behind", {"buried": [0.2], "slope": [9.0], "front": [0.37]}),
        ("near the walk's end it fades", {"along": [0.9], "front": [0.88]}),
        ("a caster at the end hides nothing", {"along": [1.0], "front": [0.99]}),
        ("a caster between two samples is missed", {"front": [0.4], "back": [0.45]}),
        ("another shift meets it", {"front": [0.4], "back": [0.45], "shift": [0.9]}),
        ("no shift", {"shift": [0.0]}),
    ]
    draw = Draw(91)
    rows += [(f"seeded walk {index}", {
        "buried": [draw.num(-0.1, 0.2)], "reach": [draw.num(0.05, 1.0)], "along": [draw.num(0.0, 1.0)],
        "front": [draw.num(0.0, 1.0)], "slope": [draw.num(0.05, 2.0)], "shift": [draw.num(0.0, 1.0)],
    }) for index in range(5)]
    return merged(base, rows)


MODULES = [
    Module("contact_shadow", ports("buried reach along front back slope shift"), [
        out("contact_hidden", 1, SMOOTH), out("contact_visibility", 1, SMOOTH),
    ], evaluate_contact, contact_cases(), {
        "before the surface", "behind the caster", "in the caster", "fading out"}),
]
