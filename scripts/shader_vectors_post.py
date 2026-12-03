"""The post chain's modules' cases and evaluations for generate-shader-vectors.py: exposure, bloom_filter, tonemappers."""
import math

import shader_model as sm
import shader_model_post as sp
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


def evaluate_exposure(i: Values) -> dict[str, list[float]]:
    return {
        "exposure_luminance": flat(sp.exposure_luminance(sm.vec3(i["color"]))),
        "histogram_bin": [sp.histogram_bin(one(i, "lum"))],
        "bin_luminance": flat(sp.bin_luminance(word(i, "bin"))),
        "exposure_target_ev": flat(sp.exposure_target_ev(one(i, "log2_mean"))),
        "adapt_exposure_ev": flat(sp.adapt_exposure_ev(
            one(i, "current_ev"), one(i, "target_ev"), one(i, "dt"), one(i, "speed"))),
        "exposure_scale": flat(sp.exposure_scale(one(i, "ev"))),
    }


def exposure_cases() -> list[tuple[str, Values]]:
    base: Values = {
        "color": [0.5, 0.5, 0.5], "lum": [0.18], "bin": [30], "log2_mean": [-2.0], "current_ev": [0.0],
        "target_ev": [2.0], "dt": [1.0 / 60.0], "speed": [3.0], "ev": [0.0],
    }
    rows: list[tuple[str, Values]] = [
        ("middle grey keeps an EV of zero", {"log2_mean": [math.log2(0.18)]}),
        ("a coloured radiance's Rec. 709 luma", {"color": [2.0, 0.5, 0.1], "lum": [0.9]}),
        ("black is bin 0", {"lum": [0.0]}),
        ("a luminance under the black threshold is black", {"lum": [5e-7]}),
        ("a luminance below the range clamps into bin 1", {"lum": [1e-5]}),
        ("a luminance above the range clamps into the last bin", {"lum": [1e5]}),
        ("bin 0 stands for black", {"bin": [0]}),
        ("the last bin's centre", {"bin": [63], "lum": [12.0]}),
        ("a dark scene exposes up", {"log2_mean": [-6.0], "current_ev": [1.0], "target_ev": [4.0]}),
        ("a bright scene exposes down", {"log2_mean": [3.0], "current_ev": [-1.0], "target_ev": [-5.0]}),
        ("a stalled frame holds the current EV", {"dt": [0.0], "current_ev": [1.25]}),
        ("a frame from a clock that ran backwards holds too", {"dt": [-0.5], "current_ev": [-0.75]}),
        ("speed 0 snaps to the target", {"speed": [0.0], "current_ev": [3.0], "target_ev": [-1.5]}),
        ("a long frame lands on the target, never past it", {"dt": [1000.0], "speed": [10.0]}),
        ("an exposure state out of range takes the target", {"current_ev": [1e31], "target_ev": [0.5]}),
        ("an EV of +1 doubles the radiance", {"ev": [1.0]}),
        ("an EV of -1 halves it", {"ev": [-1.0]}),
        ("the editor's EV range ends at +4", {"ev": [4.0], "lum": [3.0e-3]}),
    ]
    draw = Draw(71)
    for index in range(4):
        rows.append((f"seeded frame {index}", {
            "color": draw.nums(0.0, 8.0), "lum": [math.exp2(draw.num(-9.0, 3.5))], "bin": [draw.whole(1, 64)],
            "log2_mean": [draw.num(-9.0, 3.5)], "current_ev": [draw.num(-4.0, 4.0)], "target_ev": [draw.num(-6.0, 6.0)],
            "dt": [draw.num(0.005, 0.1)], "speed": [draw.num(0.1, 10.0)], "ev": [draw.num(-4.0, 4.0)]}))
    return merged(base, rows)


def evaluate_bloom_filter(i: Values) -> dict[str, list[float]]:
    return {
        "bloom_bright": flat(sp.bloom_bright(sm.vec3(i["exposed"]))),
        "bloom_tap_weight": flat(sp.bloom_tap_weight(word(i, "offset"))),
        "bloom_tap_weight.sum": flat(sp.bloom_tap_weight_sum()),
    }


