"""temporal's cases and evaluation for generate-shader-vectors.py."""
import math

import shader_model as sm
import shader_model_temporal as st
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


def moved_edge(i: Values) -> st.Texels:
    """temporal_test.slang's MovedEdge: two striped shades that meet at a column, another one in the last picture."""
    near, far, spanned = sm.vec3(i["near_shade"]), sm.vec3(i["far_shade"]), one(i, "spanned")
    edge, was = word(i, "edge"), word(i, "was")

    def shade(x: int, y: int, at: int) -> sm.Vec:
        return (near if x < at else far) * (1.0 + 0.125 * float((x + 3 * y) & 3))

    def last(x: int, y: int) -> sm.Vec:
        return sm.Vec(*shade(x, y, was).c, spanned if x < was else 0.5 * spanned)

    return st.Texels(
        color=lambda x, y: shade(x, y, edge),
        samples=word(i, "samples"),
        sampled=lambda x, y, index: shade(x, y, edge) * (1.0 + 0.0625 * float(index) if x == edge else 1.0),
        depth=lambda x, _: sm.real(i["depths"][0 if x < edge else 1]),
        motion=lambda x, _: sm.Vec(*(i["motion_near"] if x < edge else (st.UNMOVED, st.UNMOVED))),
        last=last)


def evaluate_temporal(i: Values) -> dict[str, list[float]]:
    rows = [sm.Vec(*i[name]) for name in ("to_last_x", "to_last_y", "to_last_w")]
    frame = st.Frame([rows[0], rows[1], sm.Vec(0.0, 0.0, 0.0, 0.0), rows[2]], sm.Vec(*i["jitter"]), one(i, "sky_depth"),
                     one(i, "frames"), word(i, "held") != 0, one(i, "exposure"), word(i, "moves") != 0)
    history, picture = sm.vec3(i["history"]), moved_edge(i)
    texel, size, larger, target = ([int(c) for c in i[name]] for name in ("texel", "size", "larger", "target"))
    nearest = st.nearest_texel(target, larger, size, frame.jitter)
    samples, apart = st.pixel_samples(picture, nearest, frame.exposure)
    return {
        "temporal_shown": flat(st.shown(sm.vec3(i["radiance"]), frame.exposure)),
        "temporal_radiance": flat(st.radiance(sm.vec3(i["shown"]), frame.exposure)),
        "temporal_stored": flat(st.stored(sm.vec3(i["radiance"]))),
        "temporal_ycocg": flat(st.ycocg(sm.vec3(i["radiance"]))),
        "temporal_rgb": flat(st.rgb(history)),
        "temporal_place": flat(st.place(frame, sm.Vec(*i["ndc"]), one(i, "depth"))),
        "temporal_clip": flat(st.clip(history, sm.vec3(i["mean"]), sm.vec3(i["reach"]))),
        "temporal_frames": flat(st.frames(one(i, "spanned"), one(i, "moved"), 1.0, sm.rmax(frame.frames, 1.0))),
        "temporal_history": flat(st.history(picture, sm.Vec(*i["at"]), size, frame.exposure)),
        "temporal_resolve": flat(st.resolve(picture, texel, size, size, frame)),
        "temporal_motion": flat(st.motion(sm.Vec(*i["now"]), sm.Vec(*i["before"]), frame.jitter)),
        "temporal_drawn": flat(st.drawn(one(i, "depth"), one(i, "slope"), one(i, "drawn"))),
        "temporal_nearest.x": [float(nearest[0])], "temporal_nearest.y": [float(nearest[1])],
        "temporal_sample_place": flat(st.sample_place(target[0] & 3, picture.samples)),
        "temporal_pixel.first": flat(samples[0]), "temporal_pixel.last": flat(samples[3]),
        "temporal_pixel.apart": flat(apart),
        "temporal_reading": flat(st.reading(picture, target, larger, size, nearest, frame)),
        "temporal_resolve.larger": flat(st.resolve(picture, target, larger, size, frame)),
    }


