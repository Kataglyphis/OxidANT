//! The clock an animated scene plays by, which both renderers' Animation sections steer: the clip, whether it runs, how
//! fast, and where in it the scene stands.

use std::ops::RangeInclusive;

/// The Speed slider's range, in clip seconds per second.
pub const SPEED_RANGE: RangeInclusive<f32> = 0.0..=4.0;

/// A loaded scene plays its first clip at its own speed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Playback {
    /// The clip by its index in the file.
    pub clip: usize,
    pub playing: bool,
    pub speed: f32,
    /// Seconds into the clip, its end included, which a paused clip can stand on.
    pub time_s: f32,
}

impl Default for Playback {
    fn default() -> Self {
        Self {
            clip: 0,
            playing: true,
            speed: 1.0,
            time_s: 0.0,
        }
    }
}

impl Playback {
    /// `step_s` seconds later in a clip of `duration_s`, from its start again past its end; paused, where it stands. A
    /// time outside the clip, as another clip's leaves one, comes back into it either way.
    pub fn advance(&mut self, step_s: f32, duration_s: f32) {
        if self.playing {
            self.time_s += step_s * self.speed.clamp(*SPEED_RANGE.start(), *SPEED_RANGE.end());
        }
        if !(0.0..=duration_s).contains(&self.time_s) {
            let wrapped = self.time_s.rem_euclid(duration_s);
            self.time_s = if wrapped.is_finite() { wrapped } else { 0.0 };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(time_s: f32) -> Playback {
        Playback {
            time_s,
            ..Playback::default()
        }
    }

    #[test]
    fn a_clip_runs_at_its_speed_and_starts_over() {
        let mut playback = at(1.5);
        playback.advance(0.25, 2.0);
        assert_eq!(playback.time_s, 1.75);
        playback.speed = 2.0;
        playback.advance(0.25, 2.0);
        assert_eq!(playback.time_s, 0.25, "half a second on, past the end");
        playback.speed = 100.0;
        playback.advance(0.25, 2.0);
        assert_eq!(playback.time_s, 1.25, "held to the range's 4x");
    }

    #[test]
    fn a_paused_clip_stands_and_can_stand_at_its_end() {
        let mut playback = Playback {
            playing: false,
            ..at(2.0)
        };
        playback.advance(0.25, 2.0);
        assert_eq!(playback.time_s, 2.0);
        playback.advance(0.25, 1.5);
        assert_eq!(playback.time_s, 0.5, "a shorter clip wraps it");
    }

    #[test]
    fn a_clip_without_a_length_and_a_broken_step_hold_the_start() {
        for (step, duration) in [(0.5, 0.0), (f32::NAN, 2.0), (0.5, f32::NAN)] {
            let mut playback = Playback::default();
            playback.advance(step, duration);
            assert_eq!(playback.time_s, 0.0, "{step} s into {duration} s");
        }
        let mut still = Playback {
            speed: f32::NAN,
            ..at(1.0)
        };
        still.advance(0.5, 2.0);
        assert_eq!(still.time_s, 0.0);
    }

    /// An hour of 144 Hz frames through a 2 s clip stays within a frame of the clock.
    #[test]
    fn the_wrap_does_not_drift() {
        let mut playback = Playback::default();
        let frames = 144 * 3600;
        for _ in 0..frames {
            playback.advance(1.0 / 144.0, 2.0);
        }
        let off = (playback.time_s).min(2.0 - playback.time_s);
        assert!(off < 0.2, "{} s after {frames} frames", playback.time_s);
    }
}
