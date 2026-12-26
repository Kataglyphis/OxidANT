//! Which frames the shares go on from: how many samples a pixel may keep hangs on what changed since the last one.

use glam::Vec3;
use kataglyphis_render_core::denoise::{DenoiseUniforms, DenoiseView};

use super::OcclusionFrame;

/// What the rays are asked. Another question has another answer, which the kept samples do not hold.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OcclusionQuery {
    /// Towards the sun, and the tangent of its angular radius; `None` without traced shadows.
    pub sun: Option<(Vec3, f32)>,
    /// How far an occluder still hides the sky; `None` without traced occlusion.
    pub sky: Option<f32>,
    /// The tracer's generation, which every change to its scene raises.
    pub scene: u64,
}

impl OcclusionQuery {
    fn asks_the_same_shares(&self, other: &Self) -> bool {
        self.sun.is_some() == other.sun.is_some() && self.sky.is_some() == other.sky.is_some()
    }
}

/// The frames whose samples the next one goes on with.
#[derive(Default)]
pub(super) struct History {
    view: DenoiseView,
    /// The last frame's question and its rays.
    last: Option<(OcclusionQuery, u32)>,
    frames_since_change: u32,
}

impl History {
    /// Takes `frame` in, before its uniforms are read.
    pub(super) fn start(&mut self, frame: &OcclusionFrame) {
        let last = self.last.replace((frame.query, frame.rays));
        // A share that nobody traced holds no samples, only as many as the other one.
        let goes_on = last.is_some_and(|(query, _)| query.asks_the_same_shares(&frame.query));
        self.frames_since_change = match last {
            Some((query, _)) if goes_on && query != frame.query => 0,
            Some(_) if goes_on => self.frames_since_change.saturating_add(1),
            _ => u32::MAX,
        };
        let rays = last.map_or(0, |(_, rays)| u64::from(rays));
        self.view.start(frame.steady_view_proj, goes_on, rays);
    }

    pub(super) fn written(&self) -> usize {
        self.view.written()
    }

    pub(super) fn frames_since_change(&self) -> u32 {
        self.frames_since_change
    }

    /// The number the frame's first ray draws from: behind those of the frames it goes on with.
    pub(super) fn first_ray(&self) -> u32 {
        self.view.stream() - 1
    }

    pub(super) fn uniforms(&self, size: (u32, u32), rays: u32, step: usize) -> DenoiseUniforms {
        self.view.uniforms(size, u64::from(rays), step)
    }
}

#[cfg(test)]
mod tests {
    use glam::Mat4;

    use super::*;

    fn frame(sun: bool, sky: bool, scene: u64) -> OcclusionFrame {
        OcclusionFrame {
            query: OcclusionQuery {
                sun: sun.then_some((Vec3::Y, 0.01)),
                sky: sky.then_some(0.5),
                scene,
            },
            steady_view_proj: Mat4::IDENTITY,
            view_proj: Mat4::IDENTITY,
            eye: Vec3::ZERO,
            depth_at_infinity: 0.0,
            rays: 2,
        }
    }

    /// Whether the frame goes on with the last one's samples, the frames since a change, and its first ray's number.
    fn after(history: &mut History, frame: &OcclusionFrame) -> (bool, u32, u32) {
        history.start(frame);
        let goes_on = history.uniforms((8, 4), frame.rays, 0).last[0] == 1;
        (goes_on, history.frames_since_change(), history.first_ray())
    }

    #[test]
    fn a_still_scene_goes_on_with_new_rays() {
        let mut history = History::default();
        let still = frame(true, true, 1);
        assert_eq!(after(&mut history, &still), (false, u32::MAX, 0));
        assert_eq!(after(&mut history, &still), (true, u32::MAX, 2));
        assert_eq!(after(&mut history, &still), (true, u32::MAX, 4));
    }

    #[test]
    fn a_change_is_counted_from_and_keeps_the_samples() {
        let mut history = History::default();
        after(&mut history, &frame(true, true, 1));
        assert_eq!(after(&mut history, &frame(true, true, 2)), (true, 0, 2));
        assert_eq!(after(&mut history, &frame(true, true, 2)), (true, 1, 4));
        let mut turned = frame(true, true, 2);
        turned.query.sun = Some((Vec3::X, 0.01));
        assert_eq!(after(&mut history, &turned), (true, 0, 6), "the sun moved");
        turned.query.sky = Some(0.6);
        assert_eq!(after(&mut history, &turned), (true, 0, 8), "another reach");
    }

    #[test]
    fn a_share_that_joins_or_leaves_starts_both_over() {
        for (sun, sky) in [(true, false), (false, true)] {
            let mut history = History::default();
            after(&mut history, &frame(sun, sky, 1));
            let both = after(&mut history, &frame(true, true, 1));
            assert_eq!(both, (false, u32::MAX, 0));
            let one = after(&mut history, &frame(sun, sky, 1));
            assert_eq!(one, (false, u32::MAX, 0));
        }
    }
}
