"""fog's cases and evaluation for generate-shader-vectors.py."""
import shader_model as sm
import shader_model_fog as sf
from shader_model_clouds import exp_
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
    word,
)

# Near the end of the fog a small step in depth is a long way.
INVERSE = (1e-4, 1e-3)


def evaluate_fog(i: Values) -> dict[str, list[float]]:
    air, sky, at = sm.Vec(*i["air"]), sm.Vec(*i["sky"]), sm.Vec(*i["eye"])
    eye, axis, to_sun, sun = at.xyz, sm.vec3(i["axis"]), sm.vec3(i["to_sun"]), sm.vec3(i["sun"])
    corner, across, down = sm.vec3(i["corner"]), sm.Vec(*i["across"]), sm.Vec(*i["down"])
    fog = sf.Fog(air.x, air.y, air.z, air.w, sky.xyz, sky.w, eye, at.w, axis, corner, across, down, to_sun, sun,
                 *(sm.vec3(i[f"far_{part}"]) for part in sf.FAR_AIR))
    uv, rise, distance = sm.Vec(*i["uv"]), one(i, "rise"), one(i, "distance")
    color, position = sm.vec3(i["color"]), sm.vec3(i["position"])

    def sunlit(at: sm.Vec, depth: sm.Real) -> sm.Real:
        return sm.saturate(0.5 + 0.1 * at.x - 0.01 * depth)

    def volume(at: sm.Vec) -> sm.Real:
        return sm.dot(at, sm.Vec(0.25, 0.25, 0.5))

    foggy = fog.density.v > 0.0
    passed = sf.optical_depth(fog, rise, distance)
    column = sm.Vec(float(word(i, "column_x")), float(word(i, "column_y")))
    slices = sf.column(fog, sunlit, column) if fog.reach.v > 0.0 else [sm.Real(0.0)] * sf.SLICES
    towards = sm.normalize(position - eye)
    return {
        "fog_unpack": flat(fog.density, fog.eye_height, fog.inverse_height, fog.reach),
        "fog_unpack.sky": flat(fog.sky, fog.anisotropy),
        "fog_unpack.eye": flat(eye, fog.shade),
        "fog_unpack.axis": flat(axis),
        "fog_unpack.corner": flat(corner),
        "fog_unpack.across": flat(across),
        "fog_unpack.down": flat(down),
        "fog_unpack.to_sun": flat(to_sun),
        "fog_unpack.sun": flat(sun),
        "fog_air": flat(sf.air(one(i, "height"))),
        "fog_air_below": flat(sf.air_below(one(i, "height"))),
        "fog_optical_depth": flat(exp_(-passed)),
        "fog_distance": flat(sf.distance_to(fog, rise, sm.rmin(0.5 * passed, 2.0)) if foggy else sm.Real(0.0)),
        "fog_drawn_distance": flat(sf.drawn_distance(fog, rise, distance, one(i, "u")) if foggy else sm.Real(0.0)),
        "fog_glow": flat(sf.glow(fog, axis)),
        "fog_slice_depth": flat(sf.slice_depth(fog, one(i, "slice"))),
        "fog_point": flat(sf.point(fog, uv, one(i, "depth"))),
        "fog_place": flat(sf.place(fog, position)),
        "fog_column": flat(slices[0], slices[20], slices[63]),
        "fogged": flat(sf.fogged(fog, volume, color, position)),
        "fogged.sky": flat(sf.fogged(fog, volume, color, eye + towards * sf.sky_distance(fog))),
        "fog_sky_distance": flat(sf.sky_distance(fog)),
        "fog_unpack.far_takes": flat(fog.far_takes),
        "fog_unpack.far_molecules": flat(fog.far_molecules),
        "fog_unpack.far_haze": flat(fog.far_haze),
        "fog_unpack.far_glow": flat(fog.far_glow),
        "far_air_left": flat(sf.far_left(fog, distance)),
        "far_air_light": flat(sf.far_light(fog, axis)),
        "through_far_air": flat(sf.through_far_air(fog, color, position)),
        "seen_at": flat(sf.fogged(fog, volume, sf.through_far_air(fog, color, position), position)),
    }


def seen(density: float = 0.05, base: float = 0.0, thins: float = 0.25, reach: float = 40.0,
         eye: tuple[float, float, float] = (1.0, 2.0, 3.0), shade: float = 1.0) -> Values:
    """The air as an eye there has it: `thins` is one over the height that leaves 1/e of it."""
    return {"air": [density, (eye[1] - base) * thins, thins, reach], "eye": [*eye, shade]}


