"""soft_shadow's and sun_disk's cases and evaluations for generate-shader-vectors.py."""
import math

import shader_model as sm
import shader_model_shadow as ss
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
    unit,
    word,
)


def two_card_taps(i: Values) -> ss.Taps:
    """soft_shadow_test.slang's TwoCards: cards past two lines at right angles, a border a texel wide to a comparison tap."""
    normal, texel = sm.Vec(*i["edge_normal"]), one(i, "texel")
    cards = [(normal, one(i, "edge"), one(i, "card")), (sm.Vec(-normal.y, normal.x), one(i, "wall_edge"), one(i, "wall"))]

    def lit(uv: sm.Vec, reference: sm.Real) -> sm.Real:
        total = sm.Real(1.0)
        for across, edge, held in cards:
            if sm.below(held, reference, "a comparison tap below a card"):
                total = sm.rmin(total, sm.saturate(0.5 - (sm.dot(uv, across) - edge) / texel))
            else:
                sm.visit("a blocker whose cone falls short of the tap")
        return total

    def depth(uv: sm.Vec) -> sm.Real:
        for across, edge, held in cards:
            if sm.below(0.0, sm.dot(uv, across) - edge, "a search tap past a card's edge"):
                return held
        return sm.Real(1.0)

    return ss.Taps(lit, depth)


def evaluate_soft_shadow(i: Values) -> dict[str, list[float]]:
    return {
        "golden_turn": flat(ss.golden_turn(sm.Vec(*i["edge_normal"]))),
        "pcf_disk_radius": flat(ss.pcf_disk_radius(word(i, "radius"))),
        "soft_visibility": flat(ss.soft_visibility(
            two_card_taps(i), sm.Vec(*i["uv"]), one(i, "texel"), one(i, "reference"), sm.Vec(*i["slope"]),
            one(i, "reach"), one(i, "least"))),
    }


def soft_shadow_cases() -> list[tuple[str, Values]]:
    texel = 1.0 / 2048.0
    # The card hangs 0.2 before the receiver, so its penumbra is 0.02 of the map, 41 texels, to either side of the edge.
    base: Values = {
        "uv": [0.5, 0.5], "texel": [texel], "reference": [0.6], "slope": [0.0, 0.0], "reach": [0.1],
        "least": [2.83 * texel], "edge_normal": [1.0, 0.0], "edge": [0.5], "card": [0.4], "wall_edge": [2.0],
        "wall": [0.55], "radius": [2],
    }
    slanted = unit(0.6, 0.8)
    rows: list[tuple[str, Values]] = [
        ("half the sun over the card's edge", {}),
        ("a quarter of the way out", {"edge": [0.505]}),
        ("a quarter of the way in", {"edge": [0.495]}),
        ("just inside the penumbra's outer end", {"edge": [0.5185]}),
        ("just inside its inner end", {"edge": [0.4815]}),
        ("lit, with the card in reach of the widest cone alone", {"edge": [0.54]}),
        ("lit, and no tap meets the card", {"edge": [0.9]}),
        ("under the card", {"edge": [0.1]}),
        ("a slanted edge", {"edge_normal": slanted, "edge": [0.5 * (slanted[0] + slanted[1]) + 0.004], "radius": [0]}),
        ("a receiver tilted against the light", {"slope": [1.5, -0.7], "edge": [0.504], "radius": [1]}),
        ("a card on the receiver keeps the least disk", {"card": [0.599], "edge": [0.5005], "radius": [3]}),
        ("a sun of almost no size keeps the least disk", {"reach": [0.001], "edge": [0.4995], "radius": [5]}),
        ("no least softening", {"least": [0.0], "edge": [0.502]}),
        ("a small sun and no least softening", {"least": [0.0], "reach": [0.004], "edge": [0.50033]}),
        ("a receiver at the far plane: its plane runs past the cleared texels", {
            "reference": [0.99], "slope": [0.0, 3.0], "card": [0.8], "edge": [0.505]}),
        ("a low wall beside the receiver lies outside its own cone", {"edge": [2.0], "wall_edge": [0.512]}),
        ("under a card's edge no light leaks through a low roof", {"edge": [0.495], "wall_edge": [0.0]}),
        ("nor at the edge itself", {"edge": [0.5002], "wall_edge": [0.0], "wall": [0.58]}),
        ("in a card's penumbra a low wall takes no further light", {"edge": [0.503], "wall_edge": [0.508]}),
        ("in a card's penumbra a high wall takes its share", {"edge": [0.503], "wall_edge": [0.508], "wall": [0.42]}),
    ]
    draw = Draw(21)
    for index in range(4):
        angle = draw.direction()
        normal = unit(angle[0], angle[1])
        middle = 0.5 * (normal[0] + normal[1])
        rows.append((f"seeded edge {index}", {
            "edge_normal": normal, "edge": [middle + draw.num(-0.018, 0.018)], "card": [draw.num(0.2, 0.5)],
            "slope": draw.nums(-0.5, 0.5, 2), "reach": [draw.num(0.03, 0.12)], "radius": [draw.whole(0, 6)]}))
    return merged(base, rows)