def turned(degrees: float, shift: tuple[float, float], depth_shift: float) -> Values:
    """A reprojection that turns and shifts the picture, by the depth as well, with a perspective of its own."""
    c, s = math.cos(math.radians(degrees)), math.sin(math.radians(degrees))
    return {"to_last_x": [c, -s, depth_shift, shift[0]], "to_last_y": [s, c, -0.5 * depth_shift, shift[1]],
            "to_last_w": [0.01, -0.02, 0.3 * depth_shift, 1.0]}


def seeded_motions() -> list[tuple[str, Values]]:
    rows: list[tuple[str, Values]] = []
    draw = Draw(97)
    for index in range(6):
        size = [draw.whole(6, 40), draw.whole(6, 40)]
        texel = [draw.whole(1, size[0] - 1), draw.whole(1, size[1] - 1)]
        edge = min(max(texel[0] + draw.whole(-1, 3), 1), size[0] - 1)
        rows.append((f"seeded motion {index}", {
            **turned(draw.num(-6.0, 6.0), (draw.num(-0.1, 0.1), draw.num(-0.1, 0.1)), draw.num(-1.0, 1.0)),
            "radiance": draw.nums(0.0, 4.0), "shown": draw.nums(0.0, 0.8), "history": draw.nums(-0.3, 0.9),
            "mean": draw.nums(-0.2, 0.6), "reach": draw.nums(0.01, 0.3), "moved": [draw.num(0.0, 0.12)],
            "ndc": draw.nums(-0.9, 0.9, 2), "depth": [draw.num(0.001, 0.5)],
            "at": [draw.num(0.5, size[0] - 0.5), draw.num(0.5, size[1] - 0.5)], "jitter": draw.nums(-0.05, 0.05, 2),
            "frames": [draw.num(4.0, 33.0)], "exposure": [draw.num(0.2, 3.0)], "texel": [*texel], "size": [*size],
            "near_shade": draw.nums(0.1, 2.0), "far_shade": draw.nums(0.1, 2.0),
            "depths": [draw.num(0.05, 0.3), draw.num(0.001, 0.04)], "edge": [edge],
            "was": [min(max(edge + draw.whole(-1, 2), 1), size[0] - 1)], "spanned": [draw.num(1.0, 20.0)],
            "moves": [index % 2], "motion_near": draw.nums(-0.2, 0.2, 2),
            "now": [*draw.nums(-1.0, 1.0), draw.num(0.5, 4.0)], "before": [*draw.nums(-1.0, 1.0), draw.num(0.5, 4.0)],
            "slope": [draw.num(0.0, 0.01)], "drawn": [draw.num(0.001, 0.5)],
            "larger": [size[0] + draw.whole(1, 40), size[1] + draw.whole(1, 40)],
            "target": [draw.whole(1, size[0]), draw.whole(1, size[1])], "samples": [4 if index % 3 == 1 else 1]}))
    return rows


