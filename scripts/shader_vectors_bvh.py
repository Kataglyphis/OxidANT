"""bvh_walk's cases and evaluation for generate-shader-vectors.py, over bvh_walk_test.slang's TwoStands."""
from collections.abc import Sequence

import shader_model as sm
import shader_model_bvh as sb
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
    word,
)

EXACT = (0.0, 1e-6)


def stand(ray: sb.Ray) -> tuple[sm.Vec, sm.Vec]:
    return ray.origin, ray.direction


def large_stand(ray: sb.Ray) -> tuple[sm.Vec, sm.Vec]:
    return (ray.origin - sm.Vec(3.0, 0.0, -2.0)) * 0.5, ray.direction * 0.5


def card(z: float) -> Sequence[sm.Vec]:
    return sm.Vec(-1.0, -1.0, z), sm.Vec(1.0, -1.0, z), sm.Vec(-1.0, 1.0, z)


def opaque(_: sm.Vec, __: bool) -> bool:
    return False


def far_half(barycentrics: sm.Vec, _: bool) -> bool:
    return sm.below(0.5, barycentrics.x, "the cut-out's edge")


def far_half_or_back(barycentrics: sm.Vec, front: bool) -> bool:
    if not front:
        sm.visit("a back")
    return far_half(barycentrics, front) or not front


TWO_STANDS = (stand, large_stand)


def mesh(blends: int) -> Sequence[sb.Triangle]:
    return (card(0.0), opaque), (card(1.0), far_half_or_back if blends else far_half), (card(0.0), opaque)


def evaluate_bvh_walk(i: Values) -> dict[str, list[float]]:
    ray = sb.Ray(sm.vec3(i["origin"]), sm.vec3(i["direction"]), one(i, "tmin"), one(i, "tmax"))
    inv = sb.safe_inverse(ray.direction)
    best = sb.Hit(one(i, "best_t"), word(i, "best_instance"), word(i, "best_triangle"), sm.Vec(0.0, 0.0))
    hit = sb.walk_bvh(() if word(i, "empty") else TWO_STANDS, mesh(word(i, "blends")), ray)
    axis = sb.longest_axis(ray.direction)
    slant = sb.ray_slant(ray.direction, axis)
    corners = [sm.vec3(i[f"p{k}"]) for k in range(3)]
    return {
        "nudge": flat(sb.nudge(ray.direction.x)),
        "safe_inverse": flat(inv),
        "box_entry": flat(sb.box_entry(sm.vec3(i["lo"]), sm.vec3(i["hi"]), ray.origin, inv, ray.tmin, ray.tmax)),
        "longest_axis": [axis],
        "axis_last": flat(sb.axis_last(ray.direction, axis)),
        "level_ray.slant": flat(slant),
        "seen_corner": flat(sb.seen_corner(corners[0], ray.origin, slant, axis)),
        "edge_side": flat(sb.edge_side(corners[1].xy, corners[2].xy)),
        "intersect_triangle": flat(sb.intersect_triangle(ray.origin, ray.direction, corners)),
        "trace_closer": [int(sb.trace_closer(one(i, "t"), word(i, "instance"), word(i, "triangle"), best))],
        "trace_miss.t": flat(ray.tmax),
        "trace_miss.instance": [sb.NO_HIT],
        "walk_bvh.t": flat(hit.t),
        "walk_bvh.instance": [hit.instance],
        "walk_bvh.triangle": [hit.triangle],
        "walk_bvh.barycentrics": flat(hit.barycentrics),
        "walk_bvh.any": [int(hit.instance != sb.NO_HIT)],
    }


