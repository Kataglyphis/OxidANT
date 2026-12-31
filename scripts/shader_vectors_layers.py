"""The cases and evaluations of layered_brdf and layered_bounce for generate-shader-vectors.py."""
from dataclasses import replace

import shader_model as sm
import shader_model_estimator as se
import shader_model_layers as la
import shader_model_lighting as sl
import shader_model_sky_visibility as sv
import shader_model_transmission as tr
from shader_vector_format import (
    CHAINED,
    SMOOTH,
    Draw,
    Module,
    Values,
    drawn_by,
    flat,
    merged,
    one,
    out,
    ports,
    unit,
    word,
)

SURFACE = "albedo:3 metallic roughness dielectric:4"
LAYERS = "lobes:4 sheen:4 vertex_normal:3 tangent:4 glass:4 absorption:4 front/u32"
BARE = [0.0, 0.2, 0.0, 0.0]


def layers_of(i: Values) -> la.Layers:
    layers = la.material_layers(sm.Vec(*i["lobes"]), sm.Vec(*i["sheen"]), sm.vec3(i["vertex_normal"]), sm.Vec(*i["tangent"]))
    if "glass" not in i:
        return layers
    glass = tr.lay_glass(sm.Vec(*i["glass"]), sm.Vec(*i["absorption"]), one(i, "roughness"), word(i, "front") != 0)
    return replace(layers, glass=glass)


def surface_of(i: Values) -> sm.Surface:
    """The case's surface; one seen from inside a body reflects by the angle outside."""
    albedo, metallic, dielectric = sm.vec3(i["albedo"]), one(i, "metallic"), sm.Vec(*i["dielectric"])
    n, v = sm.vec3(i["n"]), sm.vec3(i["v"])
    dielectric = tr.dielectric_seen(dielectric, tr.glass_toward(layers_of(i).glass, n, v), n)
    return sm.Surface(n, v, sm.vec3(i["l"]), albedo, metallic, one(i, "roughness"),
                      sl.surface_reflectance(albedo, metallic, dielectric))


def evaluate_layered_brdf(i: Values) -> dict[str, list[float]]:
    s, radiance = surface_of(i), sm.vec3(i["radiance"])
    layers, energy = la.layers_toward(layers_of(i), s.n, s.v, s.roughness)
    coat_only = la.coat_toward(layers_of(i), s.n, s.v)
    return {
        "layers_toward": flat(energy),
        "layers_toward.coat_normal": flat(layers.coat_normal),
        "layers_toward.coat_energy": flat(layers.coat_energy),
        "coat_albedo": flat(la.coat_albedo(layers)),
        "coat_transmission": flat(la.coat_transmission(layers)),
        "layers_toward.sheen_seen": flat(layers.sheen_seen),
        "sheen_albedo": flat(la.sheen_albedo(layers)),
        "sheen_transmission": flat(la.sheen_transmission(layers)),
        "layers_transmission": flat(la.layers_transmission(layers)),
        "layered_albedo": flat(la.layered_albedo(s.albedo, layers)),
        "layers_toward.stretch": flat(layers.stretch, layers.anisotropy),
        "layers_toward.stretch_alpha": flat(layers.stretch_alpha),
        "layers_face": flat(la.layers_face(layers, s.n, s.l)),
        "base_brdf": flat(la.base_brdf(s, radiance, energy, layers, sampled=True)),
        "layered_brdf": flat(la.layered_brdf(s, radiance, energy, layers, sampled=True)),
        "layered_direct": flat(la.layered_direct(s, radiance, energy, layers)),
        "layered_sampled": flat(la.layered_sampled(s, energy, layers)),
        "coat_toward.coat_normal": flat(coat_only.coat_normal),
        "coat_toward.coat_energy": flat(coat_only.coat_energy),
        "layered_view_through": flat(la.layered_view_through(s, energy, layers)),
    }


