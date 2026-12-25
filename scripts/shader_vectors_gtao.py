"""gtao's cases and evaluation for generate-shader-vectors.py."""
import math
from collections.abc import Callable
from dataclasses import replace

import shader_model as sm
import shader_model_gtao as sg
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

# The differences of neighbouring depths, which magnify a rounding.
REBUILT = (1e-4, 1e-4)


def two_walls(near: sm.Real, edge: int, x: int, y: int) -> tuple[sm.Real, sm.Real]:
    """gtao_test.slang's TwoWalls: a wall at `near`, and from column `edge` on one twice as far away."""
    return shade(x, y), near if x < edge else near * 0.5


def shade(x: int, y: int) -> sm.Real:
    return sm.real(float((3 * x + 5 * y) & 7) / 8.0)


def floor_side(i: Values, distance: sm.Real) -> sm.Vec:
    """gtao_test.slang's FloorSide: a wall up to `foot` pixels away, then a floor towards the eye, part of it a body."""
    past, fade = sm.rmax(distance - one(i, "foot"), 0.0), one(i, "fade")
    inside = past.v > 0.0 and one(i, "girth").v > 0.0 and sm.below(past, one(i, "girth"), "the body's far side")
    return sm.Vec(one(i, "height") * past / (past + 0.25 * fade), sm.saturate(1.0 - past / fade),
                  *(i["body"] if inside else (-1.0, 0.0)))


def lined_position(x: int, y: int, depth: sm.Real) -> sm.Vec:
    return sm.Vec(0.02 * sm.Real(float(x)), -0.02 * sm.Real(float(y)), -1.0) / depth


