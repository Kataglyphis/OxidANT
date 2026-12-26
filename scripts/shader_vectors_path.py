"""path_integrator's cases and evaluation for generate-shader-vectors.py, over path_integrator_test.slang's FloorScene."""
from dataclasses import replace

import shader_model as sm
import shader_model_estimator as se
import shader_model_fog as sf
import shader_model_layers as la
import shader_model_path as sp
import shader_model_ray_cone as rc
import shader_model_sky_table as st
import shader_model_transmission as tr
from shader_vector_format import (
    CHAINED,
    SMOOTH,
    Draw,
    Module,
    Values,
    drawn_by,
    flat,
    merged,
    one,
    out,
    ports,
    unit,
    word,
)


def panes_of(i: Values, dielectric: sm.Vec, film: sm.Vec) -> sp.Panes:
    tint, up = sm.Vec(*i["pane"]), sm.Vec(0.0, 1.0, 0.0)
    surface = sp.TracedSurface(sm.Vec(0.0, 0.0, 0.0), up, up, tint.xyz, sm.Vec(0.0, 0.0, 0.0), sm.Real(0.0), tint.w, dielectric,
                               False, replace(la.no_layers(), film=film), sm.Real(0.0))
    return sp.Panes(word(i, "panes"), surface, sm.Vec(*i["pane_glass"]), sm.Vec(*i["pane_absorption"]))


def scene_of(i: Values) -> sp.FloorScene:
    layers = la.material_layers(sm.Vec(*i["lobes"]), sm.Vec(*i["sheen"]), sm.vec3(i["vertex_normal"]), sm.Vec(*i["tangent"]))
    glass = tr.lay_glass(sm.Vec(*i["glass"]), sm.Vec(*i["absorption"]), one(i, "roughness"), front_face=True)
    floor = sp.TracedSurface(sm.Vec(0.0, 0.0, 0.0), sm.Vec(0.0, 1.0, 0.0), sm.vec3(i["normal"]), sm.vec3(i["albedo"]),
                             sm.vec3(i["emissive"]), one(i, "metallic"), one(i, "roughness"), sm.Vec(*i["dielectric"]),
                             word(i, "unlit") != 0, replace(layers, glass=glass, film=sm.Vec(*i["film"][:3])), sm.Real(0.0))
    light = sp.unpack_punctual_light(*(sm.Vec(*i[f"light_{row}"]) for row in "abcd"))
    air, sky = sm.Vec(*i["fog_air"]), sm.Vec(*i["fog_sky"])
    # The path tracer reads no volume, so nothing of the picture's corners.
    aside = sm.Vec(0.0, 0.0, 0.0, 0.0)
    fog = sf.Fog(air.x, air.y, air.z, air.w, sky.xyz, sky.w, sm.vec3(i["origin"]), sm.Real(1.0), sm.vec3(i["direction"]),
                 aside, aside, aside, sm.vec3(i["sun_l"]), sm.vec3(i["sun_rad"]),
                 *(sm.vec3(i[f"far_{part}"]) for part in sf.FAR_AIR))
    return sp.FloorScene(floor, sm.vec3(i["sun_l"]), sm.vec3(i["sun_rad"]), light, word(i, "lights"),
                         sm.Vec(*i["furnace"]), one(i, "sun_t"), one(i, "sun_tan"), fog,
                         st.stepped_table(word(i, "sky_edge"), one(i, "sky_yaw")), sm.vec3(i["lamp"]),
                         panes_of(i, floor.dielectric, floor.layers.film))