def echoed_sky(i: Values) -> la.SkyLight:
    """The sky of ambient_test.slang's EchoMaps, SlopedVolume and grid."""
    def sky(of: sm.Surface, energy: sm.Vec, mirror: sm.Vec, about: sm.Vec) -> tuple[sm.Vec, sm.Vec, sm.Vec]:
        around, aside = (sv.cube_seen(sm.Vec(*i["volume"]), sm.Vec(1.0, 0.5, -2.0), n, of.v, of.roughness) for n in (of.n, mirror))
        seen = (around[0], aside[1])
        return sl.sky_light(of, sm.reflect(-of.v, mirror), word(i, "baked") != 0, one(i, "sky_yaw"), sm.vec3(i["ground"]),
                            energy, seen, about)

    return sky


def ambient_layers(i: Values, s: sm.Surface, bent: sm.Vec | None = None) -> sm.Vec:
    layers, energy = la.layers_toward(layers_of(i), s.n, s.v, s.roughness)
    return la.layered_ambient(s, energy, layers, echoed_sky(i), bent)


def ambient_light(i: Values, s: sm.Surface, bent: sm.Vec) -> tuple[sm.Vec, sm.Vec, sm.Vec]:
    """surface_sky's irradiance, reflection and energy over the same sky."""
    layers, energy = la.layers_toward(layers_of(i), s.n, s.v, s.roughness)
    return la.surface_sky(s, energy, layers, echoed_sky(i), bent)


def ambient_cases(lit: list[float]) -> list[tuple[str, Values]]:
    """The ambient kernel's cases with layers; `lit` is the light its ground sends up."""
    return [
        ("a coat reflects the analytic sky over the base", {"lobes": [1.0, 0.1, 0.0, 0.0]}),
        ("a sheen takes the diffuse sky", {"sheen": [0.8, 0.5, 0.2, 0.6], "v": unit(0.9, 0.3, 0.1)}),
        ("a sheen and a coat over baked maps", {
            "baked": [1], "lobes": [0.7, 0.3, 0.0, 0.0], "sheen": [0.3, 0.5, 0.9, 0.9], "v": unit(0.9, 0.3, 0.1)}),
        ("brushed metal mirrors a band of the sky", {"metallic": [1.0], "roughness": [0.3], "lobes": [0.0, 0.0, 0.9, 0.4]}),
        ("brushed metal over baked maps keeps its own energy", {
            "baked": [1], "metallic": [1.0], "roughness": [0.3], "lobes": [0.0, 0.0, 0.7, 1.2]}),
        ("half a rough coat over baked maps", {"baked": [1], "lobes": [0.5, 0.6, 0.0, 0.0]}),
        ("a coat along another normal than the base's, over a ground", {
            "baked": [1], "ground": lit, "n": unit(0.5, 0.8, 0.0), "lobes": [1.0, 0.2, 0.0, 0.0]}),
    ]


BASE: Values = {
    "n": [0.0, 1.0, 0.0], "v": unit(0.3, 0.8, 0.5), "l": unit(-0.4, 0.8, -0.2), "albedo": [0.8, 0.2, 0.1], "metallic": [0.0],
    "roughness": [0.6], "dielectric": [0.04, 0.04, 0.04, 1.0], "lobes": [1.0, 0.2, 0.0, 0.0],
    "sheen": [0.0, 0.0, 0.0, 0.5], "vertex_normal": [0.0, 1.0, 0.0], "tangent": [1.0, 0.0, 0.0, 1.0],
    "glass": [0.0, 1.5, 0.0, 0.0], "absorption": [0.0, 0.0, 0.0, 0.0], "front": [1],
}
GOLD: Values = {"albedo": [1.0, 0.766, 0.336], "metallic": [1.0]}
PANE: Values = {"lobes": BARE, "glass": [1.0, 1.5, 0.0, 0.0], "albedo": [0.9, 0.8, 0.7], "l": unit(-0.4, -0.8, -0.6)}
BODY: Values = {**PANE, "glass": [0.8, 1.5, 0.5, 0.0], "absorption": [0.2, 0.7, 1.5, 0.0]}


