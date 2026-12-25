"""denoise's cases and evaluation for generate-shader-vectors.py."""
import struct

import shader_model as sm
import shader_model_denoise as sd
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

# The surfaces' weight falls off within a hundredth of the distance, which magnifies a rounding as much.
WEIGHED = (1e-5, 1e-3)
# Half a step of a half float's mantissa, squared where a deviation carries it, and of the octahedron's 12 bits.
HALF = (1e-6, 2e-3)
OCTAHEDRAL = (1.5e-3, 0.0)
GEOMETRY = "extent:2/i32 edge/i32 sky/i32 normal_near:3 normal_far:3 distances:2 wholes:2 ripple"
LIGHTS = "light:3 variance samples last_light:3 last_variance last_samples"
PLACES = "pixel:2/i32 other:2/i32 place:2 apart/i32 moments:2 has_last/u32"
VIEWS = "world0:4 world1:4 world2:4 world3:4 clip0:4 clip1:4 clip2:4 clip3:4 ndc:2 depth position:3"
REST = "albedo:3 metallic reflectance:3 fog_left:3 words:2/u32 packed_normal/u32"


def light(i: Values, prefix: str = "") -> sd.Light:
    return sd.Light(sm.vec3(i[f"{prefix}light"]), one(i, f"{prefix}variance"), one(i, f"{prefix}samples"))


def flat_light(light: sd.Light) -> list[float]:
    return flat(light.light, light.variance, light.samples)


def evaluate_denoise(i: Values) -> dict[str, list[float]]:
    extent = [int(c) for c in i["extent"]]
    normal = sm.vec3(i["normal_near"])
    now = sd.Wall(extent, word(i, "edge"), word(i, "sky"), normal, sm.vec3(i["normal_far"]), sm.Vec(*i["distances"]),
                  sm.Vec(*i["wholes"]), light(i), one(i, "ripple"))
    last = sd.replace(now, tone=light(i, "last_"))
    x, y = (int(c) for c in i["pixel"])
    other = (int(c) for c in i["other"])
    place, moments = sm.Vec(*i["place"]), sm.Vec(*i["moments"])
    world, clip = ([sm.Vec(*i[f"{name}{k}"]) for k in range(4)] for name in ("world", "clip"))
    seen = sd.surface(world, sm.Vec(*i["ndc"]), one(i, "depth"), normal)
    here, there = now.surface(x, y), now.surface(*other)
    albedo = sm.vec3(i["albedo"])
    guide = sd.added([sm.Vec(0.0, 0.0, 0.0, 0.0)] * 2, now.tone.light, albedo, normal)
    averaged = sd.averaged(guide, last.tone.samples, sd.added(guide, last.tone.light, sm.vec3(i["reflectance"]), now.normal_far), 2.0)
    return {
        "denoise_surface.position": flat(seen.position),
        "denoise_surface.distance": flat(seen.distance),
        "denoise_surface.hit": flat(seen.hit),
        "denoise_place": flat(sd.place(clip, sm.vec3(i["position"]), extent)),
        "denoise_pack_light": flat(now.tone.light, now.tone.variance),
        "denoise_unpack_light": flat(sd.unpack_light([int(w) for w in i["words"]])),
        "denoise_pack_normal": flat(sd.octahedral(normal, last.tone.samples)),
        "denoise_unpack_normal": flat(sd.unpack_normal(word(i, "packed_normal"))),
        "denoise_dark": [0.0] * 5,
        "denoise_luma": flat(sd.luma(now.tone.light)),
        "denoise_albedo": flat(sd.albedo(
            albedo, one(i, "metallic"), sm.vec3(i["reflectance"]), sm.vec3(i["fog_left"]))),
        "denoise_light": flat(sd.light_of(now.tone.light, albedo)),
        "denoise_added": flat(*guide),
        "denoise_averaged": flat(*averaged),
        "denoise_no_guide": [0.0] * 4,
        "denoise_shown": flat(sd.shown(last.tone.light, one(i, "depth"), albedo, now.tone.light)),
        "denoise_mean_variance": flat(sd.mean_variance(moments, now.tone.samples)),
        "denoise_same_surface": flat(sd.same_surface(here, there)),
        "denoise_on_plane": flat(sd.on_plane(here.position, there.position, there.normal, here.distance)),
        "denoise_whole": flat(sd.whole(normal * now.wholes.x)),
        "denoise_same_light": flat(sd.same_light(now.tone.light.x, last.tone.light.x, now.tone.variance)),
        "denoise_joined": flat_light(sd.joined(now.tone, last.tone)),
        "denoise_before": flat_light(sd.before(last, place, here)),
        "denoise_spread": flat(sd.spread(now, x, y)),
        "denoise_steadied": flat(sd.steadied(now, x, y)),
        "denoise_filtered": flat_light(sd.filtered(now, x, y, word(i, "apart"))),
        "denoise_settled": flat_light(sd.settled(now, last, x, y)),
        "denoise_begun": flat_light(sd.begun(now, x, y, moments, last, place, word(i, "has_last") != 0)),
    }


