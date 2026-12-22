//! F12's picture, in both renderers: its size, and how many frames it averages, as none follows it to smooth it further.

/// Its width and height in pixels, whatever the window's.
pub const SIZE: (u32, u32) = (1920, 1080);
/// Under temporal anti-aliasing: one frame alone would be jagged.
const TEMPORAL_FRAMES: u32 = 16;
/// The most of a path-traced one, as the editor waits for them.
const TRACED_FRAMES: u32 = 64;

/// How many frames the picture averages. One of the path tracer takes as many samples as the screen's mean holds,
/// `screen_samples` at `per_frame`, so it is as clean; without such a mean that is none.
pub fn frames(temporal: bool, screen_samples: u64, per_frame: u32) -> u32 {
    if temporal {
        return TEMPORAL_FRAMES;
    }
    let frames = screen_samples.div_ceil(u64::from(per_frame.max(1)));
    frames.clamp(1, u64::from(TRACED_FRAMES)) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_traced_shot_takes_the_screens_samples_up_to_a_cap() {
        assert_eq!(
            frames(false, 0, 8),
            1,
            "a raster frame, or a mean just begun"
        );
        assert_eq!(frames(false, 8, 8), 1);
        assert_eq!(
            frames(false, 9, 8),
            2,
            "never fewer samples than the screen has"
        );
        assert_eq!(frames(false, 24 * 3, 3), 24);
        assert_eq!(frames(false, u64::MAX, 1), TRACED_FRAMES);
        assert_eq!(frames(false, 5, 0), 5, "no samples a frame counts as one");
    }

    #[test]
    fn a_temporal_shot_has_a_mean_of_its_own_length() {
        assert_eq!(frames(true, 0, 8), TEMPORAL_FRAMES);
    }
}