def seeded(draw: Draw) -> Values:
    n = draw.direction()
    return {"n": n, "v": draw.direction(n), "l": draw.direction(n), "albedo": draw.nums(0.0, 1.0),
            "metallic": [draw.num(0.0, 1.0)], "roughness": [draw.num(0.25, 1.0)],
            "lobes": [draw.num(0.1, 1.0), draw.num(0.25, 1.0), 0.0, 0.0], "vertex_normal": n}


def woven(draw: Draw) -> Values:
    """A seeded surface that has a sheen too."""
    return seeded(draw) | {"sheen": [*draw.nums(0.1, 1.0), draw.num(0.25, 1.0)]}


def brushed(draw: Draw) -> Values:
    """A seeded surface with every layer over a stretched base."""
    given = woven(draw)
    return given | {"lobes": [*given["lobes"][:2], draw.num(0.2, 1.0), draw.num(-3.0, 3.0)],
                    "tangent": [*draw.direction(), -1.0]}


def layered_brdf_cases() -> list[tuple[str, Values]]:
    base = BASE | {"radiance": [3.0, 2.0, 1.0]}
    rows: list[tuple[str, Values]] = [
        ("a smooth coat over red plastic", {}),
        ("no coat: the base alone, by brdf_direct and brdf_sampled", {"lobes": [0.0, 0.2, 0.0, 0.0]}),
        ("half a coat", {"lobes": [0.5, 0.2, 0.0, 0.0]}),
        ("a rough coat over gold", {**GOLD, "roughness": [0.3], "lobes": [1.0, 0.7, 0.0, 0.0]}),
        ("a coat of roughness 0 takes the lobe's floor", {"lobes": [1.0, 0.0, 0.0, 0.0], "l": unit(-0.2, 0.8, -0.3)}),
        ("a grazing view: the coat keeps most of the light", {"v": unit(1.0, 0.06, 0.2)}),
        ("a normal map bends the base and not the coat", {"n": unit(0.4, 0.8, -0.1)}),
        ("a light only the coat faces", {"n": unit(0.8, 0.5, 0.2), "l": unit(-0.9, 0.3, 0.1)}),
        ("a light only the base faces", {"n": unit(-0.5, 0.8, 0.0), "l": unit(-0.9, -0.2, 0.1)}),
        ("a light below both", {"l": unit(0.3, -0.7, 0.2)}),
        ("a vertex normal turned away from the viewer leaves the shading normal", {"vertex_normal": unit(-0.6, -0.4, -0.5)}),
        ("a tinted dielectric at half its specular factor under a coat", {"dielectric": [0.09, 0.02, 0.0, 0.5]}),
        ("a blue sheen over red cloth", {"lobes": BARE, "sheen": [0.1, 0.2, 0.9, 0.5]}),
        ("a white sheen seen from the side", {"lobes": BARE, "sheen": [1.0, 1.0, 1.0, 0.3], "v": unit(1.0, 0.1, 0.2)}),
        ("a satin rim that returns more than fell on it is held", {
            "lobes": BARE, "sheen": [1.0, 0.9, 0.8, 0.12], "v": unit(1.0, 0.03, 0.2), "l": unit(0.3, 0.1, 0.9)}),
        ("a coat over a sheen", {"lobes": [0.8, 0.3, 0.0, 0.0], "sheen": [0.6, 0.5, 0.4, 0.7]}),
        ("a sheen facing away from the light", {"lobes": BARE, "sheen": [0.6, 0.5, 0.4, 0.7], "l": unit(0.3, -0.7, 0.2)}),
    ]
    draw = Draw(41)
    rows += [(f"seeded layers {index}", seeded(draw)) for index in range(6)]
    draw = Draw(44)
    rows += [(f"seeded sheen {index}", woven(draw)) for index in range(4)]
    brushed_steel: Values = {"metallic": [1.0], "albedo": [0.6, 0.6, 0.6], "roughness": [0.4], "lobes": [0.0, 0.2, 0.8, 0.0]}
    rows += [
        ("brushed steel", brushed_steel),
        ("brushed steel, turned by a third of a circle", {**brushed_steel, "lobes": [0.0, 0.2, 0.8, 2.0944]}),
        ("a stretched base under a coat, bent by a normal map", {
            **brushed_steel, "lobes": [1.0, 0.3, 0.6, 0.5], "n": unit(0.4, 0.8, -0.1)}),
        ("a mesh without tangents keeps its round lobe", {**brushed_steel, "tangent": [0.0, 0.0, 0.0, 0.0]}),
    ]
    draw = Draw(47)
    rows += [(f"seeded stretch {index}", brushed(draw)) for index in range(4)]
    rows += [
        ("a frosted pane lit from behind", PANE),
        ("a frosted pane lit from before", {**PANE, "l": BASE["l"]}),
        ("half a pane that still scatters", {**PANE, "glass": [0.5, 1.5, 0.0, 0.0], "l": BASE["l"]}),
        ("a clear pane shows no light but what lies straight behind it", {**PANE, "roughness": [0.045]}),
        ("a frosted body lit from behind", BODY),
        ("a frosted body from inside", {**BODY, "front": [0], "l": unit(-0.6, -0.7, -0.7)}),
        ("a body from inside past total reflection", {**BODY, "front": [0], "v": unit(0.9, 0.3, 0.2)}),
        ("a coated and woven pane", {**PANE, "lobes": [0.8, 0.3, 0.0, 0.0], "sheen": [0.3, 0.2, 0.1, 0.5]}),
        ("a gilded pane lets nothing through", {**PANE, "metallic": [1.0]}),
    ]
    return merged(base, rows)