def halves(*c: float) -> list[float]:
    a, b, d, e = (struct.unpack("<H", struct.pack("<e", x))[0] for x in c)
    return [a | b << 16, d | e << 16]


def denoise_cases() -> list[tuple[str, Values]]:
    # A camera at (0, 1, 4) looking along -z: a reversed depth over near 0.1 and far 50, y up.
    clip: Values = {"clip0": [1.2, 0.0, 0.0, 0.0], "clip1": [0.0, 1.6, 0.0, -1.6], "clip2": [0.0, 0.0, 0.002, 0.092],
                    "clip3": [0.0, 0.0, -1.0, 4.0]}
    world: Values = {"world0": [0.8333333, 0.0, 0.0, 0.0], "world1": [0.0, 0.625, 10.0, 0.02],
                     "world2": [0.0, 0.0, 40.0, -0.92], "world3": [0.0, 0.0, 10.0, 0.02]}
    base: Values = {
        "extent": [12, 10], "edge": [7], "sky": [0], "normal_near": [0.0, 0.0, 1.0], "normal_far": unit(1.0, 0.0, 0.2),
        "distances": [4.0, 5.0], "wholes": [1.0, 1.0], "ripple": [0.05], "light": [0.8, 0.6, 0.4], "variance": [0.02], "samples": [8.0],
        "last_light": [0.7, 0.65, 0.5], "last_variance": [0.004], "last_samples": [40.0], "pixel": [4, 5], "other": [5, 5],
        "place": [4.8, 5.3], "apart": [1], "moments": [0.6, 0.5], "has_last": [1], **clip, **world, "ndc": [0.2, -0.3],
        "depth": [0.02], "position": [0.4, 0.7, -1.5], "albedo": [0.8, 0.5, 0.2], "metallic": [0.0],
        "reflectance": [0.04] * 3, "fog_left": [1.0] * 3, "words": halves(0.5, 1.25, 3.0, 0.125),
        "packed_normal": [2047 | 2047 << 12 | 40 << 24],
    }
    rows: list[tuple[str, Values]] = [
        ("a wall seen before", {}),
        ("the first view", {"has_last": [0], "apart": [2]}),
        ("beside another surface", {"pixel": [6, 4], "other": [7, 4], "place": [6.7, 4.4]}),
        ("a step in the wall, both sides facing alike", {
            "normal_far": [0.0, 0.0, 1.0], "distances": [4.0, 4.1], "pixel": [6, 6], "other": [7, 6], "place": [7.1, 6.4]}),
        ("the last view saw what stood before it", {"place": [9.2, 5.3]}),
        ("off the last picture", {"place": [-3.3, 5.3], "position": [0.4, 0.7, 6.0]}),
        ("half off the last picture", {"place": [0.2, 0.3], "pixel": [0, 0], "other": [1, 0], "apart": [4]}),
        ("the sky", {"sky": [6], "depth": [0.0], "other": [4, 7]}),
        ("a floor under the sky", {"sky": [5], "other": [4, 4], "apart": [2]}),
        ("a grown mean forgets the views before", {
            "samples": [600.0], "variance": [0.0001], "moments": [0.6, 0.3601], "last_samples": [64.0]}),
        ("more samples than are kept", {"last_samples": [200.7], "samples": [32.0], "apart": [16]}),
        ("light without noise is not spread", {"variance": [0.0], "ripple": [0.4]}),
        ("a mean that no noise explains", {"last_light": [2.0, 0.1, 0.4], "last_variance": [0.0], "last_samples": [1.0]}),
        ("a rim beside a whole piece", {"wholes": [0.93, 1.0], "pixel": [6, 6], "normal_far": [0.0, 0.0, 1.0], "distances": [4.0] * 2}),
        ("a whole piece beside a rim", {"wholes": [1.0, 0.3], "pixel": [6, 6], "normal_far": [0.0, 0.0, 1.0], "distances": [4.0] * 2}),
        ("a metal in fog", {"metallic": [1.0], "reflectance": [0.95, 0.64, 0.54], "fog_left": [0.3, 0.4, 0.5]}),
        ("a black surface keeps a share to divide by", {"albedo": [0.0] * 3, "reflectance": [0.0] * 3}),
        ("a normal straight down and one on the far half", {
            "normal_near": [0.0, 0.0, -1.0], "packed_normal": [300 | 3500 << 12 | 255 << 24], "words": halves(0.0, 4096.0, 0.01, 60.0)}),
        ("a normal along each fold", {"normal_near": unit(-0.6, 0.3, -0.5), "normal_far": unit(-0.6, 0.31, -0.5)}),
    ]
    draw = Draw(211)
    for index in range(8):
        normal = draw.direction()
        rows.append((f"seeded wall {index}", {
            "normal_near": normal, "normal_far": normal, "distances": [draw.num(2.0, 6.0)] * 2, "edge": [draw.whole(2, 9)],
            "ripple": [draw.num(0.0, 0.2)], "light": draw.nums(0.1, 3.0), "variance": [draw.num(0.001, 0.3)],
            "samples": [float(draw.whole(1, 40)) + 0.5], "last_light": draw.nums(0.1, 3.0), "last_variance": [draw.num(0.001, 0.1)],
            "last_samples": [float(draw.whole(1, 64))], "pixel": [draw.whole(0, 12), draw.whole(0, 10)],
            "other": [draw.whole(0, 12), draw.whole(0, 10)], "place": draw.nums(1.0, 9.0, 2), "apart": [draw.whole(1, 5)],
            "moments": [draw.num(0.1, 0.5), draw.num(0.4, 0.9)], "ndc": draw.nums(-1.0, 1.0, 2), "depth": [draw.num(0.005, 0.5)],
            "position": draw.nums(-1.0, 1.0), "albedo": draw.nums(0.0, 1.0), "metallic": [draw.num(0.0, 1.0)],
            "fog_left": draw.nums(0.0, 1.0)}))
    return merged(base, rows)


