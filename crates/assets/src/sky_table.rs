//! The sky's light as a table the path tracers draw directions from, `sky_table.slang`'s cells: an [`alias_table`] over
//! the texels of a cube map, each weighed by how far it outshines the sky's mean, times the solid angle it spans.

use glam::Vec3;
use kataglyphis_render_core::photo_sun::{
    cube_direction, find_sun, PhotoEnvironment, ENVIRONMENT_EDGE,
};

use crate::alias_table::alias_table;

/// The table's cells a side of each cube face: 1.4 degrees, two texels of the maps a bounce reads.
pub const SKY_TABLE_EDGE: usize = 64;
const TEXELS: usize = ENVIRONMENT_EDGE / SKY_TABLE_EDGE;
/// A cell's mean of a bilinear map of two texels a side: its own two, and what the two beside it bleed into it.
const CELL_FILTER: [f32; TEXELS + 2] = [1.0 / 16.0, 7.0 / 16.0, 7.0 / 16.0, 1.0 / 16.0];
/// A cell counts as far as it outshines the sky's mean this many times (Karlik et al. 2019 call it MIS compensation): the
/// bounces find the even rest with less noise than a second way to draw it would add.
const OUTSHINES: f32 = 3.0;
/// Rec. 709, as `luminance` in the shaders.
const LUMINANCE: Vec3 = Vec3::new(0.2126, 0.7152, 0.0722);

/// The sky's mean luminance over each cell, face by face in WebGPU's order and row by row.
pub struct SkyLuminance {
    cells: Vec<f32>,
}

impl SkyLuminance {
    /// A sky without detail, read once a cell: the computed one's and the gradient's, which hold no sun.
    pub fn smooth(radiance: impl Fn(Vec3) -> Vec3) -> Self {
        let cells = cells()
            .map(|(face, x, y)| {
                let (u, v) = (centre(x), centre(y));
                radiance(cube_direction(face, u, v).normalize()).dot(LUMINANCE)
            })
            .collect();
        Self { cells }
    }

    /// A photo's or a panorama's, without the sun the IBL bake finds in it and leaves out.
    pub fn of_photo(photo: &PhotoEnvironment) -> Self {
        let sun = find_sun(photo);
        let texel_centre = |x: usize| (x as f32 + 0.5) / ENVIRONMENT_EDGE as f32;
        let texels: Vec<f32> = photo
            .texels()
            .iter()
            .enumerate()
            .map(|(index, &radiance)| {
                let (row, x) = (index / ENVIRONMENT_EDGE, index % ENVIRONMENT_EDGE);
                let (face, y) = (row / ENVIRONMENT_EDGE, row % ENVIRONMENT_EDGE);
                let dir = cube_direction(face, texel_centre(x), texel_centre(y)).normalize();
                sun.masked(radiance, dir).dot(LUMINANCE)
            })
            .collect();
        // Clamped at a face's edge, where the map blends into the next face: a little less light than there is.
        let beside = |cell: usize, tap: usize| {
            (TEXELS * cell + tap)
                .saturating_sub(1)
                .min(ENVIRONMENT_EDGE - 1)
        };
        let mean = |(face, x, y): (usize, usize, usize)| {
            let row = |j: usize| (face * ENVIRONMENT_EDGE + beside(y, j)) * ENVIRONMENT_EDGE;
            let across = |j: usize| -> f32 {
                let taps = CELL_FILTER.iter().enumerate();
                taps.map(|(i, w)| w * texels[row(j) + beside(x, i)]).sum()
            };
            let down = CELL_FILTER.iter().enumerate();
            down.map(|(j, w)| w * across(j)).sum()
        };
        Self {
            cells: cells().map(mean).collect(),
        }
    }

    /// The cells as `ISkyTable` hands them out: the chance to keep a draw, the cell that gets it otherwise, both cells'
    /// shares. `ground` is the radiance that joins the sky below the horizon. An even or a black sky gives no cells.
    pub fn table(&self, ground: Vec3) -> Vec<[f32; 4]> {
        let ground = ground.dot(LUMINANCE);
        // Each cell's light, and its solid angle but for the factor all cells share.
        let seen: Vec<(f32, f32)> = cells()
            .zip(&self.cells)
            .map(|((face, x, y), luminance)| {
                let dir = cube_direction(face, centre(x), centre(y));
                let light = luminance + if dir.y < 0.0 { ground } else { 0.0 };
                let light = if light.is_finite() {
                    light.max(0.0)
                } else {
                    0.0
                };
                (light, dir.length_squared().powf(-1.5))
            })
            .collect();
        let sum = |weight: fn(&(f32, f32)) -> f32| -> f64 {
            seen.iter().map(|cell| f64::from(weight(cell))).sum()
        };
        let mean = (sum(|(light, size)| light * size) / sum(|(_, size)| *size)) as f32;
        let weights: Vec<f32> = seen
            .iter()
            .map(|(light, size)| (light - OUTSHINES * mean).max(0.0) * size)
            .collect();
        let slots = alias_table(&weights);
        slots
            .iter()
            .map(|slot| {
                let alias = slots[slot.alias as usize].share;
                // An index below 2^24 is exact in an f32.
                [slot.keep, slot.alias as f32, slot.share, alias]
            })
            .collect()
    }
}

/// Every cell's face, column and row, in the table's order.
fn cells() -> impl Iterator<Item = (usize, usize, usize)> {
    (0..6 * SKY_TABLE_EDGE * SKY_TABLE_EDGE).map(|index| {
        let row = index / SKY_TABLE_EDGE;
        (
            row / SKY_TABLE_EDGE,
            index % SKY_TABLE_EDGE,
            row % SKY_TABLE_EDGE,
        )
    })
}