def evaluate_emitters(i: Values, scene: sp.FloorScene, s: sp.TracedSurface, arrived: sp.Segment,
                      rng: se.PathRng) -> dict[str, list[float]]:
    """What the surface asks the lamp for, and what a ray straight up from it finds."""
    lamp, lamp_rng = sp.emitter_light_sample(scene, s, arrived, rng)
    up = sp.Segment(s.position, sm.Real(0.0), sm.Vec(0.0, 1.0, 0.0), sm.Real(sp.TRACE_TMAX), arrived.cone)
    _, above = scene.closest(up)
    return {
        "emitter_light_sample.radiance": flat(lamp.radiance),
        "emitter_light_sample.l": flat(lamp.l),
        "emitter_light_sample.distance": flat(lamp.distance),
        "emitter_light_sample.dimension": [lamp_rng.dimension],
        "emission_share.density": flat(above.emitter_density),
        "emission_share": flat(sp.emission_share(above, up.origin, up.direction, 0, one(i, "bounce_pdf"))),
        "emission_share.bounce": flat(sp.emission_share(above, up.origin, up.direction, 1, one(i, "bounce_pdf"))),
    }


def evaluate_shadows(scene: sp.FloorScene, s: sp.TracedSurface, medium: sm.Vec, near: sp.LightSample,
                     sun: sp.LightSample) -> dict[str, list[float]]:
    """What the panes and the bodies leave of the lights."""
    choices = (sp.PASSES_CLEAR_PANES, sp.PASSES_CLEAR_GLASS, sp.PASSES_ALL_GLASS)
    up = sp.Segment(sm.Vec(0.0, 0.0, 0.0), sm.Real(0.0), scene.sun_l, sm.Real(sp.TRACE_TMAX), sp.NO_CONE)
    pane = scene.panes.hit(up)
    share = sp.straight_share(pane, scene.sun_l) if pane else sm.Vec(0.0, 0.0, 0.0)
    passes = [pane is not None and sp.passes_glass(pane.layers.glass, choice) for choice in choices]
    return {
        "light_left": flat(sp.light_left(scene, s, near, medium)),
        "light_left.sun": flat(sp.light_left(scene, s, sun, medium)),
        "light_left.shared": flat(sp.light_left(scene, s, replace(sun, glass=sp.PASSES_CLEAR_PANES), medium)),
        "light_left.straight": flat(sp.light_left(scene, s, replace(sun, glass=sp.PASSES_ALL_GLASS), medium)),
        "straight_share": flat(share),
        "passes_glass": [sum(int(passed) << bit for bit, passed in enumerate(passes))],
        "shadowed": flat(sp.shadowed(scene, s, sun, medium)),
        "shadowed.punctual": flat(sp.shadowed(scene, s, near, medium)),
    }


