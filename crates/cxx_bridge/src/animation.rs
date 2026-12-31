//! The clock an animated scene plays by, in the C++ namespace `kataglyphis::oxidant::animation`: its start, the editor's
//! speed range and one frame's step, all `kataglyphis_render_core::playback`'s.

use kataglyphis_render_core::playback::{Playback as CorePlayback, SPEED_RANGE};

use crate::{guarded, nothing};

#[cxx::bridge(namespace = "kataglyphis::oxidant::animation")]
pub mod ffi {
    /// `Playback` field for field.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct Playback {
        /// The clip by its index in the file.
        clip: usize,
        playing: bool,
        /// Clip seconds per second.
        speed: f32,
        /// Seconds into the clip, its end included.
        time_s: f32,
    }

    /// Both ends included.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    struct SpeedRange {
        min: f32,
        max: f32,
    }

    extern "Rust" {
        /// How a loaded scene starts: its first clip, playing at its own speed.
        fn default_playback() -> Playback;
        fn speed_range() -> SpeedRange;
        /// `playback` `step_s` seconds later in a clip of `duration_s`; paused, where it stands.
        fn advanced(playback: Playback, step_s: f32, duration_s: f32) -> Playback;
    }
}

pub fn default_playback() -> ffi::Playback {
    guarded(|| bridged(CorePlayback::default()), nothing)
}

pub fn speed_range() -> ffi::SpeedRange {
    guarded(
        || ffi::SpeedRange {
            min: *SPEED_RANGE.start(),
            max: *SPEED_RANGE.end(),
        },
        nothing,
    )
}

pub fn advanced(playback: ffi::Playback, step_s: f32, duration_s: f32) -> ffi::Playback {
    guarded(
        || {
            let mut core = CorePlayback {
                clip: playback.clip,
                playing: playback.playing,
                speed: playback.speed,
                time_s: playback.time_s,
            };
            core.advance(step_s, duration_s);
            bridged(core)
        },
        nothing,
    )
}

fn bridged(playback: CorePlayback) -> ffi::Playback {
    ffi::Playback {
        clip: playback.clip,
        playing: playback.playing,
        speed: playback.speed,
        time_s: playback.time_s,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scene_starts_playing_and_a_step_wraps_past_the_clips_end() {
        let start = default_playback();
        assert_eq!((start.clip, start.playing), (0, true));
        assert_eq!((start.speed, start.time_s), (1.0, 0.0));
        let near_the_end = ffi::Playback {
            time_s: 1.75,
            ..start
        };
        assert_eq!(advanced(near_the_end, 0.5, 2.0).time_s, 0.25);
        let paused = ffi::Playback {
            playing: false,
            ..near_the_end
        };
        assert_eq!(advanced(paused, 0.5, 2.0), paused);
    }

    #[test]
    fn the_speed_range_is_render_cores() {
        let range = speed_range();
        assert_eq!(range.min..=range.max, SPEED_RANGE);
    }
}