fn centre(cell: usize) -> f32 {
    (cell as f32 + 0.5) / SKY_TABLE_EDGE as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `sky_cell_density` at every cell's middle, and the solid angle the cell spans.
    fn densities(table: &[[f32; 4]]) -> Vec<(Vec3, f64, f64)> {
        cells()
            .zip(table)
            .map(|((face, x, y), cell)| {
                let dir = cube_direction(face, centre(x), centre(y));
                let squared = f64::from(dir.length_squared()).powf(1.5);
                let density = f64::from(cell[2]) * squared / 24.0;
                let solid_angle = 4.0 / squared / (SKY_TABLE_EDGE * SKY_TABLE_EDGE) as f64;
                (dir.normalize(), density, solid_angle)
            })
            .collect()
    }

    /// The share of the draws that land where `within` holds.
    fn drawn(table: &[[f32; 4]], within: impl Fn(Vec3) -> bool) -> f64 {
        densities(table)
            .iter()
            .filter(|(dir, ..)| within(*dir))
            .map(|(_, density, solid_angle)| density * solid_angle)
            .sum()
    }

    /// A dim sky with one patch of `radius` radians in it.
    fn patched(towards: Vec3, radius: f32, patch: Vec3) -> PhotoEnvironment {
        PhotoEnvironment::of(|dir| {
            if dir.dot(towards) > radius.cos() {
                patch
            } else {
                Vec3::splat(0.1)
            }
        })
    }

    /// A sky ten times as bright towards +X as around it.
    fn glow(dir: Vec3) -> Vec3 {
        Vec3::splat(0.1 + dir.x.max(0.0).powi(40))
    }

    #[test]
    fn every_draw_lands_somewhere_by_the_densities() {
        let table = SkyLuminance::smooth(glow).table(Vec3::ZERO);
        assert_eq!(table.len(), 6 * SKY_TABLE_EDGE * SKY_TABLE_EDGE);
        let all = drawn(&table, |_| true);
        assert!((all - 1.0).abs() < 1e-3, "{all} of the draws");
        let bright = drawn(&table, |dir| dir.x > 0.9);
        assert!((bright - 1.0).abs() < 1e-3, "{bright} of the draws");
    }

    #[test]
    fn an_even_sky_leaves_nothing_to_draw() {
        let gentle = |dir: Vec3| Vec3::splat(1.0 + 0.8 * dir.y);
        assert!(SkyLuminance::smooth(gentle).table(Vec3::ZERO).is_empty());
        let night = SkyLuminance::smooth(|_| Vec3::ZERO);
        let ground = Vec3::splat(3.0);
        assert!(night.table(ground).is_empty(), "half of the sky is no spot");
    }

    #[test]
    fn a_cell_carries_its_alias_and_both_shares() {
        let table = SkyLuminance::smooth(glow).table(Vec3::ZERO);
        assert!(
            table.iter().any(|cell| cell[0] > 0.0 && cell[0] < 1.0),
            "no cell passes some of its draws on"
        );
        for cell in &table {
            assert_eq!(cell[3], table[cell[1] as usize][2]);
        }
    }

    #[test]
    fn a_small_bright_patch_gets_the_draws() {
        let towards = Vec3::new(0.3, 0.8, 0.5).normalize();
        // Blue is dark, so this is no sun to the bake's search.
        let sky = patched(towards, 0.05, Vec3::new(300.0, 60.0, 0.0));
        let table = SkyLuminance::of_photo(&sky).table(Vec3::ZERO);
        let got = drawn(&table, |dir| dir.dot(towards) > 0.09_f32.cos());
        assert!((got - 1.0).abs() < 1e-3, "{got} of the draws");
    }

    #[test]
    fn a_photos_sun_gets_no_draws() {
        let towards = Vec3::new(0.3, 0.8, 0.5).normalize();
        let sky = patched(towards, 0.05, Vec3::splat(500.0));
        assert!(SkyLuminance::of_photo(&sky).table(Vec3::ZERO).is_empty());
    }

    #[test]
    fn the_ground_counts_below_the_horizon_only() {
        let sky = SkyLuminance::smooth(glow);
        assert!(!sky.table(Vec3::splat(0.05)).is_empty());
        assert!(sky.table(Vec3::splat(2.0)).is_empty(), "a bright ground");
        let below = |ground: f32| drawn(&sky.table(Vec3::splat(ground)), |dir| dir.y < 0.0);
        assert!((below(0.0) - 0.5).abs() < 1e-3, "{} below", below(0.0));
        assert!(below(0.05) > 0.51, "{} below", below(0.05));
    }

    #[test]
    fn a_sky_without_light_has_no_table() {
        for dark in [Vec3::ZERO, Vec3::NAN, Vec3::NEG_ONE] {
            assert!(SkyLuminance::smooth(|_| dark).table(Vec3::ZERO).is_empty());
        }
    }

    #[test]
    fn a_broken_texel_is_never_drawn() {
        for broken in [f32::NAN, f32::INFINITY] {
            let sky = SkyLuminance::smooth(|dir| {
                if dir.y > 0.9 {
                    Vec3::splat(broken)
                } else {
                    glow(dir)
                }
            });
            let table = sky.table(Vec3::ZERO);
            assert_eq!(drawn(&table, |dir| dir.y > 0.9), 0.0);
            assert!((drawn(&table, |dir| dir.x > 0.9) - 1.0).abs() < 1e-3);
        }
    }
}
