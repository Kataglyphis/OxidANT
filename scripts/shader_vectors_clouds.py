"""cloud_shadow's cases and evaluation for generate-shader-vectors.py, over cloud_shadow_test.slang's constant noise."""
import math

import shader_model as sm
import shader_model_clouds as sc
from shader_vector_format import (
    CHAINED,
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


def clouds_of(i: Values) -> sc.Clouds:
    return sc.Clouds(sm.vec3(i["radius"]), sm.vec3(i["offset"]), sm.Vec(*i["noise"]), one(i, "density"),
                     one(i, "coverage"), one(i, "pillowness"), one(i, "cirrus"), word(i, "march_steps"))


def evaluate_cloud_shadow(i: Values) -> dict[str, list[float]]:
    cloud = clouds_of(i)
    to_light, position = sm.vec3(i["to_light"]), sm.vec3(i["position"])
    ramp, broken, sky = sm.vec3(i["ramp"]), word(i, "broken"), sm.vec3(i["dir"])
    space = sc.cloud_shadow_space(cloud, to_light)
    texel = (word(i, "texel"), int(i["texel"][1]))
    at = sc.cloud_shadow_texel_position(space, position)
    return {
        "cloud_shadow_space.u": flat(space.u),
        "cloud_shadow_space.v": flat(space.v),
        "cloud_shadow_space.centre": flat(space.centre),
        "cloud_shadow_space.half_extent": flat(space.half_extent),
        "cloud_shadow_texel_position": flat(at),
        "cloud_shadow_bake": flat(sc.cloud_shadow_bake(cloud, to_light, texel)),
        "cloud_shadow_bilinear": [sc.cloud_shadow_bilinear(ramp, 0, at)],
        "cloud_sunward_depth": flat(sc.cloud_sunward_depth(cloud, to_light, position, ramp, broken)),
        "cloud_sun_transmittance": flat(sc.cloud_sun_transmittance(cloud, to_light, position, ramp, broken)),
        "cloud_sky_transmittance": flat(sc.cloud_sky_transmittance(cloud, to_light, position, ramp, broken, sky)),
        "cloud_corner_share": flat(sc.cloud_corner_share(
            sm.Vec(position.x - cloud.offset.x, position.z - cloud.offset.z), 1.0 + sc.abs_(position.y))),
        "cloud_ambient_transmittance": flat(
            sc.cloud_ambient_transmittance(cloud, to_light, position, ramp, broken, sky)),
    }


def cloud_shadow_cases() -> list[tuple[str, Values]]:
    base: Values = {
        "radius": [3.0, 1.0, 2.0], "offset": [1.0, 5.0, -2.0], "to_light": unit(0.3, 0.8, 0.5),
        "position": [-0.93, 0.0, -5.16], "texel": [251, 263], "noise": [0.9, 0.8, 0.7, 0.6], "density": [0.5],
        "coverage": [0.4], "pillowness": [0.5], "cirrus": [0.2], "march_steps": [8], "ramp": [0.3, 0.0011, 0.0023],
        "broken": [0], "dir": unit(0.25, 0.9, 0.35),
    }
    low = unit(1.0, 0.17, 0.0)
    low_entry = [1.0 - 9.5 * low[0] + 0.13, 5.0 - 9.5 * low[1] + 0.07, -2.0 + 0.11]
    ten_degrees = [math.cos(math.radians(10.0)), math.sin(math.radians(10.0)), 0.0]
    rows: list[tuple[str, Values]] = [
        ("ground in the box's shadow", {}),
        ("a point above the box sees the whole sun", {"position": [1.1, 8.2, -1.9]}),
        ("ground beside the shadow, its lookup clamped to the map", {"position": [20.7, 0.0, 19.3]}),
        ("a point inside the box takes the chord's share", {"position": [1.07, 5.07, -1.94]}),
        ("an overhead sun", {"to_light": [0.0, 1.0, 0.0], "radius": [3.0, 1.3, 1.2], "position": [0.24, 0.0, -1.16]}),
        ("a low sun across the box's long side", {"to_light": low, "position": low_entry}),
        ("the map's corner texel misses the box", {"texel": [0, 0]}),
        ("a NaN texel lights", {"broken": [0x7FC00000]}),
        ("an infinite texel lights", {"broken": [0x7F800000]}),
        ("a negative optical depth lights", {"ramp": [-5.0, 0.0011, 0.0023]}),
        ("a long chord stops at the bake's step cap", {"radius": [6.0, 0.2, 6.0], "to_light": unit(1.0, 0.1, 0.3)}),
        ("an empty box takes nothing of the sky", {"ramp": [0.0, 0.0, 0.0]}),
        ("a wall under the box loses the sky it faces", {"dir": unit(0.95, 0.03, 0.3)}),
        ("a wall facing away from a box beside it loses nothing", {
            "position": [-9.1, 0.3, -2.2], "dir": unit(-0.95, 0.03, 0.3)}),
        ("a wall facing a tall box beside it", {
            "radius": [8.0, 5.0, 3.0], "offset": [0.0, 0.0, -10.0], "position": [0.31, 0.17, 0.23],
            "dir": unit(0.05, 0.02, -1.0)}),
        ("a slope diagonally below the box's corner", {
            "position": [-4.3, 1.1, -6.2], "dir": unit(0.5, 0.7, 0.45)}),
        ("a ceiling under the box sees the ground", {"dir": unit(0.1, -1.0, 0.2)}),
        ("coverage above the noise leaves the box clear", {"coverage": [0.95]}),
        ("the default slab under a sun 10 degrees up", {
            "radius": [6300.0, 31.5, 6300.0], "offset": [-0.364, 367.0, -18.351], "to_light": ten_degrees,
            "position": [0.3, 0.0, 0.7], "density": [0.63], "coverage": [0.493], "pillowness": [0.966],
            "cirrus": [0.034]}),
    ]
    return merged(base, rows)


MODULES = [
    Module("cloud_shadow", ports(
        "radius:3 offset:3 to_light:3 position:3 texel:2/u32 noise:4 density coverage pillowness cirrus "
        "march_steps/i32 ramp:3 broken/u32 dir:3"), [
        out("cloud_shadow_space.u", 3, CHAINED), out("cloud_shadow_space.v", 3, CHAINED),
        out("cloud_shadow_space.centre", 2, CHAINED), out("cloud_shadow_space.half_extent", 2, CHAINED),
        out("cloud_shadow_texel_position", 2, (1e-3, 1e-4)), out("cloud_shadow_bake", 1, (1e-4, 1e-3)),
        out("cloud_shadow_bilinear", 1, CHAINED), out("cloud_sunward_depth", 1, CHAINED),
        out("cloud_sun_transmittance", 1, (1e-5, 1e-3)), out("cloud_sky_transmittance", 1, (1e-5, 1e-3)),
        out("cloud_corner_share", 1, CHAINED), out("cloud_ambient_transmittance", 1, (1e-5, 1e-3)),
    ], evaluate_cloud_shadow, cloud_shadow_cases(), {
        "box hit", "box missed", "overhead sun", "inside the box", "the texel's line misses the box",
        "the bake's step cap", "clamped to the map", "a broken or negative texel lights",
        "the sky beside the box", "behind the surface", "the sky from inside the box",
        "faces seen: 1", "faces seen: 2", "faces seen: 3"}),
]
