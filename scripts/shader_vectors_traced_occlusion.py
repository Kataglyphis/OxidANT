"""traced_occlusion's cases and evaluation for generate-shader-vectors.py."""
import struct

import shader_model as sm
import shader_model_denoise as sd
import shader_model_traced_occlusion as so
from shader_vector_format import (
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

# As the denoiser's: a weight that falls off within a hundredth of the distance, a half float's step, 12 bits of a normal.
WEIGHED = (1e-5, 1e-3)
HALF = (1e-6, 2e-3)
OCTAHEDRAL = (1.5e-3, 0.0)
SIZE = [16, 12]


def tone(i: Values, prefix: str) -> sd.Light:
    light = one(i, f"{prefix}light")
    return sd.Light(sm.Vec(light, light, light), one(i, f"{prefix}variance"), one(i, f"{prefix}samples"))


def halves(word: int) -> tuple[sm.Real, sm.Real]:
    return sd.half(word), sd.half(word >> 16)


def evaluate_traced_occlusion(i: Values) -> dict[str, list[float]]:
    frame = so.Frame(SIZE, word(i, "rays"), word(i, "first"), word(i, "changed"), sm.Vec(*i["sun"]), one(i, "reach"), one(i, "infinity"),
                     [sm.Vec(*i["clip0"]), sm.Vec(*i["clip1"]), sm.Vec(0.0, 0.0, 0.0, 0.5), sm.Vec(0.0, 0.0, 0.0, 1.0)],
                     word(i, "has_last") != 0)
    x, y = (int(c) for c in i["pixel"])
    normal, distance = sm.vec3(i["normal"]), one(i, "distance")
    wall = so.Wall(sm.Vec(*i["wall"]))
    seen = so.Seen(SIZE, sm.vec3(i["flat"]), word(i, "edge"), one(i, "behind"), sm.vec3(i["eye"]))
    now = sd.Wall(SIZE, SIZE[0], 0, sm.Vec(0.0, 0.0, 1.0), sm.Vec(0.0, 0.0, 1.0), sm.Vec(distance, distance), sm.Vec(1.0, 1.0),
                  tone(i, ""), one(i, "ripple"))
    last = sd.replace(now, tone=tone(i, "last_"))
    open_, shown = so.found(wall, seen, frame, x, y)
    first, second = halves(word(i, "packed"))
    shares = [so.joined(now, last, x, y, frame, share) for share in range(2)]
    return {
        "occlusion_noisy": flat(*so.noisy(frame)),
        "occlusion_sample": flat(so.sample(wall, sm.vec3(i["origin"]), normal, frame, word(i, "pixel_index"), frame.first)),
        "occlusion_pack.open": flat(now.tone.light.x, last.tone.light.x),
        "occlusion_pack.normal": flat(normal),
        "occlusion_unpack": flat(first, second),
        "occlusion_found.open": flat(open_),
        "occlusion_found.normal": flat(shown),
        "occlusion_pack_share": flat(last.tone.light.x, last.tone.variance),
        "occlusion_unpack_share": flat(first, second * second, now.tone.samples),
        "occlusion_kept": [so.kept(x, y, sm.Vec(*i["place"]), frame.changed)],
        "occlusion_joined.sun": flat(shares[0].light.x, shares[0].variance, shares[0].samples),
        "occlusion_joined.sky": flat(shares[1].light.x, shares[1].variance, shares[1].samples),
    }


def packed(a: float, b: float) -> list[float]:
    low, high = (struct.unpack("<H", struct.pack("<e", c))[0] for c in (a, b))
    return [low | high << 16]


def last_view(right: float = 0.0, down: float = 0.0) -> Values:
    """The last view's clip rows, y up, that saw a texel's surface as many pixels further right and down."""
    width, height = SIZE
    return {"clip0": [100.0 / width, 0.0, 0.0, (1.0 + 2.0 * right) / width - 1.0],
            "clip1": [0.0, -100.0 / height, 0.0, 1.0 - (1.0 + 2.0 * down) / height]}


def traced_occlusion_cases() -> list[tuple[str, Values]]:
    # A floor five units before the eye, tilted away from it, and a wall that faces -x to its right.
    base: Values = {
        "pixel": [6, 7], "rays": [1], "first": [3], "changed": [100], "has_last": [1], "sun": [*unit(-0.3, 0.2, 0.9), 0.02],
        "reach": [1.5], "infinity": [0.0], "eye": [0.0, 1.0, 4.0], "flat": [0.18, 0.001, 0.003], "edge": [16], "behind": [1.0],
        "wall": [-1.0, 0.0, 0.0, -0.4], "origin": [0.1, 0.0, 0.0], "normal": [0.0, 0.0, 1.0], "pixel_index": [77],
        "packed": packed(0.75, 0.125), "light": [0.4], "variance": [0.0], "samples": [1.0], "ripple": [0.05], "distance": [4.0],
        "last_light": [0.6], "last_variance": [0.004], "last_samples": [40.0], "place": [6.5, 7.5], **last_view(0.004, 0.003)}
    rows: list[tuple[str, Values]] = [
        ("a floor beside a wall", {}),
        ("four rays a pixel", {"rays": [4], "samples": [4.0], "first": [40]}),
        ("a sun behind the wall", {"sun": [*unit(1.0, 0.0, 0.6), 0.02], "origin": [0.3, 0.0, 0.0]}),
        ("a hard sun has no noise", {"sun": [*unit(-0.3, 0.2, 0.9), 0.0]}),
        ("a sun under the horizon", {"sun": [*unit(-0.3, 0.2, -0.9), 0.02]}),
        ("no traced shadows", {"sun": [*unit(-0.3, 0.2, 0.9), -1.0]}),
        ("no traced occlusion", {"reach": [0.0]}),
        ("the sky", {"flat": [0.0, 0.0, 0.0], "first": [9]}),
        ("a floor the last surface ends on", {"edge": [7], "behind": [0.5], "first": [12]}),
        ("a floor behind the edge", {"edge": [6], "behind": [2.0], "first": [13]}),
        ("the picture's corner", {"pixel": [0, 0], "place": [0.5, 0.5], "first": [21]}),
        ("a wall close by hides half the sky", {"wall": [-1.0, 0.0, 0.0, -0.11], "rays": [8], "samples": [8.0], "first": [16]}),
        ("a scene that just changed", {"changed": [31]}),
        ("one that settled again", {"changed": [32]}),
        ("a still view keeps counting", {"last_samples": [200.0], "last_variance": [1e-4]}),
        ("a view that moved by a third of a pixel", {**last_view(0.3, -0.2), "place": [6.8, 7.3], "last_samples": [200.0]}),
        ("a view that moved a surface into the picture", {**last_view(20.0, 0.0), "place": [26.5, 7.5]}),
        ("no last view", {"has_last": [0]}),
        ("light without noise", {"ripple": [0.0], "light": [1.0], "last_light": [1.0], "last_variance": [0.0]}),
        ("a share that is closed", {"light": [0.0], "last_light": [0.0], "packed": packed(0.0, 0.0)}),
    ]
    draw = Draw(307)
    for index in range(8):
        normal = draw.direction()
        rows.append((f"seeded pixel {index}", {
            "pixel": [draw.whole(2, 14), draw.whole(2, 10)], "rays": [draw.whole(1, 5)], "first": [draw.whole(0, 1000)],
            "sun": [*draw.direction([0.0, 0.0, 1.0]), draw.num(0.005, 0.1)], "reach": [draw.num(0.3, 4.0)],
            "eye": draw.nums(-1.0, 1.0), "flat": [draw.num(0.1, 0.4), draw.num(-0.004, 0.004), draw.num(-0.004, 0.004)],
            "wall": [*draw.direction(), draw.num(-1.0, 0.0)], "origin": draw.nums(-1.0, 1.0), "normal": normal,
            "pixel_index": [draw.whole(0, 1 << 20)], "light": [draw.num(0.0, 1.0)], "samples": [2.0 * draw.whole(0, 4) + 1.0],
            "ripple": [draw.num(0.0, 0.1)], "distance": [draw.num(2.0, 6.0)], "last_light": [draw.num(0.0, 1.0)],
            "last_variance": [draw.num(0.0, 0.01)], "last_samples": [float(draw.whole(1, 256))],
            "packed": packed(draw.whole(0, 65) / 64.0, draw.whole(0, 33) / 64.0), **last_view(draw.num(-2.0, 2.0), draw.num(-2.0, 2.0))}))
    return merged(base, rows)


MODULES = [
    Module("traced_occlusion", ports(
        "pixel:2/i32 rays/u32 first/u32 changed/u32 has_last/u32 sun:4 reach infinity eye:3 flat:3 edge/i32 behind wall:4 origin:3 "
        "normal:3 pixel_index/u32 packed/u32 light variance samples ripple distance last_light last_variance last_samples place:2 "
        "clip0:4 clip1:4"), [
        out("occlusion_noisy", 2), out("occlusion_sample", 2, (1e-5, 1e-3)), out("occlusion_pack.open", 2, HALF),
        out("occlusion_pack.normal", 3, OCTAHEDRAL), out("occlusion_unpack", 2, SMOOTH),
        out("occlusion_found.open", 2, HALF), out("occlusion_found.normal", 3, OCTAHEDRAL),
        out("occlusion_pack_share", 2, HALF), out("occlusion_unpack_share", 3, SMOOTH), out("occlusion_kept", 1, SMOOTH),
        out("occlusion_joined.sun", 3, WEIGHED), out("occlusion_joined.sky", 3, WEIGHED),
    ], evaluate_traced_occlusion, traced_occlusion_cases(), {
        "the wall is met", "the wall is missed", "past the picture's rim", "turned away from the sun", "in the shadow", "in the sun",
        "no traced shadows", "no traced occlusion", "the sky", "just changed", "a still view", "a moved view", "a share without noise",
        "no last view", "the last view saw it", "the last view did not see it"}),
]