def evaluate_path_integrator(i: Values) -> dict[str, list[float]]:
    scene = scene_of(i)
    s = replace(scene.floor, position=sm.vec3(i["position"]))
    v = sm.vec3(i["v"])
    camera = sp.Segment(sm.vec3(i["origin"]), sm.Real(0.0), sm.vec3(i["direction"]), one(i, "tmax"),
                        rc.Cone(sm.Real(0.25), sm.Real(0.125)))
    arrived = replace(camera, direction=-v)
    rng = se.PathRng(*(int(w) for w in i["rng"]))
    sun = sp.sun_sample(s, v, scene.sun_l, scene.sun_rad)
    punctual = sp.punctual_sample(s, v, scene.light)
    drawn, drawn_rng = sp.drawn_sun_direction(scene, rng)
    picked, picked_rng = sp.picked_punctual_sample(scene, s, v, rng)
    clear, ones = sp.no_path_fog(), sm.Vec(1.0, 1.0, 1.0)
    misty, fog_rng = sp.path_fog(scene, sm.normalize(s.position - camera.origin), s.position, rng)
    before_sky, _ = sp.path_fog(scene, camera.direction, None, rng)
    medium = sm.vec3(i["absorption"][:3])
    bounces = word(i, "max_bounces")
    lit, event_rng = sp.next_event(scene, s, arrived, ones, medium, clear, rng, bounces)
    both, _ = sp.next_event(scene, s, arrived, sm.Vec(0.5, 0.25, 0.125), medium, misty, rng, bounces)
    fog_only, fog_only_rng = sp.next_event(scene, None, arrived, ones, medium, misty, rng, bounces)
    sky, sky_rng = sp.sky_light_sample(scene, s, v, rng)
    last, last_rng = sp.next_event(scene, s, arrived, ones, medium, clear, rng, 0)
    white = sp.furnace_surface(scene, s)
    radiance, path_rng, depth_hit, depth_position, reflects = sp.trace_path(
        scene, camera, bounces, rng, word(i, "probe") != 0)
    return {
        "no_surface": [0.0, 0.0, 0.0, 0.0],
        "hit_reflectance": flat(sp.hit_reflectance(s, v)),
        "ray_start": flat(sp.ray_start(s, camera.direction)),
        "unlit_sample": [0.0, 0.0, 0.0, 0.0],
        "unlit_sample.l": [0.0, 1.0, 0.0],
        "sun_sample.radiance": flat(sun.radiance),
        "sun_sample.l": flat(sun.l),
        "sun_sample.distance": flat(sun.distance),
        "sun_light_sample.radiance": flat(sp.sun_light_sample(scene, s, v, scene.sun_l).radiance),
        "drawn_sun_direction": flat(drawn),
        "drawn_sun_direction.dimension": [drawn_rng.dimension],
        "punctual_sample.radiance": flat(punctual.radiance),
        "punctual_sample.l": flat(punctual.l),
        "punctual_sample.distance": flat(punctual.distance),
        "picked_punctual_sample.radiance": flat(picked.radiance),
        "picked_punctual_sample.dimension": [picked_rng.dimension],
        "no_path_fog.left": [1.0, 1.0, 1.0],
        "no_path_fog": [0.0, 0.0, 0.0],
        "path_fog.left": flat(misty.left),
        "path_fog": flat(misty.sky),
        "path_fog.position": flat(misty.position),
        "path_fog.sun": flat(misty.sun.radiance),
        "path_fog.sun_l": flat(misty.sun.l),
        "path_fog.dimension": [fog_rng.dimension],
        "path_fog.left_of_sky": flat(before_sky.left),
        "path_fog.before_sky": flat(before_sky.sky),
        "next_event": flat(lit),
        "next_event.dimension": [event_rng.dimension],
        "next_event.in_fog": flat(both),
        "next_event.fog_alone": flat(fog_only),
        "next_event.fog_alone_dimension": [fog_only_rng.dimension],
        "next_event.last": flat(last),
        "next_event.last_dimension": [last_rng.dimension],
        "sky_light_sample.radiance": flat(sky.radiance),
        "sky_light_sample.l": flat(sky.l),
        "sky_light_sample.distance": flat(sky.distance),
        "sky_light_sample.dimension": [sky_rng.dimension],
        "facing_normal": flat(sp.facing_normal(s, v)),
        "emission_towards": flat(sp.emission_towards(scene.floor, v)),
        **evaluate_emitters(i, scene, s, arrived, rng),
        **evaluate_shadows(scene, s, medium, punctual, sun),
        "furnace_surface": flat(white.albedo.x, white.emissive.x, white.metallic, white.roughness),
        "furnace_surface.unlit": [float(white.unlit)],
        "furnace_surface.layers": flat(la.has_layers(white.layers)),
        "path_miss": flat(sp.path_miss(scene, camera.origin, camera.direction, 0, one(i, "bounce_pdf"))),
        "path_miss.bounce": flat(sp.path_miss(scene, camera.origin, camera.direction, 1, one(i, "bounce_pdf"))),
        "no_depth": [0],
        "trace_path": flat(radiance),
        "trace_path.dimension": [path_rng.dimension],
        "trace_path.depth_hit": [int(depth_hit)],
        "trace_path.depth_position": flat(depth_position),
        "trace_path.reflects": flat(reflects),
    }


SMOOTHEST = sm.val(sm.MIN_ROUGHNESS)
FOG: Values = {"fog_air": [0.2, 0.75, 0.5, 0.0], "fog_sky": [0.4, 0.5, 0.7, 0.6]}
COAT: Values = {"lobes": [1.0, 0.4, 0.0, 0.0]}
WOVEN: Values = {"sheen": [0.9, 0.7, 0.5, 0.5]}
PANE: Values = {"metallic": [0.0], "glass": [1.0, 1.5, 0.0, 0.0]}
BUBBLE: Values = {"metallic": [0.3], "film": [0.75, 1.6, 420.0, 0.0]}
BRUSHED: Values = {"metallic": [1.0], "lobes": [0.0, 0.4, 0.8, 0.6]}