def evaluate_sun_disk(i: Values) -> dict[str, list[float]]:
    return {
        "unit_disk_point": flat(ss.unit_disk_point(sm.Vec(*i["u"]))),
        "sun_disk_direction": flat(ss.sun_disk_direction(sm.vec3(i["l"]), one(i, "tan_radius"), sm.Vec(*i["at"]))),
        "sun_ray_count": [ss.sun_ray_count(one(i, "tan_radius"))],
        "sun_ray_point": flat(ss.sun_ray_point(word(i, "index"), one(i, "turn"))),
        "sun_rays_agree": [int(ss.sun_rays_agree(word(i, "traced"), word(i, "lit")))],
    }


def sun_disk_cases() -> list[tuple[str, Values]]:
    base: Values = {
        "u": [0.36, 0.125], "l": unit(0.5, 0.8, 0.3), "tan_radius": [math.tan(math.radians(0.265))], "at": [0.6, -0.5],
        "index": [0], "turn": [0.0], "traced": [5], "lit": [5],
    }
    rows: list[tuple[str, Values]] = [
        ("the real sun, and a point that sees all of it", {}),
        ("a point that sees none of it", {"lit": [0], "index": [1]}),
        ("rays that split call for the rest", {"lit": [3], "index": [2]}),
        ("a rim that sees all may ring a small caster", {"traced": [4], "lit": [4], "index": [3]}),
        ("a rim that sees none may ring a small gap", {"traced": [4], "lit": [0], "index": [4]}),
        ("past the first five every ray counts", {"traced": [6], "lit": [0], "index": [7]}),
        ("a hard sun takes one ray along its direction", {"tan_radius": [0.0], "traced": [1], "lit": [1]}),
        ("the sun overhead", {"l": [0.0, 1.0, 0.0], "index": [15], "turn": [0.99]}),
        ("a sun along -z takes the other basis", {"l": unit(0.1, 0.2, -1.0), "index": [9], "turn": [0.5]}),
        ("the disk's middle", {"u": [0.0, 0.4], "at": [0.0, 0.0], "index": [5], "turn": [0.25]}),
        ("the disk's rim", {"u": [1.0, 0.75], "at": [0.0, 1.0], "index": [6], "turn": [0.75]}),
        ("a sun of 10 degrees", {"tan_radius": [math.tan(math.radians(5.0))], "at": [-0.8, 0.6], "index": [12]}),
    ]
    draw = Draw(22)
    for index in range(4):
        rows.append((f"seeded ray {index}", {
            "u": draw.nums(0.0, 1.0, 2), "l": draw.direction(), "tan_radius": [draw.num(0.001, 0.08)],
            "at": draw.nums(-0.7, 0.7, 2), "index": [draw.whole(0, 16)], "turn": [draw.num(0.0, 1.0)]}))
    return merged(base, rows)


MODULES = [
    Module("soft_shadow", ports("uv:2 texel reference slope:2 reach least edge_normal:2 edge card wall_edge wall radius/i32"), [
        out("golden_turn", 2, SMOOTH), out("pcf_disk_radius", 1, SMOOTH), out("soft_visibility", 1, CHAINED),
    ], evaluate_soft_shadow, soft_shadow_cases(), {
        "nothing blocks past the far plane", "a blocker outside its cone", "a blocker inside its cone", "no blocker",
        "the penumbra sets the disk", "the least disk", "a blocker whose cone falls short of the tap",
        "covered", "at a cover's edge", "in the open"}),
    Module("sun_disk", ports("u:2 l:3 tan_radius at:2 index/u32 turn traced/u32 lit/u32"), [
        out("unit_disk_point", 2, SMOOTH), out("sun_disk_direction", 3, SMOOTH), out("sun_ray_count", 1),
        out("sun_ray_point", 2, (3e-5, 0.0)), out("sun_rays_agree", 1),
    ], evaluate_sun_disk, sun_disk_cases(), {"a ray near the rim", "a ray inside the disk"}),
]
