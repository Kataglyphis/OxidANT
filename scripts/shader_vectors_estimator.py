"""The cases and evaluation of path_estimator for generate-shader-vectors.py."""
import shader_model as sm
import shader_model_estimator as se
import shader_model_lighting as sl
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
    surface,
    unit,
    word,
)


def evaluate_path_estimator(i: Values) -> dict[str, list[float]]:
    rng = se.PathRng(*(int(w) for w in i["rng"]))
    seeded = se.path_rng_seed(word(i, "pixel_index"), word(i, "stream"))
    drawn, drawn_rng = se.rng_next(rng)
    pair, pair_rng = se.rng_next_pair(rng)
    alive, kept, roulette_rng = se.russian_roulette_survives(word(i, "bounce"), sm.vec3(i["throughput"]), rng)
    t, b = se.orthonormal_basis(sm.vec3(i["n"]))
    s, dielectric = surface(i, l="none"), sm.Vec(*i["dielectric"])
    s.reflectance = sl.surface_reflectance(s.albedo, s.metallic, dielectric)
    direction, weight, density, bounce_rng = se.sample_bounce(s, sm.vec3(i["face_normal"]), rng)
    given = se.bounce_towards(s, sm.vec3(i["towards"]), sm.vec3(i["face_normal"]))
    n_dot_v, alpha = one(i, "n_dot_v"), one(i, "alpha")
    return {
        "mix_bits": flat(se.mix_bits(word(i, "pixel_index"))),
        "owen_scramble": flat(se.owen_scramble(rng.index, rng.seed)),
        "sobol_second": flat(se.sobol_second(rng.index)),
        "path_rng_seed": flat(seeded.seed, seeded.index, seeded.dimension),
        "rng_next": flat(drawn),
        "rng_next.dimension": flat(drawn_rng.dimension),
        "rng_next_pair": flat(pair),
        "rng_next_pair.dimension": flat(pair_rng.dimension),
        "russian_roulette_survives": flat(alive),
        "russian_roulette_survives.throughput": flat(kept),
        "russian_roulette_survives.dimension": flat(roulette_rng.dimension),
        "orthonormal_basis.t": flat(t),
        "orthonormal_basis.b": flat(b),
        "cosine_direction": flat(se.cosine_direction(s.n, sm.Vec(*i["u"]))),
        "sample_ggx_visible_normal": flat(se.sample_ggx_visible_normal(sm.vec3(i["local_v"]), alpha, sm.Vec(*i["u"]))),
        "ggx_visible_normal_pdf": flat(se.ggx_visible_normal_pdf(n_dot_v, one(i, "n_dot_h"), alpha)),
        "specular_lobe_probability": flat(
            se.specular_lobe_probability(s.albedo, s.metallic, sm.Vec(*i["f0"], dielectric.w), n_dot_v)),
        "sample_bounce.direction": flat(direction),
        "sample_bounce.weight": flat(weight),
        "sample_bounce.pdf": flat(density),
        "sample_bounce.dimension": flat(bounce_rng.dimension),
        "power_heuristic": flat(se.power_heuristic(*sm.Vec(*i["pdfs"]).c)),
        "bounce_towards.direction": flat(given[0]),
        "bounce_towards.weight": flat(given[1]),
        "bounce_towards.pdf": flat(given[2]),
        "drawn_index": [se.drawn_index(one(i, "pick"), word(i, "count"))],
    }


