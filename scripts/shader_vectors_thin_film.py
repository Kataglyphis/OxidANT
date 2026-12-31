"""thin_film's cases and evaluation for generate-shader-vectors.py."""
import shader_model as sm
import shader_model_lighting as sl
import shader_model_thin_film as tf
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


def evaluate_thin_film(i: Values) -> dict[str, list[float]]:
    n, v, film = sm.vec3(i["n"]), sm.vec3(i["v"]), sm.vec3(i["film"][:3])
    laid = tr.lay_glass(sm.Vec(*i["glass"]), sm.Vec(0.0, 0.0, 0.0, 0.0), sm.Real(0.0), word(i, "front") != 0)
    glass = tr.glass_toward(laid, n, v)
    albedo, metallic, dielectric = sm.vec3(i["albedo"]), one(i, "metallic"), sm.Vec(*i["dielectric"])
    bare = sl.surface_reflectance(albedo, metallic, dielectric)
    inside = glass.transmission.v > 0.0 and glass.bend.v < 1.0
    seen = sm.Vec(0.0, 0.0, 0.0, 0.0)
    if film.x.v > 0.0 and inside and not tr.lets_out(glass, n):
        seen = sm.Vec(1.0, 1.0, 1.0, 1.0)
    elif film.x.v > 0.0:
        seen = tf.film_seen(bare, film, sm.dot(n, glass.through if inside else v), inside)
    return {
        "lay_film": flat(film),
        "film_colour": flat(tf.film_colour(one(i, "way"), sm.vec3(i["shift"]))),
        "film_mirrors": flat(tf.film_mirrors(bare.xyz, film.y, film.z, one(i, "cosine"))),
        "film_toward": flat(seen),
        "filmed": flat(tf.filmed(bare, film, seen)),
        "reflectance_toward": flat(tf.filmed(sl.surface_reflectance(albedo, metallic, tr.dielectric_seen(dielectric, glass, n)),
                                             film, seen)),
    }


def thin_film_cases() -> list[tuple[str, Values]]:
    base: Values = {
        "n": [0.0, 1.0, 0.0], "v": unit(0.3, 0.8, 0.5), "film": [1.0, 1.3, 400.0, 0.0], "glass": [0.0, 1.5, 0.0, 0.0],
        "front": [1], "albedo": [0.9, 0.6, 0.3], "metallic": [0.0], "dielectric": [0.04, 0.04, 0.04, 1.0], "way": [520.0],
        "shift": [3.0, 3.0, 6.0], "cosine": [0.7],
    }
    inside: Values = {"glass": [1.0, 1.5, 0.5, 0.0], "front": [0]}
    rows: list[tuple[str, Values]] = [
        ("a film on a dielectric", {}),
        ("a film on brass", {"metallic": [1.0]}),
        ("half a film", {"film": [0.5, 1.3, 400.0, 0.0]}),
        ("no film, whatever its thickness", {"film": [0.0, 1.3, 400.0, 0.0]}),
        ("a film without a thickness mirrors nothing of its own", {"film": [1.0, 1.8, 0.0, 0.0], "way": [0.0], "shift": [0.0, 0.0, 0.0]}),
        ("a film a hundredth of a nanometre thick is half there", {"film": [1.0, 1.8, 0.015, 0.0]}),
        ("a film denser than its base", {"film": [1.0, 2.0, 300.0, 0.0]}),
        ("a thick film, whose colours wash out", {"film": [1.0, 1.6, 1900.0, 0.0], "way": [6100.0]}),
        ("a film on a surface that mirrors nothing", {"dielectric": [0.0, 0.0, 0.0, 1.0]}),
        ("a film on a whole mirror", {"metallic": [1.0], "albedo": [1.0, 1.0, 1.0]}),
        ("a film on a surface with a weaker rim", {"dielectric": [0.02, 0.03, 0.01, 0.5]}),
        ("a film seen from the side", {"v": unit(1.0, 0.12, 0.1), "cosine": [0.1]}),
        ("a film seen straight on", {"v": [0.0, 1.0, 0.0], "cosine": [1.0]}),
        ("a view past the horizon keeps the floor", {"v": unit(1.0, -0.05, 0.1)}),
        ("a film on glass, seen from outside", {**inside, "front": [1]}),
        ("a film on glass, seen from inside", inside),
        ("a film past the angle of total reflection", {**inside, "v": unit(0.9, 0.3, 0.2)}),
    ]
    draw = Draw(61)
    for index in range(8):
        n = draw.direction()
        rows.append((f"seeded film {index}", {
            "n": n, "v": draw.direction(n), "film": [draw.num(0.2, 1.0), draw.num(1.1, 2.2), draw.num(50.0, 1200.0), 0.0],
            "albedo": draw.nums(0.0, 1.0), "metallic": [float(index % 2)], "way": [draw.num(0.0, 3000.0)],
            "shift": draw.nums(0.0, 6.3), "cosine": [draw.num(0.05, 1.0)]}))
    return merged(base, rows)


MODULES = [
    Module("thin_film", ports(
        "n:3 v:3 film:4 glass:4 front/u32 albedo:3 metallic dielectric:4 way shift:3 cosine"), [
        out("lay_film", 3, SMOOTH), out("film_colour", 3, CHAINED), out("film_mirrors", 3, CHAINED),
        out("film_toward", 4, CHAINED), out("filmed", 4, CHAINED), out("reflectance_toward", 4, CHAINED),
    ], evaluate_thin_film, thin_film_cases(), {
        "no film", "over a denser base", "over a thinner base", "a film seen from inside"}),
]