def evaluate_layered_bounce(i: Values) -> dict[str, list[float]]:
    s, u = surface_of(i), sm.Vec(*i["u"])
    layers, energy = la.layers_toward(layers_of(i), s.n, s.v, s.roughness)
    chances = la.layered_chances(s, energy, layers)
    given = {
        "lobe_chance": flat(la.lobe_chance(sm.Real(i["share"][0]))),
        "layered_chances": flat(chances),
        "layered_pdf": flat(la.layered_pdf(s, s.l, layers, chances)),
        "mirrored_direction": flat(la.mirrored_direction(s.n, s.v, s.roughness * s.roughness, u)),
        "scattered_direction": flat(la.scattered_direction(s.n, u)),
        "even_direction": flat(la.even_direction(s.n, u)),
        "base_direction": flat(la.base_direction(s, layers, u)),
        "base_pdf": flat(la.base_pdf(s, sm.normalize(s.v + s.l), layers)),
        "through_chance": flat(la.through_chance(chances, layers)),
        "through_direction": flat(la.through_direction(s.n, layers, u)),
    }
    face_normal = sm.vec3(i["face_normal"])
    direction, weight, pdf, rng = la.layered_bounce(s, face_normal, energy, layers, se.PathRng(*(int(w) for w in i["rng"])))
    # Twice as long as a unit vector, as it need not be one; from the case, since the bounce may leave its own in s.l.
    towards = la.layered_towards(s, sm.vec3(i["l"]) * 2.0, face_normal, energy, layers)
    return given | {
        "layered_bounce.direction": flat(direction),
        "layered_bounce.weight": flat(weight),
        "layered_bounce.pdf": flat(pdf),
        "layered_bounce.dimension": flat(rng.dimension),
        "layered_towards.direction": flat(towards[0]),
        "layered_towards.weight": flat(towards[1]),
        "layered_towards.pdf": flat(towards[2]),
    }