def sky_table_rows() -> list[tuple[str, Values]]:
    # Eight cells a side: steps between neighbours, and room between a drawn place and its cell's border.
    table: Values = {"sky_edge": [8], "sky_yaw": [0.4]}
    rows: list[tuple[str, Values]] = [
        ("a sky table: the floor asks it for a direction, and the bounce that misses shares the sky with it", table),
        ("a sky table and one segment: no bounce, so none of the sky", {**table, "max_bounces": [1]}),
        ("a sky table over a smooth metal", {**table, "metallic": [1.0], "roughness": [0.2], "rng": [12345, 6, 0]}),
        ("a sky table and three lights", {**table, "lights": [3], "sun_tan": [0.05], "rng": [12345, 7, 0]}),
        ("a camera ray that misses sees the sky whole, table or not", {**table, "direction": unit(0.2, 0.6, -0.7)}),
        ("a furnace asks no sky table", {**table, "furnace": [1.0, 0.0, 0.5, 1.0]}),
        ("a sky table under fog", {**table, **FOG, "rng": [99, 4, 0]}),
    ]
    for name, layers in (("a coated", COAT), ("a woven", WOVEN), ("a brushed", BRUSHED), ("a filmed", BUBBLE)):
        rows += [(f"a sky table over {name} floor, {index}", {**table, **layers, "rng": [977, index, 0]}) for index in range(3)]
    rows += [(f"another direction from the sky table, {index}", {**table, "rng": [4242, index, 0]}) for index in range(4)]
    return rows


def lamp_rows() -> list[tuple[str, Values]]:
    lamp: Values = {"lamp": [6.0, 4.0, 2.0]}
    rows: list[tuple[str, Values]] = [
        ("a lamp over the floor: it asks the lamp for light, and the bounce that meets it shares it", lamp),
        ("a lamp and one segment: no bounce, so none of its light", {**lamp, "max_bounces": [1]}),
        ("a lamp and two segments", {**lamp, "max_bounces": [2]}),
        ("a camera ray sees the lamp whole", {**lamp, "origin": [0.4, 0.5, 0.1], "direction": unit(0.1, 0.9, -0.2)}),
        ("a lamp over a smooth metal", {**lamp, "metallic": [1.0], "roughness": [0.2], "rng": [12345, 6, 0]}),
        ("a lamp, a sky table and three lights", {**lamp, "sky_edge": [8], "lights": [3], "sun_tan": [0.05], "rng": [12345, 7, 0]}),
        ("a furnace asks no lamp", {**lamp, "furnace": [1.0, 0.0, 0.5, 1.0]}),
        ("a lamp under a coat keeps some of its light", {**lamp, **COAT}),
        ("a lamp behind the shaded floor", {**lamp, "position": [0.2, 4.0, -0.4]}),
        ("a lamp seen by a floor whose normal turns away", {**lamp, "normal": unit(0.0, 0.1, -1.0)}),
    ]
    for name, layers in (("a coated", COAT), ("a woven", WOVEN), ("a brushed", BRUSHED)):
        rows += [(f"a lamp over {name} floor, {index}", {**lamp, **layers, "rng": [977, index, 0]}) for index in range(3)]
    rows += [(f"another point of the lamp, {index}", {**lamp, "rng": [4242, index, 0]}) for index in range(6)]
    return rows


def glass_rows() -> list[tuple[str, Values]]:
    return [
        *drawn_by("a frosted pane of a floor", PANE, range(3, 6)),
        *drawn_by("a clear pane shows the sky the camera sees", {**PANE, "roughness": [0.0]}, range(2)),
        ("a depth probe looks through a pane", {**PANE, "probe": [1]}),
        ("a light under a frosted pane", {**PANE, "light_a": [0.3, -2.0, -0.8, 1.0]}),
        *drawn_by("a lamp over a frosted pane", {**PANE, "lamp": [3.0, 2.0, 1.0]}, range(3, 6)),
        ("a light inside a body", {**PANE, "glass": [1.0, 1.5, 0.5, 0.0], "absorption": [0.2, 0.5, 1.5, 0.0], "light_a": [0.3, -2.0, -0.8, 1.0]}),
    ]


