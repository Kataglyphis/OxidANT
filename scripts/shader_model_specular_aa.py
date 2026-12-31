"""The f64 model of specular_aa.slang: the roughness that also spans a pixel's normals."""
from shader_model import Real, Vec, below, dot, real, saturate, sqrt, visit

VARIANCE = 0.25
LIMIT = 0.18


def roughness_over_pixel(roughness: Real, across: Vec, down: Vec) -> Real:
    widened = 2.0 * (VARIANCE * (dot(across, across) + dot(down, down)))
    held = not below(widened, LIMIT, "the most a lobe is widened")
    visit("held to the limit" if held else "widened by its normals")
    alpha = roughness * roughness
    return sqrt(sqrt(saturate(alpha * alpha + (real(LIMIT) if held else widened))))
