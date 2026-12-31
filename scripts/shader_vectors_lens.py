"""thin_lens's cases and evaluation for generate-shader-vectors.py."""
import shader_model as sm
import shader_model_lens as sl
from shader_vector_format import CHAINED, Module, Values, flat, one, out, ports


def evaluate_thin_lens(i: Values) -> dict[str, list[float]]:
    rows, ndc = [sm.Vec(*i[f"row{k}"]) for k in range(4)], sm.Vec(*i["ndc"])
    origin, direction, length = sl.thin_lens_ray(rows, ndc, one(i, "radius"), one(i, "focus"), sm.Vec(*i["u"]))
    return {
        "thin_lens_ray.origin": flat(origin),
        "thin_lens_ray.direction": flat(direction),
        "thin_lens_ray.length": flat(length),
    }


def module(cameras: list[tuple[str, Values]]) -> Module:
    """One lens for each of camera_ray's cameras."""
    lenses: list[Values] = [
        {"radius": [0.0], "focus": [5.0], "u": [0.7, 0.2]}, {"radius": [0.1], "focus": [5.0], "u": [0.0, 0.0]},
        {"radius": [0.05], "focus": [2.0], "u": [0.9, 0.6]}, {"radius": [0.5], "focus": [20.0], "u": [0.4, 0.35]},
    ]
    names = ("row0", "row1", "row2", "row3", "ndc")
    cases = [(name, {key: values[key] for key in names} | lenses[index % len(lenses)])
             for index, (name, values) in enumerate(cameras)]
    return Module("thin_lens", ports("row0:4 row1:4 row2:4 row3:4 ndc:2 radius focus u:2"), [
        out("thin_lens_ray.origin", 3, CHAINED),
        out("thin_lens_ray.direction", 3, CHAINED), out("thin_lens_ray.length", 1, CHAINED),
    ], evaluate_thin_lens, cases)
