"""particles's cases and evaluation for generate-shader-vectors.py."""
import shader_model as sm
import shader_model_particles as sp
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

# The projection's third row of a lens from 0.1 to 100 with the depth reversed.
NEAR, FAR = 0.1, 100.0
LENS = [NEAR / (FAR - NEAR), NEAR * FAR / (FAR - NEAR)]


def evaluate_particles(i: Values) -> dict[str, list[float]]:
    source = sp.Source(sm.vec3(i["place"]), one(i, "radius"), sm.vec3(i["axis"]), one(i, "cos_cone"), one(i, "speed"),
                       one(i, "speed_spread"), one(i, "life"), one(i, "life_spread"))
    seed, serial, slot = word(i, "seed"), word(i, "serial"), word(i, "slot")
    born = sp.birth(source, seed, serial)
    moved = sp.step(sm.vec3(i["position"]), sm.vec3(i["velocity"]), sm.vec3(i["gravity"]), one(i, "drag"), one(i, "dt"))
    key = sp.sort_key(word(i, "alive") != 0, one(i, "depth"))
    return {
        "particle_random": flat(sp.random(seed, serial, word(i, "draw"))),
        "particle_cone_direction": flat(sp.cone_direction(source.axis, source.cos_cone, sm.Vec(*i["u"]))),
        "particle_birth.position": flat(born[0]),
        "particle_birth.velocity": flat(born[1]),
        "particle_birth.life": flat(born[2]),
        "particle_step.position": flat(moved[0]),
        "particle_step.velocity": flat(moved[1]),
        "particle_birth_offset": flat(sp.birth_offset(slot, word(i, "first"), word(i, "budget"))),
        "particle_envelope": flat(sp.envelope(one(i, "t"))),
        "particle_disk": flat(sp.disk(sm.Vec(*i["at"]))),
        "particle_surface_depth": flat(sp.surface_depth(one(i, "stored"), sm.Vec(*i["lens"]))),
        "particle_fade": flat(sp.fade(one(i, "depth"), one(i, "surface"), one(i, "near"), one(i, "softness"))),
        "particle_scattered": flat(sp.scattered(sm.vec3(i["sun"]), sm.vec3(i["sky"]))),
        "particle_sort_key": flat(key),
        "particle_sorts_before": flat(sp.sorts_before((key, slot), (word(i, "key_x"), word(i, "key_y")))),
        "particle_sort_pair": flat(*sp.sort_pair(word(i, "index"), word(i, "half_block"), word(i, "flip") != 0)),
    }