def looks(*axis: float) -> Values:
    """A camera that looks along `axis`, its picture 1.2 wide and 0.8 high one unit away."""
    x, y, z = unit(*axis)
    right = unit(-z, 0.0, x)
    up = [right[1] * z - right[2] * y, right[2] * x - right[0] * z, right[0] * y - right[1] * x]
    return {"axis": [x, y, z], "corner": [a - 0.6 * r + 0.4 * u for a, r, u in zip((x, y, z), right, up, strict=True)],
            "across": [*(1.2 * r for r in right), 1.0 / 1.44], "down": [*(-0.8 * u for u in up), 1.0 / 0.64]}


def fog_cases() -> list[tuple[str, Values]]:
    base: Values = {
        **seen(), **looks(0.0, 0.0, -1.0), "sky": [0.4, 0.5, 0.7, 0.6], "to_sun": unit(0.4, 0.7, -0.6),
        "sun": [5.0, 4.8, 4.5], "height": [0.5], "rise": [0.2], "distance": [12.0], "u": [0.4], "slice": [31.0],
        "uv": [0.3, 0.6], "depth": [8.0], "column_x": [70], "column_y": [40], "color": [0.8, 0.3, 0.1],
        "position": [-2.0, 0.5, -9.0], "far_takes": [0.01, 0.02, 0.05], "far_molecules": [2.0, 3.0, 4.0],
        "far_haze": [1.5, 1.0, 0.4], "far_glow": [0.05, 0.08, 0.1]}
    rows: list[tuple[str, Values]] = [
        ("a wall in the fog", {}),
        ("no fog changes nothing", {**seen(density=0.0), "distance": [3.0]}),
        ("no far air changes nothing", {"far_takes": [0.0, 0.0, 0.0]}),
        ("neither fog nor far air", {**seen(density=0.0), "distance": [3.0], "far_takes": [0.0, 0.0, 0.0]}),
        ("far air that hides the wall", {"distance": [250.0], "position": [-90.0, 25.0, -400.0]}),
        ("no volume: the sun reaches all of the fog", {**seen(reach=0.0), "depth": [0.0]}),
        ("shadows that take half the sun's light", seen(shade=0.5)),
        ("a level ray", {"rise": [0.0], "position": [4.0, 2.0, -7.0]}),
        ("a ray that hardly climbs", {"rise": [0.002], "position": [-1.0, 2.01, -6.0]}),
        ("a ray down to the base", {"rise": [-0.6], "distance": [3.3], "position": [1.0, 0.0, 0.0]}),
        ("a ray far below the base", {
            "rise": [-0.9], "distance": [300.0], "height": [-90.0], "position": [0.0, -40.0, -6.0]}),
        ("a ray that leaves the fog", {
            "rise": [0.9], "distance": [200.0], "height": [30.0], "position": [0.0, 60.0, -30.0]}),
        ("past the volume's reach", {"depth": [90.0], "position": [5.0, 1.0, -80.0], "slice": [63.0]}),
        ("an eye far over the fog", {
            **seen(eye=(0.0, 60.0, 0.0)), **looks(0.0, -1.0, -0.2), "height": [-15.0], "rise": [-1.0],
            "distance": [60.0], "position": [0.0, 0.5, -3.0]}),
        ("an eye under the base", {
            **seen(eye=(0.0, -3.0, 0.0)), "height": [0.2], "distance": [2.0], "position": [0.4, -2.8, -1.5]}),
        ("a thick bank", {
            **seen(density=2.0, thins=2.0, reach=12.0, eye=(0.0, 0.3, 0.0)), "distance": [4.0], "rise": [0.1]}),
        ("a thin haze", {
            **seen(density=0.0004, base=-5.0, thins=0.01, reach=900.0), "distance": [250.0], "depth": [400.0],
            "position": [40.0, 9.0, -500.0]}),
        ("towards the sun", {**looks(0.4, 0.7, -0.6), "sky": [0.4, 0.5, 0.7, 0.9], "position": [4.0, 7.0, -2.0]}),
        ("away from it", {**looks(-0.4, -0.7, 0.6), "sky": [0.4, 0.5, 0.7, 0.9], "position": [-3.0, -3.0, 9.0]}),
        ("light that scatters evenly", {"sky": [0.1, 0.1, 0.1, 0.0]}),
        ("the volume's first slice and corner", {
            "slice": [0.0], "depth": [0.05], "uv": [0.0, 0.0], "column_x": [0], "column_y": [0], "u": [0.0]}),
        ("its last slice and corner", {
            "slice": [63.0], "depth": [40.0], "uv": [1.0, 1.0], "column_x": [159], "column_y": [95], "u": [0.999]}),
        ("the eye's own slice", {"slice": [-0.5], "depth": [0.0]}),
    ]
    draw = Draw(131)
    for index in range(6):
        size = draw.num(1.0, 200.0)
        axis, eye, aside = draw.direction(), draw.nums(-0.3, 0.3), draw.nums(-0.15, 0.15)
        far = draw.num(0.4, 2.0)
        x, y, z = (c * size for c in eye)
        rows.append((f"seeded fog {index}", {
            **seen(draw.num(0.05, 2.0) / size, draw.num(-0.2, 0.2) * size, draw.num(1.0, 20.0) / size,
                   draw.num(0.5, 3.0) * size, (x, y, z), draw.num(0.0, 1.0)),
            **looks(*axis), "sky": [*draw.nums(0.0, 2.0), draw.num(0.0, 0.9)], "to_sun": draw.direction(),
            "sun": draw.nums(0.0, 9.0), "height": [draw.num(-3.0, 3.0)], "rise": [draw.num(-0.9, 0.9)],
            "distance": [draw.num(0.05, 2.0) * size], "u": [draw.num(0.0, 1.0)], "slice": [float(draw.whole(0, 64))],
            "uv": draw.nums(0.0, 1.0, 2), "depth": [draw.num(0.0, 2.0) * size], "column_x": [draw.whole(0, 160)],
            "column_y": [draw.whole(0, 96)], "color": draw.nums(0.0, 3.0),
            "far_takes": [c / size for c in draw.nums(0.01, 2.0)], "far_molecules": draw.nums(0.0, 9.0),
            "far_haze": draw.nums(0.0, 9.0), "far_glow": draw.nums(0.0, 1.0),
            "position": [size * (e + far * a + b) for e, a, b in zip(eye, axis, aside, strict=True)]}))
    return merged(base, rows)


