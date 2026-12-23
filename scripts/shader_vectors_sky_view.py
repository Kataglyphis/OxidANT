"""sky_view's cases and evaluation for generate-shader-vectors.py."""
import math

import shader_model as sm
import shader_model_sky_view as sv
from shader_vector_format import (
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

# A place is good to a hundredth of a texel: WebGPU promises atan2 to 4096 units in its last place.
PLACE = (1e-2, 1e-4)


def evaluate_sky_view(i: Values) -> dict[str, list[float]]:
    d, sun, slope = sm.vec3(i["dir"]), sm.vec3(i["sun"]), sm.vec3(i["slope"])

    def sloped(x: int, y: int) -> sm.Vec:
        """sky_view_test.slang's SlopedSky."""
        over = 0.0 if y < sv.HORIZON else 100.0
        return sm.Vec(slope.x * float(x) + 1.0, slope.y * float(y) + over, slope.z * float(x * y) + over)

    sky, disk = sv.radiance(sloped, d, sun), sv.sun_disk(d, sun, sm.vec3(i["light"]), one(i, "tan_radius"))
    return {
        "over_horizon": flat(sv.over_horizon(d)),
        "sky_view_place": flat(sv.place(d, sun)),
        "sky_view_radiance": flat(sky),
        "sky_view_sun": flat(disk),
        "computed_sky": flat(sky + disk),
    }


def look(up: float, around: float) -> list[float]:
    """`up` degrees over the horizontal, `around` degrees about up from +X."""
    e, a = math.radians(up), math.radians(around)
    return unit(math.cos(e) * math.cos(a), math.sin(e), math.cos(e) * math.sin(a))


def sky_view_cases() -> list[tuple[str, Values]]:
    base: Values = {"dir": look(20.0, 40.0), "sun": look(35.0, 10.0), "slope": [0.02, 0.03, 0.001],
                    "light": [4.6, 4.2, 3.6], "tan_radius": [0.0046]}
    low_sun = look(4.0, 200.0)
    rows: list[tuple[str, Values]] = [
        ("a look into the open sky", {}),
        ("straight up, where every azimuth meets", {"dir": [0.0, 1.0, 0.0]}),
        ("straight down", {"dir": [0.0, -1.0, 0.0]}),
        ("just over the horizon", {"dir": look(-0.7, 100.0)}),
        ("just under the horizon", {"dir": look(-0.74, 100.0)}),
        ("eye level", {"dir": [0.0, 0.0, 1.0]}),
        ("into the ground", {"dir": look(-35.0, 170.0)}),
        ("opposite the sun", {"dir": look(35.0, 190.0)}),
        ("the sun's middle", {"dir": look(35.0, 10.0)}),
        ("inside the sun's rim", {"dir": look(35.2, 10.0)}),
        ("on the sun's rim", {"dir": look(35.262, 10.0)}),
        ("beside the sun", {"dir": look(35.4, 10.0)}),
        ("a sun without a size", {"dir": look(35.0, 10.0), "tan_radius": [0.0]}),
        ("a wide sun", {"dir": look(39.0, 10.0), "tan_radius": [0.0875]}),
        ("a setting sun's part over the horizon", {"dir": look(-0.6, 200.0), "sun": look(-0.9, 200.0),
                                                   "tan_radius": [0.02]}),
        ("a setting sun's part behind the ground", {"dir": look(-1.0, 200.0), "sun": look(-0.9, 200.0),
                                                    "tan_radius": [0.02]}),
        ("a sun straight up leaves no azimuth", {"sun": [0.0, 1.0, 0.0]}),
        ("a low sun close by", {"dir": look(5.0, 203.0), "sun": low_sun}),
        ("a low sun behind the eye", {"dir": look(5.0, 21.0), "sun": low_sun}),
    ]
    draw = Draw(91)
    for index in range(6):
        rows.append((f"seeded look {index}", {"dir": draw.direction(), "sun": draw.direction([0.0, 1.0, 0.0]),
                                              "light": draw.nums(0.0, 9.0), "tan_radius": [draw.num(0.001, 0.09)]}))
    return merged(base, rows)


MODULES = [
    Module("sky_view", ports("dir:3 sun:3 slope:3 light:3 tan_radius"), [
        out("over_horizon", 1, (1e-5, 3e-4)), out("sky_view_place", 2, PLACE), out("sky_view_radiance", 3, PLACE),
        out("sky_view_sun", 3, (1e-2, 1e-2)), out("computed_sky", 3, (2e-2, 1e-2)),
    ], evaluate_sky_view, sky_view_cases(), {
        "over the horizon", "under the horizon", "a sun without a size", "the other side of the sky",
        "the ground hides the sun", "on the disk", "on its rim", "beside the disk"}),
]