def bvh_walk_cases() -> list[tuple[str, Values]]:
    base: Values = {
        "origin": [-0.4, -0.3, 5.0], "direction": [0.0, 0.0, -1.0], "tmin": [0.0], "tmax": [100.0], "empty": [0], "blends": [0],
        "lo": [-1.0, -1.0, -1.0], "hi": [1.0, 1.0, 1.0],
        "p0": [-1.0, -1.0, 0.5], "p1": [1.0, -1.0, 0.5], "p2": [-1.0, 1.0, 0.5],
        "t": [2.0], "instance": [1], "triangle": [4], "best_t": [3.0], "best_instance": [1], "best_triangle": [2],
    }
    rows: list[tuple[str, Values]] = [
        ("the front card's kept half stops the ray", {}),
        ("the cut-out half lets it through to the lower twin", {"origin": [0.3, -0.8, 5.0], "t": [4.0]}),
        ("a segment that ends before the front card", {"tmax": [3.5]}),
        ("a segment that starts behind the front card", {"tmin": [4.5], "best_t": [2.0]}),
        ("a segment between the cards", {"tmin": [4.2], "tmax": [4.8], "best_t": [2.0], "best_triangle": [9]}),
        ("a scene without instances", {"empty": [1]}),
        ("the large stand's front card", {"origin": [2.2, -0.9, 6.0]}),
        ("the large stand's cut-out", {"origin": [3.8, -1.5, 6.0], "best_t": [2.0], "best_instance": [2]}),
        ("from behind the back card comes first", {"origin": [-0.4, -0.3, -9.0], "direction": [0.0, 0.0, 1.0]}),
        ("a card between two others stops a ray from behind",
         {"origin": [-0.4, -0.3, 0.5], "direction": [0.0, 0.0, 1.0]}),
        ("a ray with a choice passes the same card's back",
         {"origin": [-0.4, -0.3, 0.5], "direction": [0.0, 0.0, 1.0], "blends": [7]}),
        ("and meets its front", {"blends": [7]}),
        ("a slanted ray leaves the small stand for the large one",
         {"origin": [-0.9, 0.4, 3.0], "direction": [1.1, -0.3, -1.4]}),
        ("a ray past every card", {"origin": [0.9, 0.9, 5.0], "p1": [-0.5, -1.0, 0.5]}),
        ("a ray along the cards meets none", {"origin": [-4.0, 0.2, 0.25], "direction": [1.0, 0.0, 0.0]}),
        ("a ray away from the scene", {"direction": [0.0, 0.0, 1.0], "p2": [-1.0, -0.5, 0.5]}),
        ("an unnormalized direction measures in its own units", {"direction": [0.05, 0.02, -4.0], "tmax": [20.0]}),
        ("a tie with a lower instance keeps the best", {"best_t": [2.0], "best_instance": [0]}),
        ("a tie in one instance goes to the lower triangle", {"best_t": [2.0], "triangle": [1]}),
        ("a box entered from inside", {"origin": [-0.4, -0.3, 0.5], "direction": [0.2, 0.1, -1.0]}),
        ("a box behind the ray", {"origin": [-0.4, -0.3, -3.0], "direction": [0.1, 0.1, -1.0]}),
        ("a ray on two triangles' shared edge meets the one", {"origin": [0.0, 0.0, 5.0]}),
        ("and not the other",
         {"origin": [0.0, 0.0, 5.0], "p0": [1.0, 1.0, 0.5], "p1": [-1.0, 1.0, 0.5], "p2": [1.0, -1.0, 0.5]}),
        ("a ray through a fan's hub meets one triangle",
         {"p0": [-0.4, -0.3, 0.5], "p1": [0.6, -0.3, 0.5], "p2": [-0.4, 0.7, 0.5]}),
        ("the fan's second is not it", {"p0": [-0.4, -0.3, 0.5], "p1": [-0.4, 0.7, 0.5], "p2": [-1.4, -0.3, 0.5]}),
        ("nor its third", {"p0": [-0.4, -0.3, 0.5], "p1": [-1.4, -0.3, 0.5], "p2": [-0.4, -1.3, 0.5]}),
        ("nor its fourth", {"p0": [-0.4, -0.3, 0.5], "p1": [-0.4, -1.3, 0.5], "p2": [0.6, -0.3, 0.5]}),
        ("a ray along y", {"origin": [0.1, 4.0, 0.2], "direction": [0.1, -2.0, 0.05],
                           "p0": [-1.0, 0.0, -1.0], "p1": [2.0, 0.3, -1.0], "p2": [0.0, -0.4, 2.0]}),
        ("a ray along -x", {"origin": [6.0, 0.1, 0.2], "direction": [-3.0, 0.2, 0.1],
                            "p0": [0.0, -1.0, -1.0], "p1": [0.5, 2.0, -1.0], "p2": [-0.5, 0.0, 2.0]}),
    ]
    draw = Draw(24)
    for k in range(8):
        origin = [draw.num(-3.0, 6.0), draw.num(-2.5, 2.5), draw.num(3.0, 6.0)]
        target = [draw.num(-0.9, 4.5), draw.num(-0.9, 0.9), draw.num(-2.0, 1.0)]
        rows.append((f"a drawn ray {k}", {
            "origin": origin, "direction": [b - a for a, b in zip(origin, target, strict=True)], "tmax": [3.0],
            "t": [draw.num(0.5, 4.0)], "best_instance": [draw.whole(0, 3)]}))
    return merged(base, rows)


MODULES = [
    Module("bvh_walk", ports(
        "origin:3 direction:3 tmin tmax empty/u32 blends/u32 lo:3 hi:3 p0:3 p1:3 p2:3 t instance/u32 triangle/u32 best_t "
        "best_instance/u32 best_triangle/u32"), [
        out("nudge", 1, EXACT), out("safe_inverse", 3, EXACT), out("box_entry", 1, SMOOTH),
        out("longest_axis", 1), out("axis_last", 3, EXACT), out("level_ray.slant", 3, SMOOTH),
        out("seen_corner", 3, CHAINED), out("edge_side", 1, SMOOTH), out("intersect_triangle", 3, CHAINED),
        out("trace_closer", 1), out("trace_miss.t", 1, EXACT),
        out("trace_miss.instance", 1), out("walk_bvh.t", 1, CHAINED), out("walk_bvh.instance", 1),
        out("walk_bvh.triangle", 1), out("walk_bvh.barycentrics", 2, CHAINED), out("walk_bvh.any", 1),
    ], evaluate_bvh_walk, bvh_walk_cases(), {
        "zero component", "box missed", "axis 0", "axis 1", "axis 2", "on an edge", "missed", "tie", "let through",
        "a back"}),
]
