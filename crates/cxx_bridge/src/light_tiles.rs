//! The punctual lights' tile grid the C++ engine bins once a frame, in the C++ namespace
//! `kataglyphis::oxidant::light_tiles`: `kataglyphis_render_core::tile_grid`, whose scratch the binner keeps between
//! frames, copied into slices the caller owns.

use glam::Mat4;
use kataglyphis_render_core::shader_limits::MAX_PUNCTUAL_LIGHTS;
use kataglyphis_render_core::tile_grid::{build_tile_light_grid, TileLightGridScratch};

use crate::{guarded, nothing};

/// Floats per light in `bin`'s rows: `punctual_light.slang`'s four vec4s.
pub const FLOATS_PER_LIGHT: usize = 16;

#[cxx::bridge(namespace = "kataglyphis::oxidant::light_tiles")]
pub mod ffi {
    /// One frame's camera and scene target. Both matrices are column-major; `projection_y_up` takes clip y up, as
    /// Rust's does, so the C++ engine passes its Vulkan projection with row 1 negated.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct BinInput {
        view: [f32; 16],
        projection_y_up: [f32; 16],
        width: u32,
        height: u32,
    }

    /// What `bin` built: tiles across and down (0 shades every light) and the words `write_grid` writes.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct BinCounts {
        ok: bool,
        tiles_x: u32,
        tiles_y: u32,
        grid_words: u32,
        index_words: u32,
    }

    extern "Rust" {
        type TileLightBinner;

        /// A binner whose scratch grows to the largest frame it bins and is kept from then on.
        fn new_tile_light_binner() -> Box<TileLightBinner>;
        /// Bins `light_rows`, `FLOATS_PER_LIGHT` floats per light without the count row. Refuses (ok false) rows that
        /// are not whole lights, more than `MAX_PUNCTUAL_LIGHTS` lights or an empty target.
        fn bin(self: &mut TileLightBinner, input: &BinInput, light_rows: &[f32]) -> BinCounts;
        /// Copies the last accepted `bin`'s `[count, offset]` grid and index list into the slices' fronts. Returns
        /// false, with both untouched, after a refused `bin` or when either slice is too short.
        fn write_grid(
            self: &TileLightBinner,
            grid_out: &mut [u32],
            indices_out: &mut [u32],
        ) -> bool;
    }
}

pub fn new_tile_light_binner() -> Box<TileLightBinner> {
    guarded(Box::default, nothing)
}

/// `kataglyphis_render_core`'s scratch, held by the C++ renderer between frames.
#[derive(Default)]
pub struct TileLightBinner {
    scratch: TileLightGridScratch,
    /// Whether the scratch holds the last `bin`'s grid; a refused one leaves nothing to write.
    binned: bool,
}

impl TileLightBinner {
    pub fn bin(&mut self, input: &ffi::BinInput, light_rows: &[f32]) -> ffi::BinCounts {
        guarded(|| self.bin_rows(input, light_rows), nothing)
    }

    pub fn write_grid(&self, grid_out: &mut [u32], indices_out: &mut [u32]) -> bool {
        guarded(|| self.write_into(grid_out, indices_out), nothing)
    }

    fn bin_rows(&mut self, input: &ffi::BinInput, light_rows: &[f32]) -> ffi::BinCounts {
        self.binned = false;
        let lights = light_rows.len() / FLOATS_PER_LIGHT;
        if !light_rows.len().is_multiple_of(FLOATS_PER_LIGHT)
            || lights > MAX_PUNCTUAL_LIGHTS
            || input.width == 0
            || input.height == 0
        {
            return ffi::BinCounts::default();
        }
        let (rows, _) = light_rows.as_chunks::<4>();
        build_tile_light_grid(
            &mut self.scratch,
            rows,
            lights as u32,
            (input.width, input.height),
            &Mat4::from_cols_array(&input.view),
            &Mat4::from_cols_array(&input.projection_y_up),
        );
        self.binned = true;
        let (tiles_x, tiles_y) = self.scratch.tiles();
        ffi::BinCounts {
            ok: true,
            tiles_x,
            tiles_y,
            grid_words: self.scratch.grid().len() as u32,
            index_words: self.scratch.indices().len() as u32,
        }
    }

    fn write_into(&self, grid_out: &mut [u32], indices_out: &mut [u32]) -> bool {
        let (grid, indices) = (self.scratch.grid(), self.scratch.indices());
        let (Some(grid_front), Some(indices_front)) = (
            grid_out.get_mut(..grid.len()),
            indices_out.get_mut(..indices.len()),
        ) else {
            return false;
        };
        if !self.binned {
            return false;
        }
        grid_front.copy_from_slice(grid);
        indices_front.copy_from_slice(indices);
        true
    }
}

#[cfg(test)]
mod tests {
    use glam::camera::rh::proj::directx as clip;
    use glam::camera::rh::view::look_at_mat4;
    use glam::Vec3;
    use kataglyphis_render_core::shader_limits::MAX_LIGHTS_PER_TILE;

    use super::*;

    fn input(width: u32, height: u32) -> ffi::BinInput {
        let view = look_at_mat4(Vec3::new(0.0, 0.0, 5.0), Vec3::ZERO, Vec3::Y);
        let proj = clip::perspective(
            std::f32::consts::FRAC_PI_4,
            width as f32 / height as f32,
            0.1,
            100.0,
        );
        ffi::BinInput {
            view: view.to_cols_array(),
            projection_y_up: proj.to_cols_array(),
            width,
            height,
        }
    }