def evaluate_gtao(i: Values) -> dict[str, list[float]]:
    tangent, normal = sg.slice_of(sm.vec3(i["to_eye"]), sm.vec3(i["normal"]), sm.vec3(i["direction"]))
    radius, offset = one(i, "radius"), sm.vec3(i["offset"])
    # Both sides of the slice, the tangent's first.
    sides = [normal, sm.Vec(normal.x, -normal.y)]
    rises = [sm.Vec(*c, *i["body"]) for c in zip(i["rises"], i["shares"], strict=True)]
    nexts = [sm.Vec(*c, *i["body"]) for c in zip(i["next"], i["next_shares"], strict=True)]
    raised = [sg.horizon(n, r.x) for n, r in zip(sides, rises, strict=True)]
    start = [sg.walk(n) for n in sides]
    met = [replace(w, fronts=sm.Vec(*i["fronts"]), unders=sm.Vec(*i["unders"])) for w in start]
    first = [sg.step(*walked) for walked in zip(met, sides, rises, strict=True)]
    second = [sg.step(*walked) for walked in zip(first, sides, nexts, strict=True)]
    texel, pixel, size = ([int(c) for c in i[name]] for name in ("texel", "pixel", "size"))
    near = sg.nearness(one(i, "depth"), one(i, "infinity"))
    side = sg.walk_side(lambda d: floor_side(i, d), normal, one(i, "reach"), one(i, "shift"))

    def upsample(values: Callable[[sm.Real], sm.Vec], open_value: sm.Vec) -> sm.Vec:
        def held(x: int, y: int) -> tuple[sm.Vec, sm.Real]:
            value, surface = two_walls(one(i, "expected"), word(i, "edge"), x, y)
            return values(value), surface

        return sg.upsample(held, pixel, [c // 2 for c in size], near, open_value)
    center = one(i, "center")

    def lined(x: int, y: int) -> sm.Real:
        """gtao_test.slang's LinedDepth."""
        row = [*reversed(i["before"]), i["center"][0], *i["after"]]
        return sm.Real(row[x - pixel[0] + 2]) + 0.002 * sm.Real(float(y - pixel[1]))

    return {
        "gtao_site": [float(c) for c in sg.site([c // 2 for c in pixel], [c - 1 for c in size])],
        "gtao_slope": flat(sg.slope(
            sm.Vec(*i["before"]), one(i, "center"), sm.Vec(*i["after"]), one(i, "tolerance"))),
        "gtao_depth_slope": flat(*(sg.depth_slope(lined, pixel, step, center, one(i, "tolerance")) for step in ((1, 0), (0, 1)))),
        "gtao_normal": flat(sg.surface_normal(lined, lined_position, pixel, center, center, sm.Vec(0.0, 0.0, 0.0))),
        "gtao_slice.tangent": flat(tangent),
        "gtao_slice.normal": flat(normal),
        "gtao_falloff": flat(sg.falloff(sg.length(offset), radius)),
        "gtao_rise": flat(sg.rise(offset, sm.vec3(i["normal"]), sm.vec3(i["to_eye"]), radius)),
        "gtao_horizon": flat(*raised),
        "gtao_arc": flat(sg.arc(one(i, "cosine"))),
        "gtao_visible": flat(*(sg.visible(n, h) for n, h in zip(sides, raised, strict=True))),
        "gtao_walk.left": flat(*(w.left for w in start)),
        "gtao_walk.hidden": flat(*(w.hidden for w in start)),
        "gtao_walk.fronts": flat(start[0].fronts),
        "gtao_walk.unders": flat(start[0].unders),
        "gtao_left": flat(*(sg.left_beside(w, n, i["body"][0]) for w, n in zip(met, sides, strict=True))),
        "gtao_step.first_left": flat(*(w.left for w in first)),
        "gtao_step.first_hidden": flat(*(w.hidden for w in first)),
        "gtao_step.second_raised": flat(*(w.raised for w in second)),
        "gtao_step.second_share": flat(*(w.share for w in second)),
        "gtao_step.second_hidden": flat(*(w.hidden for w in second)),
        "gtao_step.first_fronts": flat(first[0].fronts),
        "gtao_step.first_unders": flat(first[0].unders),
        "gtao_end": flat(sg.end(met[0], sides[0]), sg.end(first[1], sides[1])),
        "gtao_jumps": [int(sg.jumps(w, n)) for w, n in zip(first, nexts, strict=True)],
        "gtao_side": flat(sg.end(side, normal)),
        "gtao_noise": flat(sg.noise(*pixel)),
        "gtao_blur_weight": flat(sg.blur_weight(*texel)),
        "gtao_nearness": flat(near),
        "gtao_same_surface": flat(sg.same_surface(near, one(i, "expected"))),
        "gtao_upsample": flat(upsample(sm.Vec, sm.Vec(1.0))),
        "gtao_visible_way": flat(*(sg.visible_way(n, h) for n, h in zip(sides, raised, strict=True))),
        "gtao_step.second_open": flat(*(w.open for w in second)),
        "gtao_step.second_way": flat(*(w.way for w in second)),
        "gtao_end_way": flat(sg.end_way(met[0], sides[0]), sg.end_way(first[1], sides[1])),
        "gtao_walked.way": flat(sg.end_way(side, normal)),
        "gtao_upsample_values": flat(upsample(lambda s: sm.Vec(s, -s, s * s), sm.Vec(0.0, 0.5, 0.0))),
    }


NEAR, FAR = 0.1, 100.0
INFINITY = -NEAR / (FAR - NEAR)
NO_TEXEL = 1e6


def depth_at(distance: float) -> float:
    return INFINITY * (1.0 - FAR / distance)


def nearness_at(distance: float) -> float:
    return -INFINITY * FAR / distance


def named_cases() -> list[tuple[str, Values]]:
    tilted = unit(0.6, 0.2, 0.7)
    return [
        ("a surface that faces the eye, with nothing over it", {}),
        ("a wall on one side", {"rises": [1.0, 0.0], "offset": [0.0, 0.0, 0.2], "cosine": [1.0]}),
        ("a wall on both sides leaves nothing", {"rises": [1.0, 1.0], "cosine": [-1.0]}),
        ("a tilted surface with nothing over it", {"normal": tilted, "cosine": [-0.25]}),
        ("a tilted surface under an occluder on the tangent's side", {"normal": tilted, "rises": [0.4, 0.0]}),
        ("a tilted surface under an occluder on the other side", {"normal": tilted, "rises": [0.0, 0.4]}),
        ("a slice that turns with the pixel", {
            "normal": tilted, "direction": [math.cos(1.1), math.sin(1.1), 0.0], "rises": [0.2, 0.3], "pixel": [1, 1]}),
        ("a point off the image's centre", {
            "to_eye": unit(-0.4, 0.3, 1.0), "normal": unit(0.1, 0.9, 0.3), "direction": [0.0, 1.0, 0.0],
            "rises": [0.1, 0.55], "pixel": [2, 1]}),
        ("a sample under the surface raises nothing", {"offset": [0.1, 0.0, -0.05], "rises": [-0.3, -0.1]}),
        ("a second sample under the first one's horizon hides nothing more", {
            "rises": [0.8, 0.7], "next": [0.3, 0.65]}),
        ("a surface far before this one casts no halo", {"next": [0.98, 0.97], "next_shares": [0.0, 0.0]}),
        ("one that comes into reach fades in", {"next": [0.98, 0.97], "next_shares": [0.05, 0.1]}),
        ("the sky before an occluder says nothing about it", {"shares": [0.0, 0.0], "next": [0.6, 0.4]}),
        ("a body before the point hides what lies behind it", {
            "normal": tilted, "rises": [0.3, 0.1], "fronts": [0.9, 0.86], "unders": [0.8, 1.0], "body": [0.93, 0.7]}),
        ("a wire before it hides no more than the image shows", {
            "normal": tilted, "rises": [0.3, 0.1], "fronts": [0.9, -1.0], "body": [0.93, 0.7]}),
        ("a body with a far front counts by its near underside", {
            "normal": tilted, "rises": [0.3, 0.1], "shares": [0.1, 0.2], "fronts": [0.7, 0.8], "unders": [0.6, 0.9],
            "body": [0.95, 0.5]}),
        ("a body that the walk's end cuts off after two samples", {
            "normal": tilted, "rises": [0.1, 0.2], "fronts": [0.8, 0.7], "unders": [0.4, 0.9], "body": [0.6, 0.3]}),
        ("one that it cuts off after a single sample counts half", {
            "normal": tilted, "rises": [0.1, 0.2], "fronts": [0.85, -1.0], "unders": [0.9, 0.0], "body": [0.8, 0.6]}),
        ("a low sample far before the point begins no body over it", {"offset": [0.4, 0.0, 1.5], "body": [0.9, 0.0]}),
        ("a low one a little out of reach may", {"offset": [0.7, 0.0, 0.1]}),
        ("a sample hardly over the surface is part of it", {"offset": [0.3, 0.0, 0.015]}),
        ("one before the point, half way to the eye", {
            "to_eye": unit(0.0, 0.8, 0.6), "normal": unit(0.0, 1.0, 0.2), "offset": [0.02, 0.12, 0.2]}),
        ("a body that spans three steps", {
            "normal": tilted, "foot": [20.0], "fade": [90.0], "girth": [70.0], "body": [0.9, 0.95], "height": [0.5]}),
        ("a body at the end of the reach", {
            "normal": tilted, "foot": [90.0], "fade": [60.0], "girth": [90.0], "body": [0.9, 0.95], "height": [0.5]}),
        ("a bar that spans two", {
            "normal": tilted, "foot": [40.0], "fade": [90.0], "girth": [30.0], "body": [0.9, 0.95], "height": [0.5]}),
        ("an occluder half way out fades", {"offset": [0.3, 0.1, 0.2], "pixel": [3, 3]}),
        ("an occluder at the radius is gone", {"offset": [0.36, 0.0, 0.4801]}),
        ("a larger radius reaches further", {"offset": [0.3, 0.1, 0.2], "radius": [2.5]}),
        ("an edge on the near side: the slope is the far side's", {"before": [0.6, 0.59], "after": [0.931, 0.932]}),
        ("an edge on the far side: the slope is the near side's", {"after": [0.999, 1.0]}),
        ("a crease one texel ahead", {"after": [0.94, 0.965]}),
        ("the image's first texel", {"before": [NO_TEXEL, NO_TEXEL], "after": [0.945, 0.96]}),
        ("the image's last texel but one", {"before": [0.921, 0.912], "after": [0.94, NO_TEXEL]}),
        ("an image too small for a slope", {"before": [NO_TEXEL, NO_TEXEL], "after": [0.94, NO_TEXEL], "size": [2, 2],
                                           "pixel": [0, 1]}),
        ("a wire before a wall faces the eye", {"before": [0.98, 0.9802], "after": [0.98, 0.9799]}),
        ("a gentle curve keeps the flatter side's slope", {"before": [0.9202, 0.911], "after": [0.9397, 0.9489]}),
        ("an even pixel between two texels of its surface", {"pixel": [8, 5]}),
        ("an even pixel among four", {"pixel": [8, 6]}),
        ("a silhouette between the texels keeps the pixel's side", {"pixel": [8, 6], "edge": [4], "texel": [2, -1]}),
        ("the pixel past the silhouette keeps the far wall's", {
            "pixel": [8, 6], "edge": [4], "depth": [depth_at(10.0)], "texel": [-2, 2]}),
        ("a wire between four texels of the wall behind it keeps its light", {
            "pixel": [8, 6], "depth": [depth_at(4.0)]}),
        ("a gap between four texels of the wall before it keeps its light", {
            "pixel": [8, 6], "depth": [depth_at(7.0)]}),
        ("a surface that rises between its texels keeps their occlusion", {
            "pixel": [8, 6], "edge": [4], "depth": [depth_at(6.5)]}),
        ("the first pixel clamps to the first texel", {"pixel": [0, 0], "texel": [1, 1]}),
        ("a wire at the image's edge cannot be told", {"pixel": [0, 6], "depth": [depth_at(4.0)]}),
        ("an odd target's last pixel clamps to the last texel", {"size": [17, 13], "pixel": [16, 12]}),
        ("a surface a little off the texels'", {"pixel": [8, 6], "depth": [depth_at(5.04)]}),
        ("a depth past the far plane keeps a nearness", {"depth": [0.0], "infinity": [0.0], "expected": [1e-7]}),
        ("a floor's strip between two steps", {"shift": [0.6], "next": [0.9, 0.5], "next_shares": [0.1, 0.2]}),
        ("a strip near the point", {"foot": [3.0], "fade": [9.0], "shift": [0.8]}),
        ("a strip far out", {"foot": [80.0], "fade": [30.0], "shift": [0.1]}),
        ("a card far before the wall hides nothing", {"foot": [30.3], "fade": [0.02], "shift": [0.45]}),
        ("a floor that never leaves the reach", {"foot": [6.0], "fade": [600.0]}),
        ("a floor under the horizon", {"height": [-0.4], "shift": [0.7]}),
        ("a tilted wall over a floor", {"normal": tilted, "foot": [40.0], "fade": [20.0], "shift": [0.2]}),
        ("a reach of a few pixels steps from texel to texel", {"reach": [3.0], "foot": [2.4], "fade": [3.0]}),
    ]


def gtao_cases() -> list[tuple[str, Values]]:
    base: Values = {
        "to_eye": [0.0, 0.0, 1.0], "normal": [0.0, 0.0, 1.0], "direction": [1.0, 0.0, 0.0], "offset": [0.1, 0.0, 0.05],
        "radius": [0.6], "rises": [0.0, 0.0], "shares": [1.0, 0.6], "next": [0.5, 0.2], "next_shares": [0.72, 0.9],
        "fronts": [-1.0, -1.0], "unders": [0.0, 0.0], "body": [-1.0, 0.0], "girth": [0.0],
        "cosine": [0.25], "pixel": [7, 5], "texel": [0, 0], "size": [16, 12],
        "before": [0.92, 0.91], "center": [0.93], "after": [0.94, 0.95], "tolerance": [7e-4], "depth": [depth_at(5.0)],
        "infinity": [INFINITY], "expected": [nearness_at(5.0)], "edge": [8], "foot": [22.0], "fade": [14.0],
        "height": [0.95], "reach": [136.0], "shift": [0.3]}
    rows = named_cases()
    draw = Draw(84)
    for index in range(6):
        angle, distance = draw.num(0.05, 3.1), draw.num(0.5, 60.0)
        size = [draw.whole(8, 4096), draw.whole(8, 4096)]
        rows.append((f"seeded slice {index}", {
            "to_eye": unit(draw.num(-0.5, 0.5), draw.num(-0.5, 0.5), 1.0), "normal": draw.direction([0.0, 0.0, 1.0]),
            "direction": [math.cos(angle), math.sin(angle), 0.0], "offset": draw.nums(-0.3, 0.3),
            "radius": [draw.num(0.4, 1.5)], "rises": draw.nums(0.0, 0.9, 2), "shares": draw.nums(0.0, 1.0, 2),
            "next": draw.nums(0.0, 0.9, 2), "next_shares": draw.nums(0.0, 1.0, 2), "cosine": [draw.num(-0.99, 0.99)],
            "pixel": [draw.whole(0, size[0]), draw.whole(0, size[1])], "size": [*size],
            "texel": [draw.whole(-2, 3), draw.whole(-2, 3)], "before": draw.nums(0.5, 1.0, 2),
            "center": [draw.num(0.5, 1.0)], "after": draw.nums(0.5, 1.0, 2), "tolerance": [draw.num(0.05, 0.5)],
            "depth": [depth_at(distance * draw.num(0.985, 1.015))], "expected": [nearness_at(distance)],
            "edge": [draw.whole(0, size[0] // 2)], "foot": [draw.num(1.0, 90.0)], "fade": [draw.num(2.0, 60.0)],
            "height": [draw.num(0.2, 1.0)], "reach": [draw.num(20.0, 380.0)], "shift": [draw.num(0.0, 1.0)],
            "fronts": draw.nums(-0.9, 0.99, 2), "unders": draw.nums(0.0, 1.0, 2),
            "body": [draw.num(-0.9, 0.99), draw.num(0.0, 1.0)], "girth": [draw.num(5.0, 90.0)]}))
    return merged(base, rows)


MODULES = [
    Module("gtao", ports("to_eye:3 normal:3 direction:3 offset:3 radius rises:2 shares:2 next:2 next_shares:2 "
                         "fronts:2 unders:2 body:2 cosine pixel:2/u32 texel:2/i32 size:2/i32 before:2 center after:2 "
                         "tolerance depth infinity expected edge/i32 foot fade height girth reach shift"), [
        out("gtao_site", 2), out("gtao_slope", 1, SMOOTH), out("gtao_depth_slope", 2, SMOOTH), out("gtao_normal", 3, REBUILT),
        out("gtao_slice.tangent", 3, SMOOTH),
        out("gtao_slice.normal", 2, SMOOTH), out("gtao_falloff", 1, SMOOTH), out("gtao_rise", 4, SMOOTH),
        out("gtao_horizon", 2, CHAINED), out("gtao_arc", 1, SMOOTH), out("gtao_visible", 2, CHAINED),
        out("gtao_walk.left", 2, CHAINED), out("gtao_walk.hidden", 2, SMOOTH), out("gtao_walk.fronts", 2, SMOOTH),
        out("gtao_walk.unders", 2, SMOOTH), out("gtao_left", 2, CHAINED),
        out("gtao_step.first_left", 2, CHAINED),
        out("gtao_step.first_hidden", 2, CHAINED), out("gtao_step.second_raised", 2, SMOOTH),
        out("gtao_step.second_share", 2, SMOOTH), out("gtao_step.second_hidden", 2, CHAINED),
        out("gtao_step.first_fronts", 2, SMOOTH), out("gtao_step.first_unders", 2, SMOOTH),
        out("gtao_end", 2, CHAINED), out("gtao_jumps", 2),
        out("gtao_side", 1, CHAINED),
        out("gtao_noise", 2, SMOOTH), out("gtao_blur_weight", 1, SMOOTH), out("gtao_nearness", 1, (1e-7, 1e-5)),
        out("gtao_same_surface", 1, (1e-3, 1e-3)), out("gtao_upsample", 1, (1e-3, 1e-3)),
        out("gtao_visible_way", 4, CHAINED), out("gtao_step.second_open", 2, CHAINED), out("gtao_step.second_way", 4, CHAINED),
        out("gtao_end_way", 4, CHAINED), out("gtao_walked.way", 2, CHAINED),
        out("gtao_upsample_values", 3, (1e-3, 1e-3)),
    ], evaluate_gtao, gtao_cases(), {
        "full", "fading", "out of reach", "under the surface", "raised", "straight up", "the mean of two shares",
        "a share of its own", "the same surface", "another surface", "no neighbour in the surface's plane", "a plane",
        "the side ahead", "the side behind", "past the target's edge", "a wire between the texels",
        "a surface the texels lie on", "a step ahead", "the gap closes from below", "the gap closes from beyond",
        "the surface itself", "hardly over it", "before the surface", "a body before the point",
        "nothing or a wire before the point", "two samples on a body at the end", "one sample on a body at the end",
        "no body at the end"}),
]
