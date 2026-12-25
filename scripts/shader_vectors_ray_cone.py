"""ray_cone's cases and evaluation for generate-shader-vectors.py."""
import math

import shader_model as sm
import shader_model_ray_cone as rc
from shader_vector_format import (
    CHAINED,
    Draw,
    Module,
    Values,
    flat,
    merged,
    one,
    out,
    ports,
    unit,
)


def evaluate_ray_cone(i: Values) -> dict[str, list[float]]:
    ray, beside = (rc.Ray(sm.vec3(i[f"{name}_origin"]), sm.vec3(i[f"{name}_direction"]), one(i, f"{name}_length"))
                   for name in ("ray", "beside"))
    cone, t = rc.Cone(one(i, "width"), one(i, "spread")), one(i, "t")
    triangle = rc.Triangle(sm.vec3(i["edge1"]), sm.vec3(i["edge2"]), sm.Vec(*i["uv_edge1"]), sm.Vec(*i["uv_edge2"]))
    camera, bounced = rc.camera_cone(ray, beside, one(i, "share")), rc.bounced_cone(cone, t, one(i, "pdf"))
    across, along = rc.cone_footprint(cone, t, sm.vec3(i["direction"]), triangle)
    taps = rc.cone_taps(sm.Vec(*i["axis1"]), sm.Vec(*i["axis2"]), sm.Vec(*i["texels"]))
    return {
        "camera_cone.width": flat(camera.width),
        "camera_cone.spread": flat(camera.spread),
        "bounced_cone.width": flat(bounced.width),
        "bounced_cone.spread": flat(bounced.spread),
        "uv_step": flat(rc.uv_step(sm.vec3(i["step"]), triangle)),
        "cone_footprint.across": flat(across),
        "cone_footprint.along": flat(along),
        "cone_taps.first": flat(taps.first),
        "cone_taps.step": flat(taps.step),
        "cone_taps.level": flat(taps.level),
        "cone_taps.count": [taps.count],
    }


def ray_cone_cases() -> list[tuple[str, Values]]:
    base: Values = {
        "ray_origin": [0.0, 0.0, 0.0], "ray_direction": [0.0, 0.0, -1.0], "ray_length": [40.0],
        "beside_origin": [0.0, 0.002, 0.0], "beside_direction": unit(0.0, 0.01, -1.0), "beside_length": [40.002],
        "share": [1.0], "width": [0.02], "spread": [0.01], "t": [8.0], "pdf": [1.0 / math.pi],
        "direction": unit(0.3, -0.8, -0.5), "edge1": [2.0, 0.0, 0.0], "edge2": [0.0, 0.0, -2.0],
        "uv_edge1": [1.0, 0.0, 4.0, 0.0], "uv_edge2": [0.0, 1.0, 0.0, 4.0], "step": [0.5, 0.0, -0.25],
        "axis1": [0.01, 0.0], "axis2": [0.0, 0.04], "texels": [256.0, 256.0]}
    rows: list[tuple[str, Values]] = [
        ("a floor from above, the second UV set four times as dense", {}),
        ("a quarter of the pixel", {"share": [0.25], "pdf": [40.0]}),
        ("an orthographic camera's cone never widens", {
            "beside_origin": [0.0, 0.05, 0.0], "beside_direction": [0.0, 0.0, -1.0], "beside_length": [40.0]}),
        ("straight on, where the ellipse is a circle", {"direction": [0.0, -1.0, 0.0]}),
        ("almost along the floor", {"direction": unit(1.0, -0.004, 0.0)}),
        ("a mirror's bounce stays as narrow as it was", {"pdf": [1e6]}),
        ("a bounce of no density at all", {"pdf": [0.0]}),
        ("a triangle without an area", {"edge2": [4.0, 0.0, 0.0]}),
        ("a triangle one UV covers alone", {"uv_edge1": [0.0, 0.0, 0.0, 0.0], "uv_edge2": [0.0, 0.0, 0.0, 0.0]}),
        ("mirrored UVs", {"uv_edge1": [-1.0, 0.0, 0.0, 1.0], "uv_edge2": [0.0, 1.0, 1.0, 0.0]}),
        ("three quarters of a texel each way, one point of the finest level", {
            "axis1": [0.75 / 256.0, 0.0], "axis2": [0.0, 0.75 / 256.0]}),
        ("a texel's width, four of them long", {"axis1": [4.2 / 256.0, 0.0], "axis2": [0.0, 0.2 / 256.0]}),
        ("a circle of eight texels, one point of the third level", {
            "axis1": [0.0, 8.0 / 256.0], "axis2": [8.0 / 256.0, 0.0]}),
        ("a hundred times as long as wide", {"axis1": [0.2, 0.6], "axis2": [0.006, -0.002]}),
        ("a texture twice as wide as high", {
            "axis1": [0.02, 0.0], "axis2": [0.0, 0.03], "texels": [1024.0, 512.0]}),
        ("no footprint, as an alpha test has it", {"axis1": [0.0, 0.0], "axis2": [0.0, 0.0]}),
    ]
    draw = Draw(41)
    for index in range(6):
        edge1, edge2 = draw.nums(-2.0, 2.0), draw.nums(-2.0, 2.0)
        rows.append((f"seeded {index}", {
            "ray_origin": draw.nums(-3.0, 3.0), "ray_direction": draw.direction(), "ray_length": [draw.num(5.0, 30.0)],
            "beside_origin": draw.nums(-3.0, 3.0), "beside_direction": draw.direction(),
            "beside_length": [draw.num(5.0, 30.0)], "share": [draw.num(0.1, 1.0)], "width": [draw.num(0.0, 0.1)],
            "spread": [draw.num(0.0, 0.2)], "t": [draw.num(0.1, 20.0)], "pdf": [draw.num(0.05, 30.0)],
            "direction": draw.direction(), "edge1": edge1, "edge2": edge2, "uv_edge1": draw.nums(-1.0, 1.0, 4),
            "uv_edge2": draw.nums(-1.0, 1.0, 4), "step": draw.nums(-1.0, 1.0), "axis1": draw.nums(-0.1, 0.1, 2),
            "axis2": draw.nums(-0.02, 0.02, 2), "texels": [draw.num(16.0, 2048.0), draw.num(16.0, 2048.0)]}))
    return merged(base, rows)


MODULES = [
    Module("ray_cone", ports(
        "ray_origin:3 ray_direction:3 ray_length beside_origin:3 beside_direction:3 beside_length share width spread t "
        "pdf direction:3 edge1:3 edge2:3 uv_edge1:4 uv_edge2:4 step:3 axis1:2 axis2:2 texels:2"), [
        out("camera_cone.width", 1, CHAINED), out("camera_cone.spread", 1, CHAINED),
        out("bounced_cone.width", 1, CHAINED), out("bounced_cone.spread", 1, CHAINED),
        out("uv_step", 4, CHAINED), out("cone_footprint.across", 4, CHAINED), out("cone_footprint.along", 4, CHAINED),
        out("cone_taps.first", 2, CHAINED), out("cone_taps.step", 2, CHAINED), out("cone_taps.level", 1, CHAINED),
        out("cone_taps.count", 1),
    ], evaluate_ray_cone, ray_cone_cases(), {
        "no area", "straight on", "edge-on", "within a texel", "more than the most points"}),
]
