"""hdr_display's cases and evaluation for generate-shader-vectors.py."""
import shader_model as sm
import shader_model_hdr_display as hd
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
)


def evaluate_hdr_display(i: Values) -> dict[str, list[float]]:
    return {
        "hdr_highlights": flat(hd.hdr_highlights(sm.vec3(i["mapped"]), one(i, "peak"))),
        "hdr_surface": flat(hd.hdr_surface(sm.vec3(i["encoded"]), sm.vec3(i["ui"]), one(i, "coverage"), one(i, "white"))),
    }


def hdr_display_cases() -> list[tuple[str, Values]]:
    base: Values = {"mapped": [0.9, 0.7, 0.3], "peak": [4.926], "encoded": [0.8, 0.5, 0.2], "ui": [0.05, 0.1, 0.15],
                    "coverage": [0.5], "white": [2.5375]}
    rows: list[tuple[str, Values]] = [
        ("a warm highlight", {}),
        ("a peak of paper white is SDR", {"peak": [1.0]}),
        ("below the knee nothing changes", {"mapped": [0.3, 0.49, 0.1]}),
        ("just above the knee", {"mapped": [0.51, 0.51, 0.51]}),
        ("SDR's white is the peak", {"mapped": [1.0, 1.0, 1.0]}),
        ("a table's colour above 1 stops at the peak", {"mapped": [1.2, 0.4, 0.4]}),
        ("a saturated highlight keeps its hue", {"mapped": [0.95, 0.05, 0.02]}),
        ("black", {"mapped": [0.0, 0.0, 0.0], "encoded": [0.0, 0.0, 0.0], "ui": [0.0, 0.0, 0.0], "coverage": [0.0]}),
        ("no editor", {"ui": [0.0, 0.0, 0.0], "coverage": [0.0]}),
        ("a panel hides the picture", {"ui": [0.1, 0.11, 0.13], "coverage": [1.0], "encoded": [2.1, 1.9, 1.4]}),
        ("a highlight's code above 1", {"encoded": [2.1, 1.9, 1.4], "ui": [0.0, 0.0, 0.0], "coverage": [0.0]}),
        ("a surface that takes codes", {"white": [0.0], "encoded": [1.7, 0.9, 0.4]}),
    ]
    draw = Draw(307)
    rows += [(f"seeded picture {index}", {
        "mapped": draw.nums(0.0, 1.0), "peak": [draw.num(1.5, 12.0)], "encoded": draw.nums(0.0, 2.5),
        "ui": draw.nums(0.0, 0.3), "coverage": [draw.num(0.3, 1.0)], "white": [draw.num(1.0, 6.25)]})
        for index in range(6)]
    return merged(base, rows)


MODULES = [
    Module("hdr_display", ports("mapped:3 peak encoded:3 ui:3 coverage white"), [
        out("hdr_highlights", 3, CHAINED), out("hdr_surface", 3, CHAINED),
    ], evaluate_hdr_display, hdr_display_cases(), {
        "the SDR picture", "a highlight", "the peak", "a surface of codes", "a linear surface"}),
]