def layered_bounce_cases() -> list[tuple[str, Values]]:
    base: Values = {**BASE, "face_normal": [0.0, 1.0, 0.0], "u": [0.3, 0.7], "rng": [12345, 3, 0], "lobes": [1.0, 0.4, 0.0, 0.0],
                    "share": [0.3]}
    rows: list[tuple[str, Values]] = [
        ("a coat over red plastic", {}),
        *drawn_by("the same", {}, range(4, 9)),
        ("no layers: sample_bounce, number for number", {"lobes": [0.0, 0.4, 0.0, 0.0], "share": [0.0]}),
        ("a coat over gold: no cosine lobe", {**GOLD, "roughness": [0.4], "share": [0.02]}),
        ("a coat over black: its lobe and the base's mirror", {"albedo": [0.0, 0.0, 0.0]}),
        ("a share that is one rounding step above none", {"share": [2.0**-24]}),
        ("a coat over a surface that reflects nothing head on or aside", {"dielectric": [0.0, 0.0, 0.0, 0.0]}),
        ("a grazing view draws the coat most of the time", {"v": unit(1.0, 0.1, 0.2), "rng": [77, 2, 4]}),
        ("a bent base under a level coat", {"n": unit(0.4, 0.8, -0.1), "rng": [99, 1, 0]}),
        ("a view along the normal", {"v": [0.0, 1.0, 0.0], "rng": [5, 2, 0]}),
        ("a tilted face ends a path below it", {"face_normal": unit(0.95, 0.1, 0.3), "rng": [12345, 1, 0]}),
        ("an odd dimension skips to the next pair", {"rng": [4242, 6, 3]}),
        ("a light only the coat faces: the base draws no such half vector", {
            "n": unit(0.8, 0.5, 0.2), "v": unit(0.1, 0.8, -0.3), "l": unit(-0.9, 0.12, -0.1)}),
        ("a light only the bent base faces: the coat draws no such half vector", {
            "n": unit(-0.6, 0.7, 0.0), "v": unit(0.1, 0.15, 0.9), "l": unit(-0.9, -0.3, 0.1), "face_normal": unit(-0.5, 0.85, 0.0)}),
        *drawn_by("a sheen under a coat", {"sheen": [0.9, 0.8, 0.7, 0.4], "v": unit(0.9, 0.3, 0.2)}, range(3, 7)),
        *drawn_by("brushed steel", {
            "metallic": [1.0], "albedo": [0.6, 0.6, 0.6], "roughness": [0.4], "lobes": [0.0, 0.2, 0.8, 0.7]}, range(3, 5)),
        ("a sheen over metal: no cosine lobe", {**GOLD, "lobes": BARE, "sheen": [0.5, 0.5, 0.5, 0.8], "roughness": [0.4]}),
        *drawn_by("a frosted pane", {**PANE, "roughness": [0.9]}, range(6)),
        *drawn_by("a clear pane", {**PANE, "roughness": [0.045]}, range(2, 5)),
        *drawn_by("a frosted body", BODY, range(3)),
        *drawn_by("a clear body from inside", {**BODY, "front": [0], "roughness": [0.045]}, range(2, 5)),
        *drawn_by("a frosted body from inside, past total reflection", {**BODY, "front": [0], "v": unit(0.9, 0.3, 0.2)}, range(2)),
        ("a pane whose face is turned to the light behind it", {**PANE, "face_normal": unit(0.3, -0.8, 0.5)}),
    ]
    draw = Draw(42)
    for index in range(8):
        given = seeded(draw)
        rows.append((f"seeded bounce {index}", {
            **given, "face_normal": given["n"], "u": draw.nums(0.05, 0.95, 2), "rng": [int(draw.num(1.0, 4.0e9)), index, 0]}))
    draw = Draw(48)
    for index in range(10):
        given = woven(draw) if index < 5 else brushed(draw)
        rows.append((f"seeded {'sheen' if index < 5 else 'stretched'} bounce {index}", {
            **given, "face_normal": given["n"], "u": draw.nums(0.05, 0.95, 2), "rng": [int(draw.num(1.0, 4.0e9)), index, 0]}))
    return merged(base, rows)


