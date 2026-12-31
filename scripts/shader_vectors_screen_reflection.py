"""screen_reflection's cases and evaluation for generate-shader-vectors.py: a wall that faces the camera on a floor."""
import shader_model as sm
import shader_model_screen_reflection as sr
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

# A camera one unit over the floor that looks along -z, a tangent of a half up and down; depth reversed, clip y down.
NEAR, FAR, HEIGHT = 0.1, 100.0, 1.0
SIZE = (64, 36)
SPAN = (2.0 * SIZE[1] / SIZE[0], 2.0)
SLOPE, OFFSET = NEAR / (FAR - NEAR), NEAR * FAR / (FAR - NEAR)
INFINITY = -SLOPE
# The wall's distance and its sides there: from -0.8 to 0.9 across, from the floor up to 0.3 under the eye.
WALL = (6.0, -0.8, 0.9, -0.3)


def clip(point: list[float], w: float = 1.0) -> list[float]:
    x, y, z = point[0], point[1] - HEIGHT * w, point[2]
    return [SPAN[0] * x, -SPAN[1] * y, SLOPE * z + OFFSET * w, -z]


def world_rows() -> Values:
    """The inverse of that camera's view and projection."""
    return {
        "inv0": [1.0 / SPAN[0], 0.0, 0.0, 0.0],
        "inv1": [0.0, -1.0 / SPAN[1], HEIGHT / OFFSET, HEIGHT * SLOPE / OFFSET],
        "inv2": [0.0, 0.0, 0.0, -1.0],
        "inv3": [0.0, 0.0, 1.0 / OFFSET, SLOPE / OFFSET],
    }


def ray(point: list[float], way: list[float]) -> Values:
    return {"from": clip(point), "way": clip(way, 0.0), "position": point}


def mirrored(point: list[float], normal: list[float]) -> Values:
    """The ray a mirror at `point` sends on from the eye, and the mirror's plane."""
    seen = unit(point[0], point[1] - HEIGHT, point[2])
    along = 2.0 * sum(a * b for a, b in zip(seen, normal, strict=True))
    return {**ray(point, [a - along * b for a, b in zip(seen, normal, strict=True)]), "normal": normal}


def picture(size: tuple[int, int] = SIZE) -> Values:
    far, left, right, top = WALL
    across = [int((SPAN[0] * x / far * 0.5 + 0.5) * size[0]) for x in (left, right)]
    down = [int((-SPAN[1] * y / far * 0.5 + 0.5) * size[1]) for y in (top, -HEIGHT)]
    # A floor's depth is a line over the rows; the horizon lies in the middle.
    return {
        "size": [*size], "floor": [INFINITY - OFFSET / (HEIGHT * SPAN[1]), 2.0 * OFFSET / (HEIGHT * SPAN[1] * size[1])],
        "wall_lo": [across[0], down[0]], "wall_hi": [across[1], down[1]], "wall": [INFINITY + OFFSET / far]}


def depths(i: Values, size: sr.Pixel) -> sr.Depths:
    def nearest(texel: sr.Pixel, level: int) -> sm.Real:
        count = sr.ssr_level_size(size, level)
        low = [t << level for t in texel]
        high = [side if t + 1 >= n else (t + 1) << level for t, n, side in zip(texel, count, size, strict=True)]
        floor = sm.real(i["floor"][1]) * (float(high[1]) - 0.5) + i["floor"][0]
        meets = all(low[k] < i["wall_hi"][k] and high[k] > i["wall_lo"][k] for k in range(2))
        return sm.rmax(sm.rmax(floor, one(i, "wall") if meets else 0.0), 0.0)

    return nearest


def evaluate(i: Values) -> dict[str, list[float]]:
    size, level = (int(i["size"][0]), int(i["size"][1])), word(i, "level")
    texel, under = (int(i["texel"][0]), int(i["texel"][1])), max(level - 1, 0)
    found = sr.ssr_ray(sm.Vec(*i["from"]), sm.Vec(*i["way"]), size)
    plane = sr.ssr_plane([sm.Vec(*i[f"inv{k}"]) for k in range(4)], sm.vec3(i["position"]), sm.vec3(i["normal"]))
    place, share = sr.ssr_march(
        depths(i, size), size, word(i, "levels"), found, plane, one(i, "infinity"), word(i, "steps"))
    uv, along = sm.Vec(*i["uv"]), one(i, "along")
    return {
        "ssr_level_size": flat(*sr.ssr_level_size(size, level)),
        "ssr_last_source": flat(
            *sr.ssr_last_source(texel, sr.ssr_level_size(size, level), sr.ssr_level_size(size, under))),
        "ssr_way": flat(sr.ssr_way(one(i, "border"), found.start.x, found.step.x)),
        "ssr_ray.start": flat(found.start),
        "ssr_ray.step": flat(found.step),
        "ssr_ray.reach": flat(found.reach),
        "ssr_texel": flat(*sr.ssr_texel(found, along, size, level)),
        "ssr_leaves": flat(sr.ssr_leaves(found, sr.ssr_texel(found, along, size, level), size, level)),
        "ssr_plane": flat(plane),
        "ssr_rise": flat(sr.ssr_rise(plane, uv, one(i, "wall"))),
        "ssr_back": flat(sr.ssr_back(one(i, "wall"), one(i, "infinity"))),
        "ssr_march.place": flat(place),
        "ssr_march.share": flat(share),
        "ssr_roughness_share": flat(sr.ssr_roughness_share(one(i, "roughness"), one(i, "limit"))),
        "ssr_hit_share": flat(sr.ssr_hit_share(uv, one(i, "facing"))),
        "ssr_level": flat(sr.ssr_level(one(i, "roughness"), one(i, "run"), one(i, "pixel"))),
    }