def temporal_cases() -> list[tuple[str, Values]]:
    base: Values = {
        "radiance": [0.8, 0.5, 0.2], "shown": [0.4, 0.3, 0.1], "history": [0.42, 0.05, -0.03], "mean": [0.4, 0.04, -0.02],
        "reach": [0.05, 0.02, 0.02], "moved": [0.0], "ndc": [0.25, -0.4], "depth": [0.02], "at": [7.8, 5.3],
        "to_last_x": [1.0, 0.0, 0.0, 0.0], "to_last_y": [0.0, 1.0, 0.0, 0.0], "to_last_w": [0.0, 0.0, 0.0, 1.0],
        "jitter": [0.01, -0.02], "sky_depth": [-0.0002], "frames": [10.0], "held": [0], "exposure": [1.0],
        "texel": [7, 5], "size": [16, 12], "near_shade": [0.9, 0.6, 0.3], "far_shade": [0.2, 0.3, 0.6],
        "depths": [0.05, 0.01], "edge": [8], "was": [8], "spanned": [6.0],
        "moves": [0], "motion_near": [-0.125, 0.0], "now": [0.4, -0.2, 0.05, 2.0], "before": [0.1, -0.3, 0.05, 2.2],
        "slope": [0.001], "drawn": [0.0205], "larger": [32, 24], "target": [15, 11],
        "samples": [1]}
    rows: list[tuple[str, Values]] = [
        ("nothing moved, and the edge is held to this frame's shades", {}),
        ("a held picture takes its mean as it is", {"held": [1], "frames": [64.0], "was": [5]}),
        ("a held mean that is full", {"held": [1], "frames": [64.0], "spanned": [64.0]}),
        ("no history", {"frames": [0.0]}),
        ("a picture that moved half a pixel along the rows", {"to_last_x": [1.0, 0.0, 0.0, 0.0625], "at": [7.5, 5.5]}),
        ("one that moved across them", {"to_last_y": [0.0, 1.0, 0.0, -0.11], "at": [2.0, 9.1]}),
        ("a turned picture", turned(4.0, (0.03, -0.05), 0.0)),
        ("a near surface moves more than what lies behind it", {**turned(0.0, (0.0, 0.0), 2.5), "depth": [0.05]}),
        ("the sky moves with the turn alone", {
            **turned(3.0, (0.04, 0.0), 40.0), "depth": [0.0], "depths": [0.0, 0.0], "edge": [3]}),
        ("an edge takes the near side's motion", {**turned(0.0, (0.0, 0.0), 2.5), "depths": [0.01, 0.05], "edge": [7]}),
        ("behind the last camera", {"to_last_w": [0.0, 0.0, 0.0, -1.0]}),
        ("off the last picture", {"to_last_x": [1.0, 0.0, 0.0, 1.3], "ndc": [-0.6, 0.2]}),
        ("a surface the last picture did not show starts afresh", {
            "was": [2], "near_shade": [0.05, 0.05, 0.06], "far_shade": [0.7, 0.75, 0.9], "edge": [14],
            "history": [0.9, 0.3, -0.2], "moved": [0.4]}),
        ("a history a little out of reach loses some of its frames", {
            "near_shade": [0.5, 0.5, 0.5], "far_shade": [0.56, 0.55, 0.52], "edge": [14], "was": [4], "moved": [0.04],
            "history": [0.42, 0.081, -0.03]}),
        ("a bright sky beside a dark wall", {
            "far_shade": [30.0, 40.0, 60.0], "near_shade": [0.02, 0.02, 0.02], "radiance": [400.0, 300.0, 200.0],
            "exposure": [0.25], "to_last_x": [1.0, 0.0, 0.0, 0.05]}),
        ("a dark picture under a long exposure", {
            "far_shade": [0.002, 0.003, 0.004], "near_shade": [0.012, 0.01, 0.008], "exposure": [32.0], "was": [7],
            "radiance": [0.004, 0.002, 0.001]}),
        ("no radiance shows as white", {"shown": [1.0, 1.0, 1.0], "exposure": [2.0]}),
        ("the picture's first texel", {"texel": [0, 0], "at": [0.5, 0.5], "to_last_x": [1.0, 0.0, 0.0, 0.02]}),
        ("its last texel", {"texel": [15, 11], "at": [15.5, 11.5], "to_last_y": [0.0, 1.0, 0.0, 0.03], "edge": [15]}),
        ("a texel's corner weighs every tap", {"at": [8.0, 6.0]}),
        ("a nearly full mean", {"spanned": [9.5], "to_last_x": [1.0, 0.0, 0.0, 0.01]}),
        ("a still view's longer mean", {"frames": [32.0], "spanned": [31.5]}),
        ("a surface that moved on its own", {"moves": [1], "was": [7], "drawn": [0.0215]}),
        ("a moved surface takes what lies beside its edge along", {"moves": [1], "was": [7], "texel": [8, 5]}),
        ("nothing that moved is near", {"moves": [1], "texel": [12, 5], "to_last_x": [1.0, 0.0, 0.0, 0.0625]}),
        ("a still surface before one that moved", {
            "moves": [1], "depths": [0.01, 0.05], "to_last_x": [1.0, 0.0, 0.0, 0.0625], "drawn": [0.05]}),
        ("a rim as near as what moved", {"moves": [1], "depths": [0.049, 0.05], "texel": [8, 5], "was": [7]}),
        ("a surface moved off the picture", {
            "moves": [1], "motion_near": [-4.0, 0.0], "before": [0.1, 0.2, 0.0, -0.5]}),
        ("a pixel of a picture four times as wide lies between two samples", {
            "larger": [64, 48], "target": [31, 21], "jitter": [-0.05, 0.06]}),
        ("a larger picture reads four samples a pixel", {"samples": [4], "jitter": [0.03, 0.02]}),
        ("each at its place, across the edge", {"samples": [4], "target": [16, 10], "jitter": [-0.02, 0.05]}),
        ("four samples a pixel of a picture four times as wide", {
            "samples": [4], "larger": [64, 48], "target": [29, 22]}),
        ("a held larger picture", {"held": [1], "frames": [64.0], "larger": [24, 18], "target": [11, 8]}),
        ("a larger picture without a history", {"frames": [0.0], "larger": [20, 16], "target": [10, 7]}),
        ("a larger picture's first pixel", {"target": [0, 0], "jitter": [0.055, 0.07]}),
        ("a larger picture's last pixel", {"target": [31, 23], "edge": [15], "jitter": [-0.055, -0.07]}),
        ("a larger picture that moved off", {"to_last_x": [1.0, 0.0, 0.0, 1.3], "target": [30, 11]}),
        ("a moved surface in a larger picture", {"moves": [1], "was": [7], "target": [16, 10]}),
        ("a surface that crossed the whole picture", {"before": [9.0, -30.0, 0.05, 1.0]}),
    ]
    return merged(base, rows + seeded_motions())


