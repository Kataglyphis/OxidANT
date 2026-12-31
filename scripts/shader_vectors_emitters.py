"""emitters' cases and evaluation for generate-shader-vectors.py."""
import shader_model as sm
import shader_model_emitters as em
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


def evaluate_emitters(i: Values) -> dict[str, list[float]]:
    corners = (sm.vec3(i["a"]), sm.vec3(i["b"]), sm.vec3(i["c"]))
    table = em.stepped_emitters(word(i, "instances"), word(i, "parts"), corners)
    zero = sm.Vec(0.0, 0.0, 0.0)
    drawn = em.EmitterPoint(0, 0, sm.Vec(0.0, 0.0), zero, zero, sm.Real(0.0))
    if table.instances > 0:
        drawn = em.draw_emitter(table, sm.Vec(*i["which"]), sm.Vec(*i["part"]), sm.Vec(*i["place"]))
    span = em.emitter_span(corners)
    return {
        "emitter_span": flat(span),
        "density_over": flat(em.density_over(one(i, "chance"), span)),
        "triangle_point": flat(em.triangle_point(sm.Vec(*i["place"]))),
        "emitter_density": flat(em.emitter_density(table, word(i, "instance"), word(i, "triangle"))),
        "draw_emitter.instance": [drawn.instance],
        "draw_emitter.triangle": [drawn.triangle],
        "draw_emitter.barycentrics": flat(drawn.barycentrics),
        "draw_emitter.position": flat(drawn.position),
        "draw_emitter.normal": flat(drawn.normal),
        "draw_emitter.density": flat(drawn.density),
        "emitter_density.of_the_draw": flat(drawn.density),
        "emitter_pdf": flat(em.emitter_pdf(drawn.density, drawn.normal, sm.vec3(i["l"]), one(i, "distance"))),
    }


def emitters_cases() -> list[tuple[str, Values]]:
    base: Values = {
        "instances": [4], "parts": [5], "a": [0.0, 2.0, 0.0], "b": [1.0, 2.0, 0.2], "c": [0.1, 2.3, 1.0], "which": [0.4, 0.1],
        "part": [0.3, 0.2], "place": [0.7, 0.2], "instance": [2], "triangle": [7], "chance": [0.4], "l": unit(0.3, 0.9, -0.1),
        "distance": [2.0],
    }
    rows: list[tuple[str, Values]] = [
        ("an instance and a triangle that both keep the draw", {"part": [0.7, 0.1]}),
        ("an instance passes the draw on", {"which": [0.1, 0.5], "part": [0.7, 0.1]}),
        ("a triangle passes the draw on", {"part": [0.3, 0.9]}),
        ("no table: nothing is drawn, no triangle has a density", {"instances": [0]}),
        ("the first triangle of a mesh", {"triangle": [1]}),
        ("the last triangle of a mesh", {"triangle": [13]}),
        ("a triangle between two that glow", {"triangle": [8]}),
        ("a triangle before the first that glows", {"triangle": [0]}),
        ("a triangle past the last that glows", {"triangle": [40]}),
        ("a mesh of one triangle", {"instance": [1], "triangle": [1], "which": [0.4, 0.9]}),
        ("another triangle of a mesh of one", {"instance": [3], "triangle": [4]}),
        ("an instance no draw ends at", {"instance": [0], "triangle": [1], "which": [0.8, 0.9]}),
        ("a mesh of many triangles", {"parts": [1000], "triangle": [2002], "part": [0.6181, 0.1]}),
        ("a mesh of a power of two", {"parts": [64], "triangle": [190]}),
        ("the other half of the square the point comes from", {"place": [0.2, 0.7]}),
        ("a corner of the triangle", {"place": [0.001, 0.999]}),
        ("a triangle seen from its side is hit by hardly a ray", {"l": unit(1.0, 0.0, 0.2)}),
        ("a tiny triangle is drawn densely", {"a": [0.0, 0.0, 0.0], "b": [0.0009765625, 0.0, 0.0], "c": [0.0, 0.0009765625, 0.0]}),
        ("a triangle collapsed to a line has no normal and still a density", {"b": [0.0, 2.0, 0.0]}),
    ]
    draw = Draw(131)
    for index in range(8):
        parts = draw.whole(1, 40)
        rows.append((f"seeded emitters {index}", {
            "instances": [draw.whole(2, 12)], "parts": [parts], "a": draw.nums(-2.0, 2.0), "b": draw.nums(-2.0, 2.0),
            "c": draw.nums(-2.0, 2.0), "which": draw.nums(0.0, 1.0, 2), "part": draw.nums(0.0, 1.0, 2),
            "place": draw.nums(0.0, 1.0, 2), "instance": [index % 2 * 2], "triangle": [3 * draw.whole(0, parts) + 1],
            "chance": [draw.num(0.0, 1.0)], "l": draw.direction(), "distance": [draw.num(0.1, 20.0)]}))
    return merged(base, rows)


MODULES = [
    Module("emitters", ports(
        "instances/u32 parts/u32 a:3 b:3 c:3 which:2 part:2 place:2 instance/u32 triangle/u32 chance l:3 distance"), [
        out("emitter_span", 3, SMOOTH), out("density_over", 1, CHAINED), out("triangle_point", 2, SMOOTH),
        out("emitter_density", 1, CHAINED), out("draw_emitter.instance", 1), out("draw_emitter.triangle", 1),
        out("draw_emitter.barycentrics", 2, SMOOTH), out("draw_emitter.position", 3, SMOOTH),
        out("draw_emitter.normal", 3, CHAINED), out("draw_emitter.density", 1, CHAINED),
        out("emitter_density.of_the_draw", 1, CHAINED), out("emitter_pdf", 1, CHAINED),
    ], evaluate_emitters, emitters_cases(), {
        "no emitters", "an instance that is never drawn", "a drawn triangle", "a triangle that is never drawn",
        "the emitter keeps the draw", "another emitter gets the draw", "the point's other half of the square"}),
]