MODULES = [
    Module("denoise", ports(f"{GEOMETRY} {LIGHTS} {PLACES} {VIEWS} {REST}"), [
        out("denoise_surface.position", 3, WEIGHED), out("denoise_surface.distance", 1, WEIGHED), out("denoise_surface.hit", 1),
        out("denoise_place", 2, WEIGHED), out("denoise_pack_light", 4, HALF), out("denoise_unpack_light", 4, SMOOTH),
        out("denoise_pack_normal", 4, OCTAHEDRAL), out("denoise_unpack_normal", 4, SMOOTH), out("denoise_dark", 5, SMOOTH),
        out("denoise_luma", 1, SMOOTH), out("denoise_albedo", 3, SMOOTH), out("denoise_light", 3, SMOOTH),
        out("denoise_added", 8, SMOOTH), out("denoise_averaged", 8, SMOOTH), out("denoise_no_guide", 4, SMOOTH),
        out("denoise_shown", 3, SMOOTH), out("denoise_mean_variance", 1, SMOOTH),
        out("denoise_same_surface", 1, WEIGHED), out("denoise_on_plane", 1), out("denoise_whole", 1, SMOOTH),
        out("denoise_same_light", 1, WEIGHED), out("denoise_joined", 5, SMOOTH),
        out("denoise_before", 5, WEIGHED), out("denoise_spread", 1, WEIGHED), out("denoise_steadied", 1, SMOOTH),
        out("denoise_filtered", 5, WEIGHED), out("denoise_settled", 5, WEIGHED), out("denoise_begun", 5, WEIGHED),
    ], evaluate_denoise, denoise_cases(), {
        "past the picture's rim", "a surface", "the sky", "behind the last eye", "a normal on the octahedron's far half",
        "nothing left of the views before", "the last view did not see it", "the last view saw it", "the sky is not filtered",
        "too few samples to trust", "no last view", "the pixels know better", "noise explains it", "another surface shares the pixel"}),
]
