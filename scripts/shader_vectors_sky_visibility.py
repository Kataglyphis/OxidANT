"""sky_visibility's cases and evaluation for generate-shader-vectors.py."""
import math

import shader_model as sm
import shader_model_sky_visibility as sv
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
)

GRID = ("across", "up", "along", "extent_cell")


def unit(x: float, y: float, z: float) -> list[float]:
    length = math.sqrt(x * x + y * y + z * z)
    return [x / length, y / length, z / length]


def rows(low: list[float], extent: list[float], turn: float) -> Values:
    """The grid from `low` over `extent`, turned about up in the world."""
    c, s = math.cos(turn), math.sin(turn)
    axes = [[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]]
    placed = [[a / edge for a in axis] + [-start / edge] for axis, start, edge in zip(axes, low, extent, strict=True)]
    return {"across": placed[0], "up": placed[1], "along": placed[2]}


def evaluate_sky_visibility(i: Values) -> dict[str, list[float]]:
    base, grid = sm.Vec(*i["base"]), [sm.Vec(*i[name]) for name in ("across", "up", "along")]
    n, v, roughness = sm.vec3(i["n"]), sm.vec3(i["v"]), one(i, "roughness")
    diffuse, mirror = sv.sky_seen(base, grid, sm.Vec(*i["extent_cell"]), sm.vec3(i["position"]), n, v, roughness)
    return {
        "sky_all_seen.diffuse": [1.0, 1.0, 0.0],
        "sky_all_seen.mirror": [1.0, 1.0, 0.0],
        "sky_mean_height": flat(sv.sky_mean_height(n.y)),
        "sky_shares": flat(sv.sky_shares(base, grid[0], grid[1], n, sv.abs_(n.y), roughness)),
        "sky_seen.diffuse": flat(diffuse),
        "sky_seen.mirror": flat(mirror),
        **{f"sky_grid.{name}": list(i[name]) for name in GRID},
    }


def sky_visibility_cases() -> list[tuple[str, Values]]:
    extent = [8.0, 4.0, 10.0]
    base: Values = {
        "base": [0.5, 0.1, -0.2, 0.15], **rows([-4.0, 0.0, -5.0], extent, 0.0), "extent_cell": [*extent, 0.5],
        "position": [1.0, 1.5, 2.0], "n": [0.0, 1.0, 0.0], "v": unit(0.3, 0.8, 0.5), "roughness": [0.5],
    }
    cases: list[tuple[str, Values]] = [
        ("a floor inside the grid", {}),
        ("without a grid all of the sky is seen", {"extent_cell": [*extent, 0.0]}),
        ("a wall", {"n": [1.0, 0.0, 0.0], "v": unit(0.9, 0.2, 0.3)}),
        ("a ceiling", {"n": [0.0, -1.0, 0.0], "v": unit(0.2, -0.9, 0.1)}),
        ("a mirror's shares follow its direction whole", {"roughness": [0.0]}),
        ("a rough surface's mirror direction spreads as its diffuse light", {"roughness": [1.0]}),
        ("at the near end the lookup keeps to its part", {"position": [1.0, 1.5, -5.2]}),
        ("at the far end the lookup keeps to its part", {"position": [1.0, 1.5, 5.1]}),
        ("a grid turned with its model", {**rows([-4.0, 0.0, -5.0], extent, 0.7), "n": unit(0.6, 0.2, -0.5)}),
        ("shares below none are none", {"base": [-1.5, 0.0, 0.0, 0.0]}),
        ("shares above all are all", {"base": [2.5, 0.0, 0.0, 0.0]}),
    ]
    draw = Draw(307)
    for index in range(7):
        n = unit(*draw.nums(-1.0, 1.0))
        across = [a + b for a, b in zip(n, draw.nums(-0.6, 0.6), strict=True)]
        cases.append((f"seeded place {index}", {
            "base": [draw.num(0.2, 0.7), *draw.nums(-0.3, 0.3)], **rows([-4.0, 0.0, -5.0], extent, draw.num(-3.0, 3.0)),
            "position": [draw.num(-3.0, 3.0), draw.num(0.5, 3.5), draw.num(-2.0, 2.0)], "n": n,
            "v": unit(across[0], across[1], across[2]), "roughness": [draw.num(0.0, 1.0)]}))
    return merged(base, cases)


MODULES = [
    Module("sky_visibility", ports(
        "base:4 across:4 up:4 along:4 extent_cell:4 position:3 n:3 v:3 roughness"), [
        out("sky_all_seen.diffuse", 3, SMOOTH), out("sky_all_seen.mirror", 3, SMOOTH), out("sky_mean_height", 1, SMOOTH),
        out("sky_shares", 3, SMOOTH), out("sky_seen.diffuse", 3, CHAINED), out("sky_seen.mirror", 3, CHAINED),
        *(out(f"sky_grid.{name}", 4, SMOOTH) for name in GRID),
    ], evaluate_sky_visibility, sky_visibility_cases(), {"no grid", "near rim", "far rim"}),
]
