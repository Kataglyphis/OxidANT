"""The f64 model of emitters.slang: points of glowing triangles drawn from two alias tables."""
from collections.abc import Callable
from dataclasses import dataclass

import shader_model_estimator as se
from shader_model import Real, Vec, below, cross, dot, real, rmax, visit
from shader_model_lighting import length

Corners = tuple[Vec, Vec, Vec]
Cell = tuple[Real, int, Real, int]


@dataclass
class Emitters:
    """An IEmitters: a cell is the chance to keep a draw, the cell that gets it otherwise, its share of draws and its item."""

    instances: int
    instance: Callable[[int], Cell]
    triangle: Callable[[int], Cell]
    corners: Callable[[int, int], Corners]


@dataclass
class EmitterPoint:
    instance: int
    triangle: int
    barycentrics: Vec
    position: Vec
    normal: Vec
    density: Real


def stepped_emitters(instances: int, parts: int, corners: Corners) -> Emitters:
    """The SteppedEmitters of emitters_test.slang."""
    second = parts + 1

    def instance(index: int) -> Cell:
        return 0.25 * real(index % 5), (index + 3) % instances, 0.125 * real(index % 4), index % 2 * second

    def triangle(index: int) -> Cell:
        head, count = (0, parts) if index < second else (second, 1)
        if index == head:
            return Real(0.0), 0, Real(0.0), count
        place = index - head - 1
        return 0.25 * real(index % 5), (place + 2) % count, 0.0625 * real(1 + index % 3), 3 * place + 1

    def moved(of: int, part: int) -> Corners:
        step = Vec(0.5 * float(part), float(of), 0.0)
        a, b, c = corners
        return a + step, b + step, c + step

    return Emitters(instances, instance, triangle, moved)


def emitter_span(corners: Corners) -> Vec:
    a, b, c = corners
    return cross(b - a, c - a)


def density_over(chance: Real, span: Vec) -> Real:
    return chance / rmax(0.5 * length(span), 1e-20)


def triangle_point(u: Vec) -> Vec:
    if below(u.x, u.y, "the point against the square's diagonal"):
        visit("the point's other half of the square")
        return Vec(0.5 * u.x, u.y - 0.5 * u.x)
    return Vec(u.x - 0.5 * u.y, 0.5 * u.y)


def kept(cell: Cell, u: Real) -> bool:
    """A chance of exactly 0 or 1 leaves nothing to rounding: no number lies past it."""
    keep = cell[0]
    stays = keep.v == 1.0 or (keep.v > 0.0 and below(u, keep, "the draw against the cell's chance"))
    visit("the emitter keeps the draw" if stays else "another emitter gets the draw")
    return stays


def draw_emitter(table: Emitters, which: Vec, part: Vec, place: Vec) -> EmitterPoint:
    instance = se.drawn_index(which.x, table.instances)
    of_instance = table.instance(instance)
    if not kept(of_instance, which.y):
        instance = of_instance[1]
        of_instance = table.instance(instance)
    first = of_instance[3] + 1
    of_triangle = table.triangle(first + se.drawn_index(part.x, table.triangle(of_instance[3])[3]))
    if not kept(of_triangle, part.y):
        of_triangle = table.triangle(first + of_triangle[1])
    at = triangle_point(place)
    corners = table.corners(instance, of_triangle[3])
    a, b, c = corners
    span = emitter_span(corners)
    return EmitterPoint(instance, of_triangle[3], at, a * (1.0 - at.x - at.y) + b * at.x + c * at.y,
                        span / rmax(length(span), 1e-20), density_over(of_instance[2] * of_triangle[2], span))


def emitter_density(table: Emitters, instance: int, triangle: int) -> Real:
    if table.instances == 0:
        visit("no emitters")
        return Real(0.0)
    of_instance = table.instance(instance)
    if not of_instance[2].v > 0.0:
        visit("an instance that is never drawn")
        return Real(0.0)
    head = of_instance[3]
    for index in range(head + 1, head + 1 + table.triangle(head)[3]):
        cell = table.triangle(index)
        if cell[3] == triangle:
            visit("a drawn triangle")
            return density_over(of_instance[2] * cell[2], emitter_span(table.corners(instance, triangle)))
    visit("a triangle that is never drawn")
    return Real(0.0)


def emitter_pdf(density: Real, normal: Vec, l: Vec, distance: Real) -> Real:
    return density * distance * distance / rmax(abs(dot(normal, l).v), 1e-6)