def pane_rows() -> list[tuple[str, Values]]:
    """Glass between the floor and its lights: the case's panes stand under the camera and under the lamp."""
    one_pane: Values = {"panes": [1], "metallic": [0.0], "max_bounces": [6]}
    body: Values = {**one_pane, "panes": [2], "pane_glass": [1.0, 1.5, 0.25, 0.0], "pane_absorption": [1.5, 4.0, 9.0, 0.0]}
    inside: Values = {"light_a": [0.25, 0.53, -0.4, 1.0]}
    lamp: Values = {"lamp": [6.0, 4.0, 2.0]}
    return [
        ("a clear pane tints the sun and the light", one_pane),
        ("two panes multiply", {**one_pane, "panes": [2]}),
        ("eight panes pass", {**one_pane, "panes": [8], "pane": [0.9, 0.8, 0.7, SMOOTHEST]}),
        ("nine panes cast a whole shadow", {**one_pane, "panes": [9], "pane": [0.9, 0.8, 0.7, SMOOTHEST]}),
        ("a frosted pane passes the ray tracer's light alone", {**one_pane, "pane": [0.9, 0.5, 0.2, 0.4]}),
        ("half of the light goes through a pane", {**one_pane, "pane_glass": [0.5, 1.5, 0.0, 0.0]}),
        ("a filmed pane tints by its film", {**one_pane, "film": BUBBLE["film"]}),
        ("a wall behind a pane", {**one_pane, "sun_l": unit(0.8, 0.5, 0.2)}),
        ("a body absorbs over the way inside, and no draw passes it", body),
        ("a flat sun passes a body, where the bent light would too", {**body, "sun_l": unit(0.4, 0.3, 0.85)}),
        ("a light inside a body: up to it alone", {**body, **inside}),
        # One segment: past it total reflection draws the smoothest mirror, whose lobe an f32 keeps to three digits.
        ("the floor inside a body whose skin lies over it", {**body, "panes": [1], "absorption": [0.2, 0.5, 1.5, 0.0], "max_bounces": [1]}),
        ("fog over a pane", {**one_pane, **FOG}),
        ("a depth probe looks through the panes", {**body, "probe": [1]}),
        *drawn_by("a sky table over a pane", {**one_pane, "sky_edge": [8]}, range(3, 7)),
        *drawn_by("a lamp over a pane", {**one_pane, **lamp}, range(3, 9)),
        *drawn_by("a lamp over two panes and too few bounces", {**one_pane, **lamp, "panes": [2], "max_bounces": [3]}, range(3, 6)),
        *drawn_by("a lamp over a body", {**body, **lamp}, range(3, 6)),
    ]