MODULES = [
    Module("temporal", ports("radiance:3 shown:3 history:3 mean:3 reach:3 moved ndc:2 depth at:2 to_last_x:4 to_last_y:4 "
                             "to_last_w:4 jitter:2 sky_depth frames held/u32 exposure texel:2/i32 size:2/i32 near_shade:3 "
                             "far_shade:3 depths:2 edge/i32 was/i32 spanned moves/u32 motion_near:2 now:4 before:4 slope drawn "
                             "larger:2/i32 target:2/i32 samples/i32"), [
        out("temporal_shown", 3, SMOOTH), out("temporal_radiance", 3, CHAINED), out("temporal_stored", 3, SMOOTH),
        out("temporal_ycocg", 3, SMOOTH), out("temporal_rgb", 3, SMOOTH), out("temporal_place", 2, CHAINED),
        out("temporal_clip", 3, CHAINED), out("temporal_frames", 1, CHAINED), out("temporal_history", 4, (2e-4, 2e-4)),
        out("temporal_resolve", 4, (2e-4, 1e-3)), out("temporal_motion", 2, CHAINED), out("temporal_drawn", 1),
        out("temporal_nearest.x", 1), out("temporal_nearest.y", 1), out("temporal_sample_place", 2, SMOOTH),
        out("temporal_pixel.first", 3, SMOOTH), out("temporal_pixel.last", 3, SMOOTH), out("temporal_pixel.apart", 1),
        out("temporal_reading", 4, (2e-4, 2e-4)),
        out("temporal_resolve.larger", 4, (2e-4, 1e-3)),
    ], evaluate_temporal, temporal_cases(), {
        "no radiance shows so", "a shown radiance", "the sky", "a surface", "behind the last camera",
        "a history out of reach", "a history within reach", "a refused history", "all its frames", "some of its frames",
        "no history", "a held picture", "off the last picture",
        "a surface behind the last camera", "a surface that moved", "a hidden surface", "a drawn surface",
        "nothing moved around the pixel", "a surface before the moved one", "a moved surface carries the pixel",
        "a scene smaller than the picture", "no sample near the pixel", "a sample near the pixel",
        "a pixel read in its middle", "a pixel of four samples"}),
]
