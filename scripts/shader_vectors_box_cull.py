"""box_cull's cases and evaluation for generate-shader-vectors.py."""
import shader_model as sm
import shader_model_box_cull as bc
from shader_vector_format import (
    SMOOTH,
    Draw,
    Module,
    Values,
    flat,
    merged,
    out,
    ports,
    unit,
    word,
)

# A camera at the origin looking down -z, two by one, near 0.1 and far 100, with the depth reversed and clip y down.
NEAR, FAR = 0.1, 100.0
CAMERA: Values = {
    "row0": [0.5, 0.0, 0.0, 0.0],
    "row1": [0.0, -1.0, 0.0, 0.0],
    "row2": [0.0, 0.0, NEAR / (FAR - NEAR), NEAR * FAR / (FAR - NEAR)],
    "row3": [0.0, 0.0, -1.0, 0.0],
}


def evaluate_box_cull(i: Values) -> dict[str, list[float]]:
    lo, hi = sm.vec3(i["lo"]), sm.vec3(i["hi"])
    depth, level = (word(i, "depth_width"), word(i, "depth_height")), word(i, "level")
    size = bc.hi_z_size(depth, level)
    texel = bc.hi_z_texel((word(i, "pixel_x"), word(i, "pixel_y")), depth, level)
    source = depth if level == 0 else bc.hi_z_size(depth, level - 1)
    footprint = bc.hi_z_footprint([sm.Vec(*i[f"row{k}"]) for k in range(4)], lo, hi, depth)
    return {
        "box_known": flat(bc.box_known(lo, hi)),
        "box_outside_plane": flat(bc.box_outside_plane(sm.Vec(*i["plane"]), lo, hi)),
        "hi_z_size": flat(*size),
        "hi_z_texel": flat(*texel),
        "hi_z_last_source": flat(*bc.hi_z_last_source(texel, size, source)),
        "hi_z_footprint.lo": flat(*footprint.lo),
        "hi_z_footprint.hi": flat(*footprint.hi),
        "hi_z_footprint.nearest": flat(footprint.nearest),
        "hi_z_footprint.bounded": flat(footprint.bounded),
        "hi_z_level": flat(bc.hi_z_level(footprint, word(i, "levels"))),
        "hi_z_hides": flat(bc.hi_z_hides(footprint, sm.Vec(*i["farthest"]))),
    }


def box_cull_cases() -> list[tuple[str, Values]]:
    base: Values = {
        **CAMERA, "lo": [-0.52, -0.31, -6.0], "hi": [0.47, 0.36, -5.0], "plane": [1.0, 0.0, 0.0, 2.0],
        "depth_width": [320], "depth_height": [180], "levels": [8], "pixel_x": [100], "pixel_y": [77], "level": [0],
        "farthest": [0.05, 0.05, 0.05, 0.05]}
    rows: list[tuple[str, Values]] = [
        ("a box behind a wall", {}),
        ("one of the four texels is farther than the box", {"farthest": [0.05, 0.05, 0.01, 0.05]}),
        ("the sky shows through the footprint", {"farthest": [0.05, 0.0, 0.05, 0.05]}),
        ("a box before the wall", {"farthest": [0.012, 0.012, 0.012, 0.012]}),
        ("an odd depth buffer's last pixel", {
            "depth_width": [321], "depth_height": [181], "pixel_x": [320], "pixel_y": [180]}),
        ("an odd level under an even depth buffer", {
            "depth_width": [38], "depth_height": [22], "levels": [5], "pixel_x": [37], "pixel_y": [21], "level": [1]}),
        ("a side of one texel on every level", {
            "depth_width": [300], "depth_height": [1], "levels": [8], "pixel_x": [299], "pixel_y": [0], "level": [3]}),
        ("the one texel of the last level", {"level": [7], "pixel_x": [319], "pixel_y": [179]}),
        ("a depth buffer of one pixel", {
            "depth_width": [1], "depth_height": [1], "levels": [1], "pixel_x": [0], "pixel_y": [0]}),
        ("a box round the camera hides behind nothing", {
            "lo": [-1.0, -1.0, -1.0], "hi": [1.0, 1.0, 1.0], "farthest": [2.0, 2.0, 2.0, 2.0]}),
        ("a box through the near plane is nearer than any depth", {
            "lo": [-0.2, -0.2, -4.0], "hi": [0.3, 0.3, -0.05], "farthest": [1.0, 1.0, 1.0, 1.0]}),
        ("an inverted box is unknown bounds", {
            "lo": [1.0, 1.0, -5.0], "hi": [-1.0, -1.0, -6.0], "farthest": [2.0, 2.0, 2.0, 2.0]}),
        ("a box that leaves the screen keeps its pixels on it", {"lo": [7.03, -9.1, -6.0], "hi": [30.0, -2.03, -5.0]}),
        ("a box over the whole screen", {"lo": [-90.0, -90.0, -30.0], "hi": [90.0, 90.0, -20.0]}),
        ("a box of a pixel's size", {"lo": [0.013, 0.017, -50.0], "hi": [0.02, 0.024, -49.99],
                                     "farthest": [0.003, 0.003, 0.003, 0.003]}),
        ("fewer levels than the footprint asks for", {"levels": [2]}),
        ("a box behind a plane", {"plane": [-1.0, 0.0, 0.0, -3.0]}),
        ("a box that touches a plane", {"plane": [0.0, 1.0, 0.0, -0.36], "hi": [0.47, 0.36, -5.0]}),
        ("a plane without a normal", {"plane": [0.0, 0.0, 0.0, -1.0]}),
    ]
    draw = Draw(1208)
    for index in range(10):
        centre = [draw.num(-6.0, 6.0), draw.num(-3.0, 3.0), draw.num(-40.0, -4.0)]
        half = draw.nums(0.05, 1.5)
        side = [draw.whole(17, 1921), draw.whole(17, 1081)]
        nearest = draw.num(0.4, 2.5) * NEAR / -centre[2]
        rows.append((f"seeded box {index}", {
            "lo": [c - h for c, h in zip(centre, half, strict=True)],
            "hi": [c + h for c, h in zip(centre, half, strict=True)],
            "plane": unit(*draw.nums(-1.0, 1.0)) + [draw.num(-4.0, 4.0)],
            "depth_width": [side[0]], "depth_height": [side[1]], "levels": [(max(side) // 2).bit_length()],
            "pixel_x": [draw.whole(0, side[0])], "pixel_y": [draw.whole(0, side[1])], "level": [draw.whole(0, 5)],
            "farthest": [nearest, nearest * 1.2, nearest * 1.1, nearest * 1.4]}))
    return merged(base, rows)


MODULES = [
    Module("box_cull", ports(
        "row0:4 row1:4 row2:4 row3:4 lo:3 hi:3 plane:4 depth_width/u32 depth_height/u32 levels/u32 pixel_x/u32 "
        "pixel_y/u32 level/u32 farthest:4"), [
        out("box_known", 1), out("box_outside_plane", 1), out("hi_z_size", 2), out("hi_z_texel", 2),
        out("hi_z_last_source", 2), out("hi_z_footprint.lo", 2), out("hi_z_footprint.hi", 2),
        out("hi_z_footprint.nearest", 1, SMOOTH), out("hi_z_footprint.bounded", 1), out("hi_z_level", 1),
        out("hi_z_hides", 1),
    ], evaluate_box_cull, box_cull_cases(), {
        "unknown bounds", "a plane without a normal", "outside a plane", "inside a plane", "an odd side's last texel",
        "a pixel past the last pair", "behind the camera", "the last level", "hidden",
        "no hiding what has no footprint"}),
]