def path_integrator_cases() -> list[tuple[str, Values]]:
    base: Values = {
        "normal": [0.0, 1.0, 0.0], "albedo": [0.8, 0.6, 0.4], "emissive": [0.1, 0.0, 0.0], "metallic": [0.2], "roughness": [0.5],
        "dielectric": [0.04, 0.04, 0.04, 1.0], "unlit": [0],
        "sun_l": unit(0.3, 0.8, 0.5), "sun_rad": [5.0, 4.85, 4.6],
        "light_a": [1.0, 2.0, 0.5, 1.0], "light_b": [10.0, 8.0, 6.0, 0.0], "light_c": [0.0, -1.0, 0.0, 0.95],
        "light_d": [0.85, 0.0, 0.0, 0.0], "lights": [1], "furnace": [0.0, 0.0, 0.5, 0.0],
        "origin": [0.0, 1.5, 3.0], "direction": unit(0.1, -0.5, -0.8), "tmax": [100.0], "max_bounces": [4],
        "rng": [12345, 3, 0], "probe": [0], "position": [0.2, 0.0, -0.4], "v": unit(0.1, 0.7, 0.6), "sun_t": [1.0],
        "sun_tan": [0.0], "lobes": [0.0, 0.0, 0.0, 0.0], "sheen": [0.0, 0.0, 0.0, 0.5],
        "vertex_normal": [0.0, 1.0, 0.0], "tangent": [1.0, 0.0, 0.0, 1.0], "glass": [0.0, 1.5, 0.0, 0.0],
        "absorption": [0.0, 0.0, 0.0, 0.0], "film": [0.0, 1.3, 400.0, 0.0], "fog_air": [0.0, 0.0, 1.0, 0.0], "fog_sky": [0.0, 0.0, 0.0, 0.0],
        "sky_edge": [0], "sky_yaw": [0.0], "bounce_pdf": [0.3],
        "lamp": [0.0, 0.0, 0.0], "panes": [0], "pane": [0.9, 0.5, 0.2, SMOOTHEST], "pane_glass": [1.0, 1.5, 0.0, 0.0],
        "pane_absorption": [0.0, 0.0, 0.0, 0.0],
        **{f"far_{part}": [0.0, 0.0, 0.0] for part in sf.FAR_AIR},
    }
    far: Values = {"far_takes": [0.05, 0.1, 0.2], "far_molecules": [2.0, 3.0, 4.0], "far_haze": [1.5, 1.0, 0.4],
                   "far_glow": [0.05, 0.08, 0.1]}
    rows: list[tuple[str, Values]] = [
        ("a camera ray hits the floor, the sun and a point light light it, the bounce sees the sky", {}),
        ("a camera ray that misses sees the camera sky", {"direction": unit(0.2, 0.6, -0.7)}),
        ("the depth probe takes the first pass and finds the floor", {"probe": [1]}),
        ("the depth probe of a ray that misses", {"probe": [1], "direction": unit(0.2, 0.6, -0.7)}),
        ("the floor past tmax is a miss", {"tmax": [1.0]}),
        ("the white furnace: a uniform sky, no lights, a white dielectric", {"furnace": [1.0, 0.0, 0.5, 1.0]}),
        ("the white metal furnace clamps its roughness to the floor", {"furnace": [0.8, 1.0, 0.01, 1.0]}),
        ("an unlit floor ends the path at its albedo", {"unlit": [1]}),
        ("no punctual light draws no number", {"lights": [0]}),
        ("one of three punctual lights, over its share of their light", {"lights": [3]}),
        ("another of three, for another sample", {"lights": [3], "rng": [12345, 5, 0]}),
        ("forty lights: each candidate stands for a stretch of them", {"lights": [40]}),
        ("a spot light inside its cone", {"light_a": [0.3, 2.0, -0.3, 2.0]}),
        ("a spot light at its cone's edge", {"light_a": [1.0, 2.0, 0.5, 2.0]}),
        ("a directional punctual light", {"light_a": [0.0, 0.0, 0.0, 3.0], "light_c": [-0.3, -0.8, -0.5, 0.95]}),
        ("a point light inside its range", {"light_b": [10.0, 8.0, 6.0, 4.0]}),
        ("a point light out of its range", {"light_b": [10.0, 8.0, 6.0, 1.5]}),
        ("the wall blocks a light towards +x", {"light_a": [5.0, 1.0, 0.0, 1.0]}),
        ("a light below the floor is no light", {"light_a": [1.0, -2.0, 0.5, 1.0]}),
        ("the sun below the floor", {"sun_l": unit(0.3, -0.8, 0.5)}),
        ("the wall blocks the sun", {"sun_l": unit(0.8, 0.5, 0.2)}),
        ("one segment: the hit's own light and no bounce", {"max_bounces": [1]}),
        ("clouds pass half the sun, and only the sun", {"sun_t": [0.5]}),
        ("clouds pass half the sun along a whole path", {"sun_t": [0.5], "max_bounces": [1]}),
        ("an opaque cloud leaves the sun no light, so no shadow ray", {"sun_t": [0.0]}),
        ("a sun with a size lights from a random point of its disk", {"sun_tan": [0.05]}),
        ("a sun with a size draws its pair before the light's pick", {"sun_tan": [0.0046], "lights": [3], "rng": [77, 9, 1]}),
        ("a floor of a high index under a tint, at half its specular factor", {
            "metallic": [0.0], "roughness": [0.2], "dielectric": [0.02, 0.05, 0.09, 0.5]}),
        ("a coated floor", COAT),
        *drawn_by("a coated floor", COAT, range(4, 7)),
        ("a coated metal floor", {**COAT, "metallic": [1.0], "roughness": [0.4]}),
        *drawn_by("a woven floor", WOVEN, range(3, 7)),
        *drawn_by("a brushed floor", BRUSHED, range(3, 5)),
        *glass_rows(),
        ("a coated floor that glows", {**COAT, "emissive": [2.0, 1.0, 0.5]}),
        ("a sun only the coat faces", {**COAT, "normal": unit(0.1, 0.8, 0.7), "sun_l": unit(-0.2, 0.3, -0.9)}),
        ("the furnace's surface has no coat", {**COAT, "furnace": [1.0, 0.0, 0.5, 1.0]}),
        ("a smooth metal floor", {"metallic": [1.0], "roughness": [0.1]}),
        ("a shading normal tilted towards the view lights by itself", {"normal": unit(0.2, 0.9, 0.3)}),
        ("a shading normal tilted away from the view: the face normal shades", {"normal": unit(0.0, 0.1, -1.0)}),
        ("fog before the floor: it hides some of it, glows with the sky and the sun, and draws its point first", FOG),
        ("fog before the sky", {**FOG, "direction": unit(0.2, 0.6, -0.7)}),
        ("fog before an unlit floor", {**FOG, "unlit": [1]}),
        ("fog in the wall's shadow", {**FOG, "sun_l": unit(0.8, 0.5, 0.2)}),
        ("fog under half the sun, which has a size", {**FOG, "sun_t": [0.5], "sun_tan": [0.05], "rng": [99, 4, 0]}),
        ("a furnace has no fog", {**FOG, "furnace": [1.0, 0.0, 0.5, 1.0]}),
        ("a depth probe passes no fog", {**FOG, "probe": [1]}),
        ("far air before the floor draws no number", far),
        ("far air is in the sky already", {**far, "direction": unit(0.2, 0.6, -0.7)}),
        ("fog before the far air", {**FOG, **far}),
        ("a furnace has no far air", {**far, "furnace": [1.0, 0.0, 0.5, 1.0]}),
    ]
    rows += sky_table_rows() + lamp_rows() + pane_rows()
    draw = Draw(15)
    for index in range(3):
        rows.append((f"seeded stream {index}", {"rng": [int(draw.num(1.0, 4.0e9)), index, 0], "lights": [index + 1], "v": unit(*draw.nums(0.2, 1.0))}))
    return merged(base, rows)


