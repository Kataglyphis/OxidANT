//! The whole sky around an eye near the ground in one small table, `sky_view.slang`'s layout.

use std::f32::consts::FRAC_PI_2;

use glam::{Vec3, Vec3A, Vec3Swizzles};

use super::air::{horizon, Air, Path, Ray, SunAngles, GROUND};
use super::table::{mix, Between};

/// `sky_view.slang`'s `SKY_VIEW_SIZE`: columns by azimuth from the Sun, rows by elevation from straight down to up.
pub const SKY_VIEW_WIDTH: usize = 64;
pub const SKY_VIEW_HEIGHT: usize = 96;
/// The rows on either side of the horizon; it lies on the last one below and on the first one above, which never blend.
const HALF: usize = SKY_VIEW_HEIGHT / 2;
const STEPS: usize = 32;
/// The eye stands half a kilometre up, where a slight haze still lies on the horizon.
pub(super) const EYE: f64 = GROUND + 0.5;
/// `sky_view.slang`'s `HORIZON_DIP`: how far the horizon lies under eye level there.
pub const HORIZON_DIP: f32 = 0.012_538_834;

/// The sky's light per unit of the Sun's.
pub(super) struct SkyView {
    table: Vec<Vec3A>,
    /// The mean light from above and from below the horizon, which every frame with clouds or fog reads.
    means: [Vec3A; 2],
}

/// The elevation row `row` looks along; finest at the horizon.
fn elevation(row: usize) -> f32 {
    let share = |steps: usize| (steps as f32 / (HALF - 1) as f32).powi(2);
    if row >= HALF {
        share(row - HALF) * (FRAC_PI_2 + HORIZON_DIP) - HORIZON_DIP
    } else {
        -share(HALF - 1 - row) * (FRAC_PI_2 - HORIZON_DIP) - HORIZON_DIP
    }
}

/// The azimuth from the Sun that column `column` looks along, 0 to PI; finest at the Sun.
fn azimuth(column: usize) -> f32 {
    2.0 * (column as f32 / (SKY_VIEW_WIDTH - 1) as f32).asin()
}

impl SkyView {
    /// The sky under a Sun whose height over the horizontal has the sine `sun_height`.
    pub fn new(air: &Air, sun_height: f32) -> Self {
        let sun_across = (1.0 - sun_height * sun_height).max(0.0).sqrt();
        let mut table = Vec::with_capacity(SKY_VIEW_WIDTH * SKY_VIEW_HEIGHT);
        for row in 0..SKY_VIEW_HEIGHT {
            let (height, across) = elevation(row).sin_cos();
            let path = path_of(air, row, height);
            table.extend((0..SKY_VIEW_WIDTH).map(|column| {
                let half_turn = column as f32 / (SKY_VIEW_WIDTH - 1) as f32;
                let turn = 1.0 - 2.0 * half_turn * half_turn;
                let sun = SunAngles {
                    height: sun_height,
                    from_ray: across * sun_across * turn + height * sun_height,
                };
                air.light_along(&path, sun)
            }));
        }
        let (below, above) = table.split_at(SKY_VIEW_WIDTH * HALF);
        let means = [(above, HALF), (below, 0)].map(|(rows, first)| {
            let all = vec![Vec3A::ONE; rows.len()];
            gather(rows, first) / gather(&all, first)
        });
        Self { table, means }
    }

    pub fn texels(&self) -> &[Vec3A] {
        &self.table
    }

    /// The mean light from above and from below the horizon.
    pub fn means(&self) -> [Vec3A; 2] {
        self.means
    }

    /// `sky_view.slang`'s `sky_view_radiance`: the sky towards `dir` under a Sun towards `sun`, both of any length.
    pub fn radiance(&self, dir: Vec3, sun: Vec3) -> Vec3A {
        let across = |v: Vec3| v.xz() / v.xz().length().max(1e-6);
        let column = 0.5 * (across(dir) - across(sun)).length();
        let over = dir.y.atan2(dir.xz().length()) + HORIZON_DIP;
        let last = (HALF - 1) as f32;
        let row = if over >= 0.0 {
            HALF as f32 + (over / (FRAC_PI_2 + HORIZON_DIP)).sqrt() * last
        } else {
            last - (-over / (FRAC_PI_2 - HORIZON_DIP)).sqrt() * last
        };
        mix(
            &self.table,
            SKY_VIEW_WIDTH,
            Between::new(column, SKY_VIEW_WIDTH),
            Between::new(row / (SKY_VIEW_HEIGHT - 1) as f32, SKY_VIEW_HEIGHT),
        )
    }
}

/// The two rows on the horizon look along it exactly, one over the ground and one to where it starts.
fn path_of(air: &Air, row: usize, height: f32) -> Path {
    let cosine = if row == HALF || row + 1 == HALF {
        horizon(EYE)
    } else {
        f64::from(height)
    };
    let ray = Ray {
        radius: EYE,
        cosine,
    };
    air.path(ray, row < HALF, STEPS, 2)
}

/// The integral of `rows`, the table's from `first_row` on, over their directions.
pub(super) fn gather(rows: &[Vec3A], first_row: usize) -> Vec3A {
    let around = |row: &[Vec3A]| -> Vec3A {
        let pairs = row.windows(2).enumerate();
        pairs
            .map(|(column, pair)| (pair[0] + pair[1]) * (azimuth(column + 1) - azimuth(column)))
            .sum()
    };
    // The columns span half the circle and the trapezoids need another half, which cancel.
    let rings: Vec<(f32, Vec3A)> = rows
        .as_chunks::<SKY_VIEW_WIDTH>()
        .0
        .iter()
        .enumerate()
        .map(|(row, texels)| {
            let elevation = elevation(first_row + row);
            (elevation, around(texels) * elevation.cos())
        })
        .collect();
    rings
        .windows(2)
        .map(|pair| (pair[0].1 + pair[1].1) * (0.5 * (pair[1].0 - pair[0].0)))
        .sum()
}

/// The direction a texel looks along, under a Sun towards +X.
#[cfg(test)]
pub(super) fn direction(row: usize, column: usize) -> Vec3 {
    let (up, across) = elevation(row).sin_cos();
    let (side, ahead) = azimuth(column).sin_cos();
    Vec3::new(across * ahead, up, across * side)
}

/// The sky towards `dir` straight from the air, in `steps` steps.
#[cfg(test)]
pub(super) fn along(air: &Air, dir: Vec3, sun: Vec3, steps: usize) -> Vec3A {
    let ray = Ray {
        radius: EYE,
        cosine: f64::from(dir.y),
    };
    let path = air.path(ray, ray.cosine < horizon(EYE), steps, 2);
    let sun = SunAngles {
        height: sun.y,
        from_ray: dir.dot(sun),
    };
    air.light_along(&path, sun)
}
