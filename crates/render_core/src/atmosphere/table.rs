//! Tables of light and the lookups between their entries.

use glam::Vec3A;

/// A place between two neighbours of a table's row or column.
#[derive(Clone, Copy)]
pub(super) struct Between {
    first: usize,
    blend: f32,
}

impl Between {
    /// `at`, 0 to 1 along `count` evenly spaced entries.
    pub fn new(at: f32, count: usize) -> Self {
        let place = at.clamp(0.0, 1.0) * (count - 1) as f32;
        let first = (place as usize).min(count - 2);
        Self {
            first,
            blend: place - first as f32,
        }
    }

    /// The mix of a row's two entries around the place.
    pub fn of(self, row: &[Vec3A]) -> Vec3A {
        row[self.first].lerp(row[self.first + 1], self.blend)
    }
}

/// The bilinear mix of the four entries around a place in a table `width` entries wide.
pub(super) fn mix(table: &[Vec3A], width: usize, column: Between, row: Between) -> Vec3A {
    let (first, second) = table[row.first * width..].split_at(width);
    column.of(first).lerp(column.of(second), row.blend)
}