def bloom_filter_cases() -> list[tuple[str, Values]]:
    base: Values = {"exposed": [2.5, 1.5, 0.5], "offset": [0]}
    rows: list[tuple[str, Values]] = [
        ("each channel keeps what it has above 1", {}),
        ("a radiance at or below 1 keeps nothing", {"exposed": [0.25, 0.75, 0.999]}),
        ("a highlight far past white keeps all but 1", {"exposed": [12.0, 40.0, 7.5]}),
        ("a radiance past the HDR maximum is capped", {"exposed": [70000.0, 2.0, 0.0]}),
        ("negative radiance keeps nothing", {"exposed": [-3.0, -0.5, 1.25]}),
        ("one texel right", {"offset": [1]}),
        ("one texel left weighs the same", {"offset": [-1]}),
        ("two texels", {"offset": [2]}),
        ("three texels left", {"offset": [-3]}),
        ("the kernel's edge, four texels", {"offset": [4]}),
        ("four texels left", {"offset": [-4]}),
        ("five texels are past the kernel", {"offset": [5]}),
        ("far past the kernel on the left", {"offset": [-9]}),
    ]
    draw = Draw(83)
    for index in range(4):
        rows.append((f"seeded texel {index}", {"exposed": draw.nums(0.0, 20.0), "offset": [draw.whole(-6, 7)]}))
    return merged(base, rows)


def evaluate_tonemappers(i: Values) -> dict[str, list[float]]:
    radiance, tonemapper = sm.vec3(i["radiance"]), word(i, "tonemapper")
    x, y = int(i["pixel"][0]), int(i["pixel"][1])
    display = sm.vec3(i["display"])
    return {
        "pbr_neutral_tonemap": flat(sp.pbr_neutral_tonemap(radiance)),
        "agx_tonemap": flat(sp.agx_tonemap(radiance)),
        "apply_tonemapper": flat(sp.apply_tonemapper(tonemapper, radiance)),
        "apply_tonemapper.photo_sky": flat(
            sp.apply_tonemapper(tonemapper, sm.aces_tonemap_inverse(sm.vec3(i["photo"])))),
        "dither_offset": flat(sp.dither_offset(x, y)),
        "dither_offset.tile_sum": flat(sp.dither_tile_sum(x, y)),
        "encode_display": flat(sp.encode_display(display, x, y, word(i, "dither") != 0)),
        "srgb_to_linear": flat(sp.srgb_to_linear(display)),
        "srgb_to_linear.round_trip": flat(sp.srgb_to_linear(sm.linear_to_srgb(display))),
    }