MODULES = [
    Module("path_integrator", ports(
        "normal:3 albedo:3 emissive:3 metallic roughness dielectric:4 unlit/u32 sun_l:3 "
        "sun_rad:3 light_a:4 light_b:4 light_c:4 light_d:4 "
        "lights/u32 furnace:4 origin:3 direction:3 tmax max_bounces/u32 rng:3/u32 probe/u32 position:3 v:3 sun_t "
        "sun_tan lobes:4 sheen:4 vertex_normal:3 tangent:4 glass:4 absorption:4 film:4 fog_air:4 fog_sky:4 far_takes:3 far_molecules:3 far_haze:3 far_glow:3 "
        "sky_edge/u32 sky_yaw bounce_pdf lamp:3 panes/u32 pane:4 pane_glass:4 pane_absorption:4"), [
        out("no_surface", 4, CHAINED), out("hit_reflectance", 4, SMOOTH), out("ray_start", 3, SMOOTH),
        out("unlit_sample", 4, CHAINED), out("unlit_sample.l", 3, CHAINED),
        out("sun_sample.radiance", 3, CHAINED), out("sun_sample.l", 3, CHAINED), out("sun_sample.distance", 1, CHAINED),
        out("sun_light_sample.radiance", 3, CHAINED), out("drawn_sun_direction", 3, CHAINED),
        out("drawn_sun_direction.dimension", 1), out("punctual_sample.radiance", 3, CHAINED),
        out("punctual_sample.l", 3, CHAINED),
        out("punctual_sample.distance", 1, CHAINED), 
        out("light_left", 3, CHAINED), out("light_left.sun", 3, CHAINED), out("light_left.shared", 3, CHAINED),
        out("light_left.straight", 3, CHAINED), out("straight_share", 3, CHAINED), out("passes_glass", 1),
        out("shadowed", 3, CHAINED), out("shadowed.punctual", 3, CHAINED),
        out("picked_punctual_sample.radiance", 3, CHAINED), out("picked_punctual_sample.dimension", 1),
        out("no_path_fog.left", 3, CHAINED), out("no_path_fog", 3, CHAINED), out("path_fog.left", 3, CHAINED),
        out("path_fog", 3, CHAINED), out("path_fog.position", 3, (1e-4, 1e-3)),
        out("path_fog.sun", 3, CHAINED), out("path_fog.sun_l", 3, CHAINED), out("path_fog.dimension", 1),
        out("path_fog.left_of_sky", 3, CHAINED), out("path_fog.before_sky", 3, CHAINED),
        out("next_event", 3, CHAINED), out("next_event.dimension", 1), out("next_event.in_fog", 3, CHAINED),
        out("next_event.fog_alone", 3, CHAINED), out("next_event.fog_alone_dimension", 1),
        out("next_event.last", 3, CHAINED), out("next_event.last_dimension", 1),
        out("sky_light_sample.radiance", 3, CHAINED), out("sky_light_sample.l", 3, CHAINED),
        out("sky_light_sample.distance", 1, CHAINED), out("sky_light_sample.dimension", 1),
        out("facing_normal", 3, SMOOTH), out("emission_towards", 3, CHAINED), out("emitter_light_sample.radiance", 3, CHAINED),
        out("emitter_light_sample.l", 3, CHAINED), out("emitter_light_sample.distance", 1, CHAINED),
        out("emitter_light_sample.dimension", 1), out("emission_share.density", 1, CHAINED),
        out("emission_share", 1, CHAINED), out("emission_share.bounce", 1, CHAINED), out("furnace_surface", 4, CHAINED),
        out("furnace_surface.unlit", 1, CHAINED), out("furnace_surface.layers", 1), out("path_miss", 3, CHAINED), out("path_miss.bounce", 3, CHAINED),
        out("no_depth", 1), out("trace_path", 3, CHAINED), out("trace_path.dimension", 1), out("trace_path.depth_hit", 1),
        out("trace_path.depth_position", 3, CHAINED), out("trace_path.reflects", 3, CHAINED),
    ], evaluate_path_integrator, path_integrator_cases(), {
        "floor hit", "floor missed", "shadowed", "unshadowed", "no radiance, no shadow ray", "sun below the surface",
        "light unlit", "no punctual light", "a later light picked", "an earlier light kept",
        "one light stands for a stretch", "directional light", "ranged light", "spot light",
        "the furnace has no lights", "furnace sky", "camera sky", "bounce sky", "depth probed", "unlit surface",
        "the face normal shades", "a hard sun draws no number", "a point of the sun's disk", "fog before the sky",
        "fog before a surface", "far air before a surface", "no sky table", "the drawn sky lies below the surface",
        "the drawn sky lights the surface", "lamp hit", "the drawn emitter lies below the surface",
        "the drawn emitter lights the surface", "the emitter keeps the draw", "another emitter gets the draw", "the cell keeps the draw", "another cell gets the draw",
        "coat lobe", "base lobe", "cosine lobe", "sheen lobe", "a stretched base", "only the coat faces the light",
        "transmitted lobe", "looking through clear glass", "the depth behind glass", "into a body",
        "a film", "over a denser base", "through glass", "shadowed by glass", "straight through a pane"}),
]
