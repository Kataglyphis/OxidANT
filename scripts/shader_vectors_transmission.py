"""transmission's cases and evaluation for generate-shader-vectors.py."""
import shader_model as sm
import shader_model_transmission as tr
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


def evaluate_transmission(i: Values) -> dict[str, list[float]]:
    n, v, l = (sm.vec3(i[name]) for name in ("n", "v", "l"))
    laid = tr.lay_glass(sm.Vec(*i["glass"]), sm.Vec(*i["absorption"]), one(i, "roughness"), word(i, "front") != 0)
    glass = tr.glass_toward(laid, n, v)
    dielectric = sm.Vec(*i["dielectric"])
    return {
        "lay_glass": flat(glass.transmission, glass.through_alpha, glass.thickness, glass.bend),
        "lay_glass.absorption": flat(glass.absorption),
        "glass_toward": flat(glass.through),
        "goes_through": [int(tr.goes_through(glass, n, l))],
        "medium_along": flat(tr.medium_along(glass, n, l, sm.Vec(*[one(i, "alpha")] * 3))),
        "dielectric_seen": flat(tr.dielectric_seen(dielectric, glass, n)),
        "through_share": flat(tr.through_share(sm.vec3(i["albedo"]), one(i, "metallic"), dielectric, sm.Vec(*i["energy"]), glass)),
        "narrow_mirror_density": flat(tr.narrow_mirror_density(n, v, l, one(i, "alpha"))),
        "through_density": flat(tr.through_density(glass, n, l)),
        "body_left": flat(tr.body_left(sm.vec3(i["absorption"][:3]), one(i, "way"))),
        "behind_level": flat(tr.behind_level(glass, one(i, "focal"), one(i, "beyond"))),
        "take_color": flat(sm.Vec(*[tr.take_color(glass, channel).bend for channel in range(3)])),
        "only_color": [1.0, 1.0, 1.0],
        "drawn_color": [tr.drawn_color(sm.vec3(i["albedo"]), one(i, "beyond"))],
    }


def transmission_cases() -> list[tuple[str, Values]]:
    base: Values = {
        "n": [0.0, 1.0, 0.0], "v": unit(0.3, 0.8, 0.5), "l": unit(-0.4, -0.8, -0.6), "glass": [1.0, 1.5, 0.0, 0.0],
        "absorption": [0.0, 0.0, 0.0, 0.0], "roughness": [0.6], "front": [1], "dielectric": [0.04, 0.04, 0.04, 1.0],
        "albedo": [0.9, 0.8, 0.7], "metallic": [0.0], "energy": [0.8, 0.1], "alpha": [0.3], "way": [0.5],
        "focal": [900.0], "beyond": [0.4],
    }
    body: Values = {"glass": [1.0, 1.5, 0.5, 0.0], "absorption": [0.2, 0.7, 1.5, 0.0]}
    inside: Values = {**body, "front": [0]}
    rows: list[tuple[str, Values]] = [
        ("a frosted pane lit from behind", {}),
        ("a pane lit from before", {"l": unit(-0.4, 0.8, -0.6)}),
        ("a clear pane", {"roughness": [0.045]}),
        ("a surface that lets nothing through", {"glass": [0.0, 1.5, 0.0, 0.0]}),
        ("a volume behind a surface that lets nothing through, seen from its back", {**inside, "glass": [0.0, 1.5, 0.5, 0.0]}),
        ("light mirrored by a body stays in what it came through", {**body, "l": unit(-0.4, 0.8, -0.6)}),
        ("half metal, half pane", {"metallic": [0.5]}),
        ("a frosted body seen from outside", body),
        ("a clear body", {**body, "roughness": [0.0]}),
        ("a body that bends too little for a lobe of its own", {**body, "glass": [1.0, 1.0001, 0.5, 0.0]}),
        ("a body seen from inside", inside),
        ("a body seen from inside, near the angle of total reflection", {**inside, "v": unit(0.65, 0.8, 0.0)}),
        ("total reflection", {**inside, "v": unit(0.9, 0.3, 0.2)}),
        ("a diamond seen from the side", {**body, "glass": [1.0, 2.42, 0.5, 0.0], "v": unit(1.0, 0.1, 0.2)}),
        ("a tinted dielectric seen from inside", {**inside, "dielectric": [0.09, 0.02, 0.0, 0.5]}),
        ("light mirrored by a lobe a thousandth wide", {"alpha": [0.001], "l": unit(-0.3001, 0.8, -0.5)}),
        ("a view past the horizon keeps the floor", {"v": unit(1.0, -0.05, 0.1)}),
        ("a flint body", {**body, "glass": [1.0, 1.8, 0.5, 0.8], "beyond": [0.1]}),
        ("a flint body seen from inside", {**inside, "glass": [1.0, 1.8, 0.5, 0.8], "beyond": [0.95]}),
        ("a body so dispersing that red is not bent at all", {**body, "glass": [1.0, 1.5, 0.5, 60.0]}),
        ("a thin wall disperses nothing", {"glass": [1.0, 1.5, 0.0, 0.8]}),
        ("nothing lies past the surface", {"beyond": [0.0]}),
    ]
    draw = Draw(53)
    for index in range(8):
        n = draw.direction()
        rows.append((f"seeded glass {index}", {
            "n": n, "v": draw.direction(n), "l": draw.direction([-c for c in n]), "roughness": [draw.num(0.3, 1.0)],
            "glass": [draw.num(0.2, 1.0), draw.num(1.2, 2.0), draw.num(0.1, 2.0) if index % 2 else 0.0, 0.0],
            "absorption": [*draw.nums(0.0, 2.0), 0.0], "front": [int(index % 4 != 3)], "albedo": draw.nums(0.0, 1.0),
            "metallic": [draw.num(0.0, 1.0)], "energy": draw.nums(0.0, 0.5, 2), "way": [draw.num(0.0, 3.0)]}))
    return merged(base, rows)


MODULES = [
    Module("transmission", ports(
        "n:3 v:3 l:3 glass:4 absorption:4 roughness front/u32 dielectric:4 albedo:3 metallic energy:2 alpha way focal beyond"), [
        out("lay_glass", 4, SMOOTH), out("lay_glass.absorption", 3, SMOOTH), out("glass_toward", 3, CHAINED),
        out("goes_through", 1), out("medium_along", 3, SMOOTH), out("dielectric_seen", 4, CHAINED), out("through_share", 3, CHAINED),
        out("narrow_mirror_density", 1, CHAINED), out("through_density", 1, CHAINED), out("body_left", 3, SMOOTH),
        out("behind_level", 1, CHAINED), out("take_color", 3, SMOOTH), out("only_color", 3, SMOOTH), out("drawn_color", 1),
    ], evaluate_transmission, transmission_cases(), {
        "a body, frosted", "a body of clear glass", "a thin wall, frosted", "a thin wall of clear glass", "total reflection",
        "seen from inside", "a frosted lobe", "no density", "dispersed", "no microfacet mirrors it"}),
]