def tonemappers_cases() -> list[tuple[str, Values]]:
    base: Values = {
        "radiance": [0.18, 0.5, 1.0], "tonemapper": [0], "photo": [0.2, 0.5, 0.8], "display": [0.2, 0.5, 0.8],
        "pixel": [3, 5], "dither": [1],
    }
    rows: list[tuple[str, Values]] = [
        ("mid grey and its neighbours under ACES, a dithered mid-tone", {}),
        ("PBR Neutral keeps a dark base colour but for its toe", {"radiance": [0.05, 0.2, 0.4], "tonemapper": [1]}),
        ("PBR Neutral's flat offset below the compression", {"radiance": [0.3, 0.5, 0.7], "tonemapper": [1]}),
        ("PBR Neutral compresses and desaturates a bright red", {"radiance": [12.0, 0.5, 0.2], "tonemapper": [1]}),
        ("PBR Neutral approaches white far past it", {"radiance": [500.0, 400.0, 450.0], "tonemapper": [1]}),
        ("AgX at middle grey", {"radiance": [0.18, 0.18, 0.18], "tonemapper": [2]}),
        ("AgX clamps black and zero to its window's floor", {"radiance": [0.0, 1.0e-7, 0.02], "tonemapper": [2]}),
        ("AgX clamps far past white to its window's ceiling", {"radiance": [100.0, 40.0, 2000.0], "tonemapper": [2]}),
        ("AgX desaturates a bright saturated green", {"radiance": [0.1, 30.0, 0.1], "tonemapper": [2]}),
        ("negative radiance shows black in every tonemapper", {"radiance": [-1.0, -0.01, 0.4], "tonemapper": [1]}),
        ("negative radiance under AgX", {"radiance": [-1.0, -0.01, 0.4], "tonemapper": [2]}),
        ("an unknown pick draws ACES", {"radiance": [2.0, 0.3, 0.05], "tonemapper": [7]}),
        ("the photo sky reproduces itself under ACES", {"photo": [0.05, 0.6, 0.99]}),
        ("the photo sky under PBR Neutral", {"photo": [0.05, 0.6, 0.99], "tonemapper": [1]}),
        ("the photo sky under AgX", {"photo": [0.05, 0.6, 0.99], "tonemapper": [2]}),
        ("the skybox navy under AgX", {"photo": [0.0, 0.0, 0.5], "tonemapper": [2]}),
        ("an undithered encode rounds linear_to_srgb to codes", {"dither": [0], "display": [0.001, 0.18, 1.0]}),
        ("the tile's first pixel takes the lowest threshold", {"pixel": [0, 0]}),
        ("the tile's last rank", {"pixel": [1, 1], "display": [0.0, 0.002, 0.03]}),
        ("a pixel far right and down wraps into the tile", {"pixel": [1925, 1083], "display": [0.9, 0.95, 0.99]}),
        ("the largest coordinates", {"pixel": [0xFFFFFFFF, 0xFFFFFFF8], "display": [0.04, 0.05, 0.06]}),
    ]
    draw = Draw(97)
    for index in range(6):
        rows.append((f"seeded pixel {index}", {
            "radiance": draw.nums(0.0, 24.0), "tonemapper": [index % 3], "photo": draw.nums(0.0, 1.0),
            "display": draw.nums(0.0, 1.0), "pixel": [draw.whole(0, 4096), draw.whole(0, 4096)],
            "dither": [index % 2]}))
    return merged(base, rows)


MODULES = [
    Module("exposure", ports(
        "color:3 lum bin/u32 log2_mean current_ev target_ev dt speed ev"), [
        out("exposure_luminance", 1, SMOOTH), out("histogram_bin", 1), out("bin_luminance", 1, CHAINED),
        out("exposure_target_ev", 1, CHAINED), out("adapt_exposure_ev", 1, CHAINED), out("exposure_scale", 1, SMOOTH),
    ], evaluate_exposure, exposure_cases(), {
        "black bin", "below the range", "above the range", "bin 0", "current replaced", "held", "snapped",
        "blend saturated"}),
    Module("bloom_filter", ports("exposed:3 offset/i32"), [
        out("bloom_bright", 3, SMOOTH), out("bloom_tap_weight", 1, SMOOTH), out("bloom_tap_weight.sum", 1, SMOOTH),
    ], evaluate_bloom_filter, bloom_filter_cases(), {"below the threshold", "capped at HDR_MAX", "past the kernel"}),
    Module("tonemappers", ports("radiance:3 tonemapper/u32 photo:3 display:3 pixel:2/u32 dither/u32"), [
        out("pbr_neutral_tonemap", 3, SMOOTH), out("agx_tonemap", 3, CHAINED), out("apply_tonemapper", 3, CHAINED),
        out("apply_tonemapper.photo_sky", 3, CHAINED), out("dither_offset", 1, SMOOTH),
        out("dither_offset.tile_sum", 1, SMOOTH), out("encode_display", 3, CHAINED), out("srgb_to_linear", 3, CHAINED),
        out("srgb_to_linear.round_trip", 3, CHAINED),
    ], evaluate_tonemappers, tonemappers_cases(), {
        "neutral toe", "neutral flat offset", "below the compression", "compressed", "agx black clamp",
        "agx white clamp", "PBR Neutral", "AgX", "ACES", "an unknown pick draws ACES", "dithered",
        "decodes the linear segment", "decodes the power segment"}),
]
