"""The f64 model of vertex_pose.slang: a vertex under its joints' weighted matrices."""
from collections.abc import Sequence

from shader_model import (
    Real,
    Vec,
    below,
    dot,
    mirror_sign,
    normal_transform,
    normalize_or,
    visit,
)

UNWEIGHTED = 1e-4


def weight_sum(weights: Vec) -> Real:
    return dot(weights, Vec(1.0, 1.0, 1.0, 1.0))


def is_weighted(weights: Vec) -> bool:
    if below(Real(UNWEIGHTED), weight_sum(weights), "the unweighted sum"):
        return True
    visit("unweighted")
    return False


def blend_joints(joints: Sequence[Sequence[Vec]], w: Vec) -> list[Vec]:
    scale = 1.0 / weight_sum(w)
    return [
        (joints[0][row] * w.x + joints[1][row] * w.y + joints[2][row] * w.z + joints[3][row] * w.w) * scale
        for row in range(4)
    ]


def apply(m: Sequence[Vec], v: Vec) -> Vec:
    return Vec(dot(m[0], v), dot(m[1], v), dot(m[2], v))


def posed_normal(m: Sequence[Vec], normal: Vec) -> Vec:
    return normalize_or(apply(normal_transform(m), normal), Vec(0.0, 0.0, 0.0))


def posed_tangent(m: Sequence[Vec], tangent: Vec) -> Vec:
    t = normalize_or(apply(m, tangent.xyz), Vec(0.0, 0.0, 0.0))
    return Vec(t.x, t.y, t.z, tangent.w * mirror_sign(m))


def shows_front(wound_front: bool, unsure: bool, normal: Vec, to_viewer: Vec) -> bool:
    if not unsure:
        return wound_front
    visit("told by its normal")
    return not below(dot(normal, to_viewer), 0.0, "the side a normal shows")