def particle_cases() -> list[tuple[str, Values]]:
    base: Values = {
        "seed": [7], "serial": [0], "draw": [0], "place": [1.0, 2.0, 3.0], "radius": [0.5], "axis": [0.0, 1.0, 0.0],
        "cos_cone": [0.9], "speed": [4.0], "speed_spread": [0.3], "life": [2.0], "life_spread": [0.25], "u": [0.3, 0.7],
        "position": [0.5, 1.0, -2.0], "velocity": [1.0, 5.0, -0.5], "gravity": [0.0, -9.81, 0.0], "drag": [0.0],
        "dt": [0.25], "slot": [5], "first": [2], "budget": [16], "t": [0.5], "at": [0.3, -0.4], "stored": [0.02],
        "lens": LENS, "depth": [5.0], "surface": [5.5], "near": [NEAR], "softness": [1.0], "sun": [3.0, 2.5, 2.0],
        "sky": [0.2, 0.3, 0.5], "alive": [1], "key_x": [3000000000], "key_y": [9], "index": [5], "half_block": [4],
        "flip": [1]}
    rows: list[tuple[str, Values]] = [
        ("a ballistic step without drag", {}),
        ("a step of no time moves nothing", {"dt": [0.0], "drag": [2.0]}),
        ("a drag the series takes", {"drag": [0.3], "dt": [0.2]}),
        ("a drag the quotient takes", {"drag": [3.0], "dt": [0.5]}),
        ("a drag that has long stopped it", {"drag": [10.0], "dt": [4.0]}),
        ("the ring's next slot is its last one", {"slot": [1], "first": [15], "budget": [16]}),
        ("a slot that is born again now", {"slot": [2]}),
        ("the whole sphere", {"cos_cone": [-1.0], "u": [0.8, 0.1], "radius": [0.0]}),
        ("a cone without a width, down", {"cos_cone": [1.0], "axis": [0.0, -1.0, 0.0], "speed_spread": [0.0]}),
        ("just born", {"t": [0.0], "at": [0.0, 0.0]}),
        ("fading in", {"t": [0.04], "at": [0.6, 0.1]}),
        ("fading out", {"t": [0.9], "at": [0.7, 0.8]}),
        ("nothing behind it", {"stored": [0.0], "surface": [100.0]}),
        ("behind the surface", {"surface": [4.0], "alive": [0], "key_x": [0xFFFFFFFF], "key_y": [4]}),
        ("in front of a hard surface", {"softness": [0.0], "surface": [5.1]}),
        ("at the near plane", {"depth": [0.3], "stored": [1.0]}),
        ("behind the eye", {"depth": [-2.0], "key_x": [0xFFFFFFFE], "key_y": [6]}),
        ("a step inside a block", {"flip": [0], "index": [13], "half_block": [1]}),
        ("a flip of the largest block", {"index": [32767], "half_block": [32768]}),
    ]
    draw = Draw(2612)
    for index in range(10):
        rows.append((f"seeded particle {index}", {
            "seed": [draw.whole(0, 1 << 32)], "serial": [draw.whole(0, 1 << 32)], "draw": [draw.whole(0, 7)],
            "place": draw.nums(-3.0, 3.0), "radius": [draw.num(0.0, 2.0)], "axis": unit(*draw.nums(-1.0, 1.0)),
            "cos_cone": [draw.num(-1.0, 0.95)], "speed": [draw.num(0.0, 20.0)], "speed_spread": [draw.num(0.0, 1.0)],
            "life": [draw.num(0.1, 9.0)], "life_spread": [draw.num(0.0, 1.0)], "u": draw.nums(0.0, 1.0, 2),
            "position": draw.nums(-4.0, 4.0), "velocity": draw.nums(-9.0, 9.0), "gravity": draw.nums(-10.0, 10.0),
            "drag": [draw.num(0.0, 3.0)], "dt": [draw.num(0.001, 0.5)], "slot": [draw.whole(0, 100)],
            "first": [draw.whole(0, 100)], "budget": [100], "t": [draw.num(0.0, 1.0)], "at": draw.nums(-1.0, 1.0, 2),
            "stored": [draw.num(0.001, 0.2)], "depth": [draw.num(1.0, 9.0)], "surface": [draw.num(1.0, 9.0)],
            "softness": [draw.num(0.1, 2.0)], "sun": draw.nums(0.0, 9.0), "sky": draw.nums(0.0, 1.0),
            "index": [draw.whole(0, 512)], "half_block": [1 << draw.whole(0, 9)], "flip": [draw.whole(0, 2)]}))
    return merged(base, rows)


MODULES = [
    Module("particles", ports(
        "seed/u32 serial/u32 draw/u32 place:3 radius axis:3 cos_cone speed speed_spread life life_spread u:2 position:3 "
        "velocity:3 gravity:3 drag dt slot/u32 first/u32 budget/u32 t at:2 stored lens:2 depth surface near softness "
        "sun:3 sky:3 alive/u32 key_x/u32 key_y/u32 index/u32 half_block/u32 flip/u32"), [
        out("particle_random", 1, SMOOTH), out("particle_cone_direction", 3, CHAINED),
        out("particle_birth.position", 3, CHAINED), out("particle_birth.velocity", 3, (1e-4, 1e-4)),
        out("particle_birth.life", 1, SMOOTH), out("particle_step.position", 3, CHAINED),
        out("particle_step.velocity", 3, CHAINED), out("particle_birth_offset", 1), out("particle_envelope", 1, SMOOTH),
        out("particle_disk", 1, SMOOTH), out("particle_surface_depth", 1, SMOOTH), out("particle_fade", 1, CHAINED),
        out("particle_scattered", 3, SMOOTH), out("particle_sort_key", 1), out("particle_sorts_before", 1),
        out("particle_sort_pair", 2),
    ], evaluate_particles, particle_cases(), {
        "hardly any drag", "drag", "round the ring", "a dead slot", "behind the eye", "equal keys", "a flip", "no flip"}),
]
