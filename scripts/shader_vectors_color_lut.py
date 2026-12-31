"""color_lut's cases and evaluation for generate-shader-vectors.py."""
import itertools

import shader_model as sm
import shader_model_color_lut as sl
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
    word,
)


def evaluate_color_lut(i: Values) -> dict[str, list[float]]:
    size = word(i, "size")
    return {
        "lut_color": flat(sl.lut_color(max(size, 2), sm.vec3(i["encoded"]))),
        "graded": flat(sl.graded(size, one(i, "strength"), sm.vec3(i["display"]))),
    }


def color_lut_cases() -> list[tuple[str, Values]]:
    base: Values = {"size": [17], "encoded": [0.31, 0.62, 0.17], "strength": [1.0], "display": [0.2, 0.45, 0.08]}
    rows: list[tuple[str, Values]] = [
        ("a colour inside a cell", {}),
        ("half the grade", {"strength": [0.5]}),
        ("no strength changes nothing", {"strength": [0.0]}),
        ("no table changes nothing", {"size": [0]}),
        ("black", {"encoded": [0.0, 0.0, 0.0], "display": [0.0, 0.0, 0.0]}),
        ("white is the last corner of the last cell", {"encoded": [1.0, 1.0, 1.0], "display": [1.0, 1.0, 1.0]}),
        ("grey takes the cell's diagonal", {"encoded": [0.4, 0.4, 0.4], "display": [0.13, 0.13, 0.13]}),
        ("beyond the ends", {"encoded": [-0.5, 1.5, 0.3], "display": [0.0, 1.0, 0.3]}),
        ("the smallest table", {"size": [2]}),
        ("a table of an even size", {"size": [32]}),
        ("the largest table", {"size": [128]}),
    ]
    for shares in itertools.permutations((0.2, 0.5, 0.8)):
        # The third cell of eight a side, met by each order of the axes.
        rows.append((f"inside a cell at {shares}", {"size": [9], "encoded": [(2.0 + share) / 8.0 for share in shares]}))
    draw = Draw(211)
    rows += [(f"seeded colour {index}", {
        "size": [draw.whole(2, 65)], "encoded": draw.nums(0.0, 1.0), "strength": [draw.num(0.0, 1.0)],
        "display": draw.nums(0.0, 1.0)}) for index in range(6)]
    return merged(base, rows)


MODULES = [
    Module("color_lut", ports("size/i32 encoded:3 strength display:3"), [
        out("lut_color", 3, CHAINED), out("graded", 3, CHAINED),
    ], evaluate_color_lut, color_lut_cases(), {
        "no grade", "a grade", "axes rgb", "axes rbg", "axes grb", "axes gbr", "axes brg", "axes bgr"}),
]