UP, LEFT = [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]


def cases() -> list[tuple[str, Values]]:
    base: Values = {
        **world_rows(), **picture(), **mirrored([0.13, 0.0, -4.1], UP), "infinity": [INFINITY], "levels": [7],
        "steps": [96], "level": [2], "texel": [3, 5], "along": [2.3], "border": [40.0], "uv": [0.31, 0.44],
        "facing": [0.7], "roughness": [0.2], "limit": [0.4], "run": [2.1], "pixel": [0.05]}
    rows: list[tuple[str, Values]] = [
        ("the floor mirrors the wall", {}),
        ("the floor mirrors the wall's foot", mirrored([0.31, 0.0, -5.21], UP)),
        ("the ray leaves the picture over the wall", {**mirrored([0.13, 0.0, -1.71], UP), "along": [3.1]}),
        ("the ray vanishes in the distance beside the wall", mirrored([2.07, 0.0, -4.13], UP)),
        ("a mirror that sends the ray back to the eye", {
            **ray([0.37, 1.21, -4.0], unit(-0.37, -0.21, 4.0)), "normal": unit(-0.37, -0.21, 4.0), "along": [0.0]}),
        ("a ray that comes up to the eye's side", {
            **ray([0.4, 0.9, -3.0], unit(-0.47, 0.14, 2.9)), "normal": [0.0, 0.0, 1.0]}),
        ("a ray that grazes the floor it leaves", {**ray([0.9, 0.0, -5.0], unit(-0.9, 0.004, 0.3)), "normal": UP}),
        ("a ray far behind the wall comes out on its other side", {
            **ray([2.4, 0.6, -9.0], unit(-1.0, 0.021, 0.07)), "normal": LEFT}),
        ("a ray just behind the wall meets it in part", {
            **ray([1.4, 0.55, -6.1], unit(-1.0, 0.003, 0.0)), "normal": LEFT}),
        ("a ray along a row of the picture", {
            **ray([2.0, 0.61, -5.0], [-1.0, 0.0, 0.0]), "normal": LEFT, "along": [1.7]}),
        ("a ray into the wall from its side", {**ray([2.4, 0.4, -4.5], unit(-0.7, 0.02, -0.5)), "normal": LEFT}),
        ("too few steps to get to the wall", {"steps": [3]}),
        ("without a pyramid", {"levels": [1], "level": [0]}),
        ("a grazing floor mirrors nothing but itself", {**mirrored([0.4, 0.0, -30.0], UP), "along": [0.6]}),
        ("a picture with odd sides", {
            **picture((61, 35)), **mirrored([-0.21, 0.0, -4.4], UP), "level": [3], "texel": [6, 3], "levels": [6]}),
        ("the last level's one texel", {"level": [6], "texel": [0, 0]}),
        ("a hit at the picture's edge", {"uv": [0.03, 0.5], "facing": [0.9]}),
        ("a hit on a side that turns away", {"uv": [0.5, 0.5], "facing": [0.05]}),
        ("a hit from behind", {"uv": [0.5, 0.96], "facing": [-0.4]}),
        ("as smooth as glass", {"roughness": [0.0]}),
        ("a roughness in the fade", {"roughness": [0.35], "run": [7.0]}),
        ("a roughness past the limit", {"roughness": [0.6], "run": [0.02]}),
        ("no roughness allowed", {"roughness": [0.0], "limit": [0.0], "pixel": [0.0]}),
    ]
    draw = Draw(1512)
    for index in range(10):
        point = [draw.num(-2.0, 2.0), 0.0, draw.num(-5.5, -3.0)]
        rows.append((f"seeded mirror {index}", {
            **mirrored(point, unit(draw.num(-0.2, 0.2), 1.0, draw.num(-0.2, 0.2))),
            "level": [draw.whole(0, 6)], "texel": [0, draw.whole(0, 2)], "along": [draw.num(0.3, 6.0)],
            "uv": draw.nums(0.02, 0.98, 2), "facing": [draw.num(-0.1, 1.0)], "roughness": [draw.num(0.0, 0.6)],
            "run": [draw.num(0.1, 9.0)], "pixel": [draw.num(0.001, 0.1)]}))
    return merged(base, rows)


# In pixels: a ray's end lies far off where it runs along the view.
PLACE = (2e-3, 1e-4)
MODULES = [
    Module("screen_reflection", ports(
        "from:4 way:4 inv0:4 inv1:4 inv2:4 inv3:4 position:3 normal:3 infinity size:2/i32 floor:2 wall_lo:2/i32 "
        "wall_hi:2/i32 wall levels/i32 steps/i32 level/i32 texel:2/i32 along border uv:2 facing roughness limit run "
        "pixel"), [
        out("ssr_level_size", 2), out("ssr_last_source", 2), out("ssr_way", 1, PLACE), out("ssr_ray.start", 3, PLACE),
        out("ssr_ray.step", 3, CHAINED), out("ssr_ray.reach", 1, PLACE), out("ssr_texel", 2), out("ssr_leaves", 1, PLACE),
        out("ssr_plane", 4, CHAINED), out("ssr_rise", 1, CHAINED), out("ssr_back", 1, CHAINED),
        out("ssr_march.place", 3, PLACE), out("ssr_march.share", 1, (2e-3, 0.0)), out("ssr_roughness_share", 1, CHAINED),
        out("ssr_hit_share", 1, CHAINED), out("ssr_level", 1, CHAINED),
    ], evaluate, cases(), {
        "an odd side's last texel", "along a side", "a ray along the view", "to the near plane", "into the distance",
        "to the picture's border", "the sky", "a hit", "just behind", "the mirror itself", "behind", "no steps left"}),
]
