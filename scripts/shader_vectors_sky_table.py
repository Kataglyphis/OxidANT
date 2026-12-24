"""sky_table's cases and evaluation for generate-shader-vectors.py."""
import shader_model as sm
import shader_model_sky_table as st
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


def evaluate_sky_table(i: Values) -> dict[str, list[float]]:
    table = st.stepped_table(word(i, "edge"), one(i, "yaw"))
    uv = sm.Vec(*i["uv"])
    looked = st.cube_direction(word(i, "face"), uv)
    face, place = st.cube_place(sm.vec3(i["dir"]))
    drawn, pdf = sm.Vec(0.0, 0.0, 0.0), sm.Real(0.0)
    if table.edge > 0:
        drawn, pdf = st.draw_sky(table, sm.Vec(*i["pick"]), sm.Vec(*i["within"]))
    return {
        "cube_direction": flat(looked),
        "cube_place.back_face": [word(i, "face")],
        "cube_place.back_uv": flat(uv),
        "cube_place.face": [face],
        "cube_place.uv": flat(place),
        "sky_cell_density": flat(st.sky_cell_density(one(i, "share"), uv)),
        "sky_table_pdf": flat(st.sky_table_pdf(table, sm.vec3(i["dir"]))),
        "draw_sky.direction": flat(drawn),
        "draw_sky.pdf": flat(pdf),
        "sky_table_pdf.of_the_draw": flat(pdf),
    }


def sky_table_cases() -> list[tuple[str, Values]]:
    base: Values = {"edge": [4], "yaw": [0.0], "dir": unit(0.2, 0.9, -0.3), "face": [2], "uv": [0.3, 0.6], "share": [1.0],
                    "pick": [0.4, 0.3], "within": [0.25, 0.7]}
    axes = [("+x", [0.9, 0.2, -0.3]), ("-x", [-0.9, 0.2, -0.3]), ("+y", [0.1, 0.9, 0.3]), ("-y", [0.1, -0.9, 0.3]),
            ("+z", [0.3, -0.2, 0.9]), ("-z", [0.3, -0.2, -0.9])]
    rows: list[tuple[str, Values]] = [
        (f"a look along {name} finds its face", {"dir": unit(*d), "face": [face], "pick": [(face + 0.37) / 6.0, 0.9]})
        for face, (name, d) in enumerate(axes)
    ]
    rows += [
        ("no table draws nothing", {"edge": [0]}),
        ("a cell that keeps every draw", {"pick": [4.5 / 96.0, 0.97]}),
        ("a cell that keeps none", {"pick": [5.5 / 96.0, 0.02]}),
        ("a cell that passes this draw on", {"pick": [6.5 / 96.0, 0.6]}),
        ("a face's corner is seen smallest, so drawn densest", {"uv": [0.001, 0.999], "share": [3.0]}),
        ("the middle of a face", {"uv": [0.5, 0.5]}),
        ("a turned sky", {"yaw": [1.1]}),
        ("a sky turned the other way", {"yaw": [-2.6], "dir": unit(-0.7, -0.2, 0.4)}),
        ("one cell a face", {"edge": [1], "pick": [0.7, 0.1]}),
        ("as many cells as the renderers' table has", {"edge": [64], "pick": [9001.5 / 24576.0, 0.4]}),
    ]
    draw = Draw(117)
    rows += [(f"seeded draw {index}", {
        "edge": [draw.whole(2, 17)], "yaw": [draw.num(-3.1, 3.1)], "dir": draw.direction(), "face": [index % 6],
        "uv": draw.nums(0.02, 0.98, 2), "share": [draw.num(0.0, 50.0)], "pick": draw.nums(0.0, 1.0, 2),
        "within": draw.nums(0.1, 0.9, 2),
    }) for index in range(8)]
    return merged(base, rows)


MODULES = [
    Module("sky_table", ports("edge/u32 yaw dir:3 face/u32 uv:2 share pick:2 within:2"), [
        out("cube_direction", 3, SMOOTH), out("cube_place.back_face", 1), out("cube_place.back_uv", 2, SMOOTH),
        out("cube_place.face", 1), out("cube_place.uv", 2, SMOOTH), out("sky_cell_density", 1, SMOOTH),
        out("sky_table_pdf", 1, CHAINED), out("draw_sky.direction", 3, CHAINED), out("draw_sky.pdf", 1, CHAINED),
        out("sky_table_pdf.of_the_draw", 1, CHAINED),
    ], evaluate_sky_table, sky_table_cases(), {
        "no sky table", "the cell keeps the draw", "another cell gets the draw"}),
]
