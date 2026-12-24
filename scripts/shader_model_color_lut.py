"""The f64 model of color_lut.slang: a colour between the colours of a cube, over test kernel's BentTable."""
import itertools

from shader_model import Real, Vec, linear_to_srgb, saturate, visit
from shader_model_post import srgb_to_linear


def texel(size: int, at: tuple[int, ...]) -> Vec:
    c = Vec(*(float(i) for i in at)) / float(size - 1)
    return c * c * 0.75 + c.zxy * 0.25


def lut_color(size: int, encoded: Vec) -> Vec:
    """The blend along the shortest way from the cell's darkest corner to its brightest, the furthest axis first."""
    at = [saturate(c) * float(size - 1) for c in encoded.c]
    cell = [min(int(c.v), size - 2) for c in at]
    inside = [c - float(i) for c, i in zip(at, cell, strict=True)]
    # Equal shares meet at the same colour, whichever goes first: no branch margin.
    order = min(itertools.permutations(range(3)), key=lambda axes: [-inside[axis].v for axis in axes])
    visit("axes " + "".join("rgb"[axis] for axis in order))
    shares = [Real(1.0), *(inside[axis] for axis in order), Real(0.0)]
    corner, total = list(cell), Vec(0.0, 0.0, 0.0)
    for step, axis in enumerate([*order, None]):
        total = total + texel(size, tuple(corner)) * (shares[step] - shares[step + 1])
        if axis is not None:
            corner[axis] += 1
    return total


def graded(size: int, strength: Real, display: Vec) -> Vec:
    if size < 2 or strength.v <= 0.0:
        visit("no grade")
        return display
    visit("a grade")
    encoded = linear_to_srgb(display)
    mixed = encoded + (lut_color(size, encoded) - encoded) * strength
    return srgb_to_linear(Vec(*(saturate(c) for c in mixed.c)))