    /// A row of `count` point lights of range 0.4 across the view, then `whole` directional ones every tile lists.
    fn rows(count: usize, whole: usize) -> Vec<f32> {
        let mut rows = Vec::new();
        for i in 0..count {
            rows.extend([i as f32 * 0.5 - 1.5, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 0.4]);
            rows.extend([0.0; 8]);
        }
        for _ in 0..whole {
            rows.extend([0.0, -1.0, 0.0, 3.0, 1.0, 1.0, 1.0, 0.0]);
            rows.extend([0.0; 8]);
        }
        rows
    }

    fn sentinel(len: usize) -> Vec<u32> {
        vec![u32::MAX; len]
    }

    #[test]
    fn the_bridge_writes_the_grid_render_core_bins_field_for_field() {
        let rows = rows(6, 0);
        let mut binner = new_tile_light_binner();
        let counts = binner.bin(&input(200, 120), &rows);
        let mut scratch = TileLightGridScratch::default();
        let (lights, _) = rows.as_chunks::<4>();
        let request = input(200, 120);
        build_tile_light_grid(
            &mut scratch,
            lights,
            6,
            (200, 120),
            &Mat4::from_cols_array(&request.view),
            &Mat4::from_cols_array(&request.projection_y_up),
        );
        assert_eq!(
            counts,
            ffi::BinCounts {
                ok: true,
                tiles_x: 13,
                tiles_y: 8,
                grid_words: scratch.grid().len() as u32,
                index_words: scratch.indices().len() as u32,
            }
        );
        let (mut grid, mut indices) = (
            sentinel(13 * 8 * 2 + 3),
            sentinel(scratch.indices().len() + 3),
        );
        assert!(binner.write_grid(&mut grid, &mut indices));
        assert_eq!(&grid[..scratch.grid().len()], scratch.grid());
        assert_eq!(&indices[..scratch.indices().len()], scratch.indices());
        assert_eq!(
            grid[scratch.grid().len()..],
            [u32::MAX; 3],
            "wrote past the grid"
        );
        assert!(
            grid.chunks(2).take(13 * 8).any(|tile| tile[0] == 0),
            "every tile lists a light"
        );
    }

    #[test]
    fn malformed_rows_and_an_empty_target_are_refused_and_write_nothing() {
        let mut binner = new_tile_light_binner();
        let too_many = rows(MAX_PUNCTUAL_LIGHTS + 1, 0);
        let torn = &rows(2, 0)[..FLOATS_PER_LIGHT + 4];
        for (rows, request) in [
            (torn, input(64, 64)),
            (&too_many[..], input(64, 64)),
            (&rows(2, 0)[..], input(0, 64)),
            (&rows(2, 0)[..], input(64, 0)),
        ] {
            assert!(binner.bin(&input(64, 64), &self::rows(1, 0)).ok);
            assert_eq!(binner.bin(&request, rows), ffi::BinCounts::default());
            let (mut grid, mut indices) = (sentinel(1024), sentinel(1024));
            assert!(
                !binner.write_grid(&mut grid, &mut indices),
                "a refused bin left a grid"
            );
            assert_eq!((grid, indices), (sentinel(1024), sentinel(1024)));
        }
    }

    #[test]
    fn a_short_output_is_refused_untouched() {
        let mut binner = new_tile_light_binner();
        let counts = binner.bin(&input(64, 48), &rows(3, 0));
        let (grid_words, index_words) = (counts.grid_words as usize, counts.index_words as usize);
        for (grid_len, index_len) in [(grid_words - 1, index_words), (grid_words, index_words - 1)]
        {
            let (mut grid, mut indices) = (sentinel(grid_len), sentinel(index_len));
            assert!(!binner.write_grid(&mut grid, &mut indices));
            assert_eq!((grid, indices), (sentinel(grid_len), sentinel(index_len)));
        }
    }

    #[test]
    fn more_whole_screen_lights_than_a_tile_lists_shade_every_light() {
        let mut binner = new_tile_light_binner();
        let over = binner.bin(&input(64, 48), &rows(0, MAX_LIGHTS_PER_TILE as usize + 1));
        assert!(over.ok);
        assert_eq!((over.tiles_x, over.tiles_y, over.grid_words), (0, 0, 0));
        let at = binner.bin(&input(64, 48), &rows(0, MAX_LIGHTS_PER_TILE as usize));
        assert_eq!((at.tiles_x, at.tiles_y), (4, 3));
    }

    #[test]
    fn a_warm_binner_allocates_nothing_at_a_fixed_size() {
        let mut binner = new_tile_light_binner();
        let rows = rows(8, 1);
        binner.bin(&input(320, 200), &rows);
        let held = (
            binner.scratch.grid().as_ptr(),
            binner.scratch.indices().as_ptr(),
        );
        for _ in 0..4 {
            binner.bin(&input(320, 200), &rows);
            assert_eq!(
                (
                    binner.scratch.grid().as_ptr(),
                    binner.scratch.indices().as_ptr()
                ),
                held
            );
        }
    }
}