MODULES = [
    Module("layered_brdf", ports(f"n:3 v:3 l:3 {SURFACE} radiance:3 {LAYERS}"), [
        out("layers_toward", 2, CHAINED), out("layers_toward.coat_normal", 3, SMOOTH),
        out("layers_toward.coat_energy", 2, CHAINED), out("coat_albedo", 1, CHAINED), out("coat_transmission", 1, CHAINED),
        out("layers_toward.sheen_seen", 1, CHAINED), out("sheen_albedo", 3, CHAINED), out("sheen_transmission", 1, CHAINED),
        out("layers_transmission", 1, CHAINED), out("layered_albedo", 3, CHAINED),
        out("layers_toward.stretch", 4, CHAINED), out("layers_toward.stretch_alpha", 2, CHAINED), out("base_brdf", 3, CHAINED),
        out("layers_face", 1), out("layered_brdf", 3, CHAINED), out("layered_direct", 3, CHAINED),
        out("layered_sampled", 3, CHAINED), out("coat_toward.coat_normal", 3, SMOOTH),
        out("coat_toward.coat_energy", 2, CHAINED), out("layered_view_through", 3, CHAINED),
    ], evaluate_layered_brdf, layered_brdf_cases(), {
        "coated", "no coat", "sheen", "a stretched base", "no direction to stretch along",
        "the shading normal carries the coat", "only the coat faces the light", "light below the horizon",
        "a transmissive base", "light from behind", "through a body", "seen from inside", "total reflection"}),
    Module("layered_bounce", ports(f"n:3 face_normal:3 v:3 l:3 {SURFACE} {LAYERS} u:2 rng:3/u32 share"), [
        out("lobe_chance", 1, SMOOTH), out("layered_chances", 4, CHAINED), out("layered_pdf", 1, CHAINED), out("mirrored_direction", 3, CHAINED),
        out("scattered_direction", 3, CHAINED), out("even_direction", 3, CHAINED),
        out("base_direction", 3, CHAINED), out("base_pdf", 1, CHAINED), out("through_chance", 1, CHAINED),
        out("through_direction", 3, CHAINED), out("layered_bounce.direction", 3, CHAINED),
        out("layered_bounce.weight", 3, CHAINED), out("layered_bounce.pdf", 1, CHAINED), out("layered_bounce.dimension", 1),
        out("layered_towards.direction", 3, SMOOTH), out("layered_towards.weight", 3, CHAINED),
        out("layered_towards.pdf", 1, CHAINED),
    ], evaluate_layered_bounce, layered_bounce_cases(), {
        "no layers", "coat lobe", "base lobe", "cosine lobe", "sheen lobe", "a weak lobe's floor", "a lobe that is not there",
        "what rounding leaves of none", "the path ends below a surface", "view along the normal", "a pair skips a dimension",
        "a half vector behind the base's normal", "a half vector behind the coat's normal", "transmitted lobe",
        "straight through clear glass", "total reflection"}),
]


def bent_light(i: Values, s: sm.Surface) -> dict[str, list[float]]:
    bent = la.bent_normal(s.n, sm.vec3(i["way"]))
    irradiance, reflection, kept = ambient_light(i, s, bent)
    return {
        "bent_normal": flat(bent),
        "layered_ambient.bent": flat(ambient_layers(i, s, bent)),
        "surface_sky.irradiance": flat(irradiance),
        "surface_sky.reflection": flat(reflection),
        "surface_sky.energy": flat(kept),
    }


def bent_cases() -> list[tuple[str, Values]]:
    # Half the sky, behind a wall towards +X over a floor: 1/3 along the normal and 2/(3 pi) along the wall's side.
    wall = {"way": [0.21220659, 0.33333334, 0.0]}
    return [
        ("nothing hidden: the normal itself", {"way": [0.0, 0.0, 0.0]}),
        ("a wall bends the way off it", {**wall, "v": [0.0, 1.0, 0.0]}),
        ("everything hidden still leaves a way", {"way": [0.0, 0.6666667, 0.0]}),
        ("noise bends the way under the surface", {"way": [0.5, 0.9, 0.0]}),
        ("a tilted wall between a floor and a ceiling", {
            "n": unit(0.9, 0.1, -0.4), "v": unit(0.6, -0.2, 0.2), "way": [0.2, 0.15, -0.1]}),
        ("baked maps are read along the bent way", {**wall, "baked": [1], "v": unit(0.2, 0.5, 0.8)}),
        ("a coat keeps its own normal", {
            **wall, "baked": [1], "n": unit(0.4, 0.8, 0.0), "lobes": [1.0, 0.2, 0.0, 0.0]}),
        ("a sheen and brushed metal in a corner", {
            **wall, "metallic": [1.0], "roughness": [0.3], "lobes": [0.0, 0.0, 0.9, 0.4], "sheen": [0.3, 0.5, 0.9, 0.9]}),
    ]