MODULES = [
    Module("fog", ports("air:4 sky:4 eye:4 axis:3 corner:3 across:4 down:4 to_sun:3 sun:3 height rise distance u slice "
                        "uv:2 depth column_x/i32 column_y/i32 color:3 position:3 "
                        "far_takes:3 far_molecules:3 far_haze:3 far_glow:3"), [
        out("fog_unpack", 4, CHAINED), out("fog_unpack.sky", 4, CHAINED), out("fog_unpack.eye", 4, CHAINED),
        out("fog_unpack.axis", 3, CHAINED), out("fog_unpack.corner", 3, CHAINED), out("fog_unpack.across", 4, CHAINED),
        out("fog_unpack.down", 4, CHAINED), out("fog_unpack.to_sun", 3, CHAINED), out("fog_unpack.sun", 3, CHAINED),
        out("fog_air", 1, CHAINED), out("fog_air_below", 1, CHAINED), out("fog_optical_depth", 1, CHAINED),
        out("fog_distance", 1, INVERSE), out("fog_drawn_distance", 1, INVERSE), out("fog_glow", 3, CHAINED),
        out("fog_slice_depth", 1, CHAINED), out("fog_point", 3, CHAINED), out("fog_place", 3, CHAINED),
        out("fog_column", 3, CHAINED), out("fogged", 3, CHAINED), out("fogged.sky", 3, CHAINED),
        out("fog_sky_distance", 1, CHAINED), out("fog_unpack.far_takes", 3, CHAINED),
        out("fog_unpack.far_molecules", 3, CHAINED), out("fog_unpack.far_haze", 3, CHAINED),
        out("fog_unpack.far_glow", 3, CHAINED), out("far_air_left", 3, CHAINED), out("far_air_light", 3, CHAINED),
        out("through_far_air", 3, CHAINED), out("seen_at", 3, CHAINED),
    ], evaluate_fog, fog_cases(), {
        "a ray that hardly climbs", "a ray that climbs or falls", "an end below the base", "an end above the base",
        "no fog", "no volume", "within the volume", "past the volume", "no far air", "far air"}),
]
