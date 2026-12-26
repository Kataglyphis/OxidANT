"""The f64 model of sky_table.slang: directions drawn from an alias table over a cube map's texels."""
from collections.abc import Callable
from dataclasses import dataclass

import shader_model_estimator as se
from shader_model import (
    Real,
    Vec,
    below,
    dot,
    floor,
    normalize,
    real,
    sqrt,
    visit,
)
from shader_model_lighting import turn_about_up


@dataclass
class SkyTable:
    """An ISkyTable: `cell` gives the chance to keep a draw, the cell that gets it otherwise and both cells' shares."""

    edge: int
    cell: Callable[[int], tuple[Real, int, Real, Real]]
    yaw: Real


def stepped_table(edge: int, yaw: Real) -> SkyTable:
    """The SteppedTable of sky_table_test.slang and path_integrator_test.slang."""
    def share(index: int) -> Real:
        return 0.25 + 0.5 * real(index % 5)

    def cell(index: int) -> tuple[Real, int, Real, Real]:
        other = (index + 7) % (6 * edge * edge)
        return 0.25 * real(index % 5), other, share(index), share(other)

    return SkyTable(edge, cell, yaw)


def cube_direction(face: int, uv: Vec) -> Vec:
    a, b = 2.0 * uv.x - 1.0, 1.0 - 2.0 * uv.y
    return normalize([Vec(1.0, b, -a), Vec(-1.0, b, a), Vec(a, 1.0, -b), Vec(a, -1.0, b), Vec(a, b, 1.0),
                      Vec(-a, b, -1.0)][face])


def cube_place(d: Vec) -> tuple[int, Vec]:
    axes = [Real(abs(c.v)) for c in d.c]
    axis = max(range(3), key=lambda k: axes[k].v)
    for other in range(3):
        if other != axis:
            below(axes[other], axes[axis], "the direction against a face's edge")
    positive = below(0.0, d.c[axis], "the axis' sign")
    side = 1.0 if positive else -1.0
    at = [Vec(-d.z * side, -d.y), Vec(d.x, d.z * side), Vec(d.x * side, -d.y)][axis] / axes[axis]
    return 2 * axis + (0 if positive else 1), 0.5 * at + 0.5


def sky_cell_density(share: Real, uv: Vec) -> Real:
    at = 2.0 * uv - 1.0
    squared = 1.0 + dot(at, at)
    return share * squared * sqrt(squared) / 24.0


def cell_of(x: Real, edge: int) -> int:
    """The column or row of a uv's component, away from the cells' borders."""
    scaled = x * float(edge)
    index = int(floor(scaled).v)
    below(float(index), scaled, "the place against its cell's near side")
    below(scaled, float(index + 1), "the place against its cell's far side")
    return min(index, edge - 1)


def sky_table_pdf(table: SkyTable, d: Vec) -> Real:
    if table.edge == 0:
        visit("no sky table")
        return Real(0.0)
    face, uv = cube_place(turn_about_up(d, table.yaw))
    column, row = cell_of(uv.x, table.edge), cell_of(uv.y, table.edge)
    return sky_cell_density(table.cell((face * table.edge + row) * table.edge + column)[2], uv)


def draw_sky(table: SkyTable, pick: Vec, within: Vec) -> tuple[Vec, Real]:
    """The direction and its density per steradian."""
    index = se.drawn_index(pick.x, 6 * table.edge * table.edge)
    keep, other, share, others_share = table.cell(index)
    # A chance of exactly 0 or 1 leaves nothing to rounding: no number lies past it.
    kept = keep.v == 1.0 or (keep.v > 0.0 and below(pick.y, keep, "the draw against the cell's chance"))
    visit("the cell keeps the draw" if kept else "another cell gets the draw")
    if not kept:
        index, share = other, others_share
    row = index // table.edge
    uv = (Vec(float(index % table.edge), float(row % table.edge)) + within) / float(table.edge)
    return turn_about_up(cube_direction(row // table.edge, uv), -table.yaw), sky_cell_density(share, uv)
