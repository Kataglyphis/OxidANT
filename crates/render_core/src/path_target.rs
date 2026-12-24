//! When a path-traced picture is done, in both renderers: the samples a frame still adds to its running mean.

/// The most samples per pixel a picture can ask for.
pub const MAX_TARGET: u32 = 65536;

/// What a frame of `per_frame` samples adds to the `held` ones; none once `target` is reached. A target of 0 never ends.
pub fn frame_samples(per_frame: u32, held: u64, target: u32) -> u32 {
    let per_frame = per_frame.max(1);
    if target == 0 {
        return per_frame;
    }
    let left = u64::from(target).saturating_sub(held);
    u64::from(per_frame).min(left) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_frame_adds_the_rest_and_then_none_does() {
        assert_eq!(frame_samples(8, 0, 20), 8);
        assert_eq!(frame_samples(8, 16, 20), 4);
        assert_eq!(frame_samples(8, 20, 20), 0);
        assert_eq!(
            frame_samples(8, 1000, 20),
            0,
            "a target lowered below the mean"
        );
        assert_eq!(frame_samples(64, 0, 1), 1);
    }

    #[test]
    fn without_a_target_every_frame_adds_its_samples() {
        assert_eq!(frame_samples(8, u64::MAX, 0), 8);
        assert_eq!(frame_samples(0, 5, 0), 1);
    }
}