def path_estimator_cases() -> list[tuple[str, Values]]:
    base: Values = {
        "pixel_index": [0], "stream": [3], "rng": [12345, 3, 0], "bounce": [4], "throughput": [0.5, 0.5, 0.5],
        "n": unit(0.2, 1.0, -0.1), "face_normal": [0.0, 1.0, 0.0], "v": unit(0.0, 1.0, 1.0),
        "albedo": [0.8, 0.2, 0.1], "metallic": [0.5], "roughness": [0.4], "f0": [0.42, 0.12, 0.07],
        "dielectric": [0.04, 0.04, 0.04, 1.0], "local_v": [0.0, 0.6, 0.8], "alpha": [0.16], "u": [0.3, 0.6], "n_dot_v": [0.8], "n_dot_h": [0.95],
        "pdfs": [0.3, 1.2], "towards": [0.4, 1.5, 0.3], "count": [7], "pick": [0.3],
    }
    white = [0.9, 0.9, 0.9]
    rows: list[tuple[str, Values]] = [
        ("the retired dual-target guard's surface", {}),
        ("a pixel and a stream that wrap the seed", {"pixel_index": [4000000000], "stream": [7], "rng": [0, 0, 0]}),
        ("the largest seed, sample and a late dimension", {"rng": [4294967295, 4294967295, 77], "pixel_index": [1920 * 1080 - 1]}),
        ("roulette waits for the fourth segment", {"bounce": [2], "throughput": [0.01, 0.01, 0.01]}),
        ("roulette ends a dim path", {"throughput": [0.01, 0.02, 0.03], "rng": [4, 3, 0]}),
        ("roulette keeps a bright path and reweights it", {"throughput": [2.0, 1.0, 0.5], "rng": [1, 3, 0]}),
        ("a normal facing down takes the other basis", {"n": [0.0, 0.0, -1.0], "face_normal": [0.0, 0.0, -1.0],
                                                       "v": unit(0.3, 0.1, -1.0)}),
        ("a normal in the z = 0 plane", {"n": [1.0, 0.0, 0.0], "face_normal": [1.0, 0.0, 0.0], "v": unit(1.0, 0.5, 0.2)}),
        ("visible normals seen along the normal", {"local_v": [0.0, 0.0, 1.0], "u": [0.7, 0.2]}),
        ("visible normals at a grazing view and a tiny alpha", {"local_v": unit(0.99, 0.0, 0.05), "alpha": [0.002],
                                                               "n_dot_v": [0.05], "n_dot_h": [0.99]}),
        ("visible normals at alpha one", {"local_v": unit(-0.4, 0.3, 0.6), "alpha": [1.0], "u": [0.95, 0.05]}),
        ("a metal bounces into its specular lobe", {"metallic": [1.0], "albedo": [0.95, 0.64, 0.54], "rng": [62, 3, 0]}),
        ("a smooth metal's narrow lobe", {"metallic": [1.0], "roughness": [0.18], "rng": [62, 1, 0], "towards": [0.2, 0.7, -0.7]}),
        ("a white dielectric bounces into its diffuse lobe", {"metallic": [0.0], "albedo": white, "rng": [4, 3, 0]}),
        ("a diamond under a blue specular colour", {"metallic": [0.0], "dielectric": [0.05, 0.05, 0.17, 1.0]}),
        ("half a dielectric without its specular term", {"dielectric": [0.0, 0.0, 0.0, 0.0]}),
        ("a bounce below the face normal ends the path", {"face_normal": [0.0, -1.0, 0.0], "metallic": [0.0],
                                                         "albedo": white, "rng": [4, 3, 0]}),
        ("a sample no other technique could draw counts whole", {"pdfs": [0.3, 0.0]}),
        ("a sample another technique draws far more densely hardly counts", {"pdfs": [0.02, 90.0]}),
        ("a tiny light's density, whose square no float holds", {"pdfs": [4.0, 3.0e30]}),
        ("two densities whose squares no float holds", {"pdfs": [2.0e25, 3.0e25]}),
        ("two densities whose squares vanish", {"pdfs": [2.0e-25, 3.0e-25]}),
        ("a uniform number that rounded up to 1 draws the last of the things", {"pick": [1.0]}),
        ("one thing is always drawn", {"count": [1]}),
        ("one of many things", {"count": [4096], "pick": [0.70005]}),
        ("a given direction below the surface", {"towards": [0.1, -1.0, 0.2]}),
        ("a given direction in a metal's highlight", {"metallic": [1.0], "rng": [62, 3, 0], "towards": [0.24, 0.5, -0.83]}),
    ]
    draw, given = Draw(11), Draw(119)
    for index in range(6):
        n = draw.direction()
        local_v = draw.direction([0.0, 0.0, 1.0])
        rows.append((f"seeded surface {index}", {
            "pixel_index": [draw.whole(0, 1 << 22)], "stream": [draw.whole(0, 64)], "rng": [draw.whole(0, 1 << 32), draw.whole(0, 1 << 16), draw.whole(0, 40)],
            "bounce": [draw.whole(0, 9)], "throughput": draw.nums(0.0, 1.5), "n": n, "face_normal": n,
            "v": draw.direction(n), "albedo": draw.nums(0.0, 1.0), "metallic": [draw.num(0.0, 1.0)],
            "roughness": [draw.num(0.05, 1.0)], "f0": draw.nums(0.02, 1.0), "local_v": local_v,
            "alpha": [draw.num(0.01, 1.0)], "u": draw.nums(0.0, 1.0, 2), "n_dot_v": [draw.num(0.05, 1.0)],
            "n_dot_h": [draw.num(0.0, 1.0)], "pdfs": given.nums(0.0, 20.0, 2), "towards": given.direction(n)}))
    return merged(base, rows)


MODULES = [
    Module("path_estimator", ports(
        "pixel_index/u32 stream/u32 rng:3/u32 bounce/u32 throughput:3 n:3 face_normal:3 v:3 albedo:3 metallic roughness "
        "f0:3 dielectric:4 local_v:3 alpha u:2 n_dot_v n_dot_h pdfs:2 towards:3 count/u32 pick"), [
        out("mix_bits", 1), out("owen_scramble", 1), out("sobol_second", 1), out("path_rng_seed", 3),
        out("rng_next", 1, (1e-7, 1e-6)), out("rng_next.dimension", 1), out("rng_next_pair", 2, (1e-7, 1e-6)),
        out("rng_next_pair.dimension", 1),
        out("russian_roulette_survives", 1), out("russian_roulette_survives.throughput", 3, SMOOTH),
        out("russian_roulette_survives.dimension", 1), out("orthonormal_basis.t", 3, SMOOTH),
        out("orthonormal_basis.b", 3, SMOOTH), out("cosine_direction", 3, SMOOTH),
        out("sample_ggx_visible_normal", 3, CHAINED),
        out("ggx_visible_normal_pdf", 1, SMOOTH), out("specular_lobe_probability", 1, SMOOTH),
        out("sample_bounce.direction", 3, CHAINED), out("sample_bounce.weight", 3, CHAINED), out("sample_bounce.pdf", 1, CHAINED),
        out("sample_bounce.dimension", 1), out("power_heuristic", 1, SMOOTH), out("bounce_towards.direction", 3, SMOOTH),
        out("bounce_towards.weight", 3, CHAINED), out("bounce_towards.pdf", 1, CHAINED), out("drawn_index", 1),
    ], evaluate_path_estimator, path_estimator_cases(), {
        "roulette not yet", "roulette ends the path", "roulette keeps the path", "view along the normal",
        "specular lobe", "diffuse lobe", "the path ends below a surface", "a pair skips a dimension", "no other technique"}),
]
