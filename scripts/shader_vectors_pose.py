"""vertex_pose's cases and evaluation for generate-shader-vectors.py."""
import math

import shader_model as sm
import shader_model_pose as sp
from shader_vector_format import (
    CHAINED,
    SMOOTH,
    Draw,
    Module,
    Values,
    flat,
    merged,
    out,
    ports,
    unit,
)


def rows_of(values: list[float]) -> list[sm.Vec]:
    return [sm.Vec(*values[k:k + 4]) for k in range(0, 16, 4)]


def shows(wound_front: bool, i: Values) -> bool:
    return sp.shows_front(wound_front, i["unsure"][0] != 0, sm.vec3(i["normal"]), sm.vec3(i["to_viewer"]))


def evaluate_vertex_pose(i: Values) -> dict[str, list[float]]:
    joints = [rows_of(i[f"joint{k}"]) for k in range(4)]
    weights = sm.Vec(*i["weights"])
    weighted = sp.is_weighted(weights)
    model = sp.blend_joints(joints, weights) if weighted else joints[0]
    linear = [row.xyz for row in model[:3]]
    return {
        "is_weighted": flat(weighted),
        "blend_joints": flat(*model),
        "posed_normal": flat(sp.posed_normal(linear, sm.vec3(i["normal"]))),
        "posed_tangent": flat(sp.posed_tangent(linear, sm.Vec(*i["tangent"]))),
        "front_wound_front": flat(shows(True, i)),
        "back_wound_front": flat(shows(False, i)),
    }


def affine(scale: list[float], degrees: float, offset: list[float]) -> list[float]:
    """Row by row: `scale`, a turn by `degrees` about y, then `offset`."""
    a = math.radians(degrees)
    c, s = math.cos(a), math.sin(a)
    return [
        c * scale[0], 0.0, s * scale[2], offset[0],
        0.0, scale[1], 0.0, offset[1],
        -s * scale[0], 0.0, c * scale[2], offset[2],
        0.0, 0.0, 0.0, 1.0,
    ]


def vertex_pose_cases() -> list[tuple[str, Values]]:
    identity = affine([1.0, 1.0, 1.0], 0.0, [0.0, 0.0, 0.0])
    base: Values = {f"joint{k}": identity for k in range(4)} | {
        "weights": [1.0, 0.0, 0.0, 0.0], "normal": unit(0.3, 0.9, 0.1), "tangent": [1.0, 0.0, 0.0, 1.0],
        "to_viewer": unit(0.2, 0.8, 0.4), "unsure": [0]}
    raised = affine([1.0, 1.0, 1.0], 30.0, [0.0, 2.0, 0.0])
    rows: list[tuple[str, Values]] = [
        ("one joint at rest", {}),
        ("a joint turned by 40 degrees carries the frame", {"joint0": affine([1.0, 1.0, 1.0], 40.0, [1.0, 0.5, -2.0])}),
        ("two joints share a vertex", {"joint1": raised, "weights": [0.5, 0.5, 0.0, 0.0]}),
        ("four joints, each with its share", {
            "joint1": raised, "joint2": affine([1.0, 2.0, 1.0], -20.0, [0.5, 0.0, 0.0]),
            "joint3": affine([0.5, 0.5, 0.5], 75.0, [0.0, 0.0, 3.0]), "weights": [0.1, 0.2, 0.3, 0.4]}),
        ("weights that sum to a half pose as if they summed to 1", {"joint1": raised, "weights": [0.125, 0.375, 0.0, 0.0]}),
        ("no weight at all takes the vertex's own matrix", {"joint1": raised, "weights": [0.0, 0.0, 0.0, 0.0]}),
        ("a non-uniform scale tilts the normal the other way", {"joint0": affine([3.0, 1.0, 0.5], 25.0, [0.0, 0.0, 0.0])}),
        ("a mirroring joint flips the bitangent sign", {"joint0": affine([-1.0, 1.0, 1.0], 10.0, [0.0, 0.0, 0.0])}),
        ("a normal towards the viewer shows the front of an unsure triangle", {"unsure": [1]}),
        ("a normal away from the viewer shows its back", {"unsure": [1], "to_viewer": unit(0.2, -0.8, 0.4)}),
        ("a vertex without a normal keeps none", {"joint0": raised, "normal": [0.0, 0.0, 0.0]}),
        ("a vertex without a tangent keeps none", {"joint0": raised, "tangent": [0.0, 0.0, 0.0, 1.0]}),
    ]
    draw = Draw(61)
    for index in range(4):
        joints: Values = {
            f"joint{k}": affine(draw.nums(0.5, 2.0), draw.num(-40.0, 40.0), draw.nums(-3.0, 3.0)) for k in range(4)}
        rows.append((f"seeded pose {index}", joints | {
            "weights": draw.nums(0.05, 1.0, 4), "normal": draw.direction(),
            "tangent": draw.direction() + [1.0 if index % 2 else -1.0]}))
    return merged(base, rows)


MODULES = [
    Module("vertex_pose", ports("joint0:16 joint1:16 joint2:16 joint3:16 weights:4 normal:3 tangent:4 "
                                "to_viewer:3 unsure/u32"), [
        out("is_weighted", 1), out("blend_joints", 16, SMOOTH), out("posed_normal", 3, CHAINED),
        out("posed_tangent", 4, CHAINED), out("front_wound_front", 1), out("back_wound_front", 1),
    ], evaluate_vertex_pose, vertex_pose_cases(), {"unweighted", "mirrored", "zero vector", "told by its normal"}),
]
