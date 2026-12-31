"""The f64 model of debug_view.slang: the colour each debug view shows of a surface."""
from dataclasses import dataclass

from shader_model import Real, Vec, each, rmax, saturate, visit
from shader_model_post import srgb_to_linear

BASE_COLOR, NORMAL, ROUGHNESS, METALLIC, EMISSIVE, OCCLUSION, REFLECTANCE, DEPTH, CASCADES, WIREFRAME = range(1, 11)
WIRE_FACE = (0.125, 0.125, 0.125)
CASCADE_CODES = {0: (1.0, 0.25, 0.25), 1: (0.25, 1.0, 0.25), 2: (0.25, 0.25, 1.0)}


@dataclass
class Surface:
    """What a view reads of surface_lighting.slang's SurfacePoint."""

    n: Vec
    albedo: Vec
    metallic: Real
    roughness: Real
    occlusion: Real
    emissive: Vec
    dielectric: Vec


def debug_code(value: Vec) -> Vec:
    return srgb_to_linear(each(saturate, value))


def debug_nearness(view_depth: Real, reach: Real) -> Real:
    return saturate(1.0 - view_depth / rmax(reach, 1e-6))


def debug_cascade_code(cascade: int) -> Vec:
    return Vec(*CASCADE_CODES.get(cascade, (0.5, 0.5, 0.5)))


def debug_view_color(view: int, s: Surface, view_depth: Real, reach: Real, cascade: int) -> Vec:
    light = {BASE_COLOR: s.albedo, EMISSIVE: s.emissive, REFLECTANCE: s.dielectric.xyz}
    if view in light:
        visit("shown as light")
        return each(saturate, light[view])
    visit("shown as a code")
    shares = {ROUGHNESS: s.roughness, METALLIC: s.metallic, OCCLUSION: s.occlusion, DEPTH: debug_nearness(view_depth, reach)}
    if view in shares:
        return debug_code(Vec(*[shares[view]] * 3))
    codes = {NORMAL: s.n * 0.5 + 0.5, CASCADES: debug_cascade_code(cascade)}
    return debug_code(codes.get(view, Vec(*WIRE_FACE)))
