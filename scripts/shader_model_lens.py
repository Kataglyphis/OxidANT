"""The reference model of common/thin_lens.slang."""
from collections.abc import Sequence

from shader_model import Real, Vec, camera_ray, cross, dot, normalize
from shader_model_clouds import abs_
from shader_model_shadow import unit_disk_point


def thin_lens_ray(clip_to_world: Sequence[Vec], ndc: Vec, radius: Real, focus: Real, u: Vec) -> tuple[Vec, Vec, Real]:
    """Through the lens point and the pinhole ray's point on the focus plane, to the far plane."""
    origin, direction, length = camera_ray(clip_to_world, ndc)
    right = normalize(camera_ray(clip_to_world, Vec(1.0, 0.0))[0] - camera_ray(clip_to_world, Vec(-1.0, 0.0))[0])
    up = normalize(camera_ray(clip_to_world, Vec(0.0, 1.0))[0] - camera_ray(clip_to_world, Vec(0.0, -1.0))[0])
    axis = cross(right, up)
    at = unit_disk_point(u) * radius
    start = origin + right * at.x + up * at.y
    along = abs_(dot(direction, axis))
    sharp = origin + direction * (focus / along)
    through = normalize(sharp - start)
    return start, through, length * along / abs_(dot(through, axis))
