//! Temporal anti-aliasing's half per frame, for both renderers: where in its pixels a frame samples, where the last frame
//! saw them, and how many frames a pixel's mean may span. `temporal.slang` resolves each pixel with it.

use glam::{DMat4, Mat4, Vec2};

use crate::lens;

/// The most frames a pixel's mean spans while the camera moves: each motion resamples the history, which blurs it.
const MOVING_FRAMES: u32 = 10;
/// While the camera stands still and something it sees changes. What a change uncovers starts its own count anew, but the
/// rim of what moves slowly lags behind it, the more frames the further.
const STILL_FRAMES: u32 = 16;
/// While nothing changes at all. A later frame still counts one part in as many, so what changed unannounced fades in.
const HELD_FRAMES: u32 = 64;
/// How many frames after a change still hold the history to what they show, as one alone may miss a wrong one: beside an
/// edge that has just come to lie there both its sides look right.
const SETTLING_FRAMES: u32 = 16;
/// The pattern's length, far past [`HELD_FRAMES`].
const PATTERN: u32 = 1024;

/// Frame `index`'s sample, in pixels from its pixel's centre: the Halton sequence of bases 2 and 3, whose every run of
/// frames covers the pixel evenly.
pub fn jitter(index: u32) -> Vec2 {
    let at = index % PATTERN + 1;
    Vec2::new(radical_inverse(at, 2), radical_inverse(at, 3)) - 0.5
}

/// `index`'s digits in `base`, mirrored behind the point.
fn radical_inverse(mut index: u32, base: u32) -> f32 {
    let (mut value, mut digit) = (0.0, 1.0);
    while index > 0 {
        digit /= base as f32;
        value += digit * (index % base) as f32;
        index /= base;
    }
    value
}

/// The level bias of a scene of `scene` pixels whose frames fill a picture of `picture`: its textures keep the detail
/// that the picture shows, not what one frame samples.
pub fn mip_bias(scene: (u32, u32), picture: (u32, u32)) -> f32 {
    let share = scene.0.max(1) as f32 / picture.0.max(1) as f32;
    share.log2().min(0.0)
}

/// The camera of one frame, before the jitter, the size of the scene it draws and that of the picture it joins.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Drawn {
    view: Mat4,
    projection: Mat4,
    scene: (u32, u32),
    picture: (u32, u32),
}

/// What the resolve of one frame reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Resolve {
    /// From this frame's clip space, without its jitter, to the last frame's.
    pub reprojection: Mat4,
    /// From the world to the last frame's clip space, without its jitter; this frame's without a history.
    pub last_view_projection: Mat4,
    /// The frame's sample as the projection moved it, in normalized device coordinates.
    pub jitter: Vec2,
    /// The depth of a point infinitely far away, which the sky's pixels stand for.
    pub sky_depth: f32,
    /// The most frames a pixel's mean spans, this one included; 0 without a history.
    pub frames: u32,
    /// The picture stands still, so the mean is taken as it is; else it is held to what this frame shows around a pixel.
    pub held: bool,
}

impl Default for Resolve {
    /// A frame that stands alone.
    fn default() -> Self {
        Self {
            reprojection: Mat4::IDENTITY,
            last_view_projection: Mat4::IDENTITY,
            jitter: Vec2::ZERO,
            sky_depth: 0.0,
            frames: 0,
            held: false,
        }
    }
}

/// Follows a view from frame to frame.
#[derive(Clone, Debug, Default)]
pub struct TemporalView {
    /// Frames resolved since the start: the next one's place in the pattern.
    resolved: u32,
    last: Option<Drawn>,
    /// How many frames more may find something in the history that a change left wrong.
    unsettled: u32,
    /// The open frame, and its jitter in normalized device coordinates.
    open: Option<(Drawn, Vec2)>,
}

impl TemporalView {
    /// Opens a frame and returns its projection: `projection` moved to the frame's sample of every pixel of the `scene`,
    /// whose frames make up a `picture` of at least its size. Opened once more before it is resolved, it keeps its sample,
    /// so none is left out.
    pub fn begin(
        &mut self,
        view: Mat4,
        projection: Mat4,
        (scene, picture): ((u32, u32), (u32, u32)),
    ) -> Mat4 {
        let pixels = Vec2::new(scene.0.max(1) as f32, scene.1.max(1) as f32);
        let shift = 2.0 * jitter(self.resolved) / pixels;
        let drawn = Drawn {
            view,
            projection,
            scene,
            picture,
        };
        self.open = Some((drawn, shift));
        Mat4::from_translation(shift.extend(0.0)) * projection
    }

    /// What resolves the open frame. `unchanged` promises that nothing it draws changed since the last resolved one but,
    /// perhaps, the camera, which this compares itself. A frame that was not opened stands alone.
    pub fn resolve(&mut self, unchanged: bool) -> Resolve {
        let Some((now, jitter)) = self.open else {
            self.restart();
            return Resolve::default();
        };
        let last = self
            .last
            .replace(now)
            .filter(|last| last.picture == now.picture);
        let still = last == Some(now);
        let same = still && unchanged;
        let held = same && self.unsettled == 0;
        self.unsettled = match last {
            None => 0,
            Some(_) if same => self.unsettled.saturating_sub(1),
            Some(_) => SETTLING_FRAMES,
        };
        self.resolved = self.resolved.wrapping_add(1);
        Resolve {
            reprojection: match last {
                Some(last) if !still => reprojection(&last, &now),
                _ => Mat4::IDENTITY,
            },
            last_view_projection: clip(&last.unwrap_or(now)).as_mat4(),
            jitter,
            sky_depth: lens::depth_at_infinity(&now.projection),
            frames: match last {
                None => 0,
                Some(_) if held => HELD_FRAMES,
                Some(_) if still && !same => STILL_FRAMES,
                Some(_) => MOVING_FRAMES,
            },
            held,
        }
    }

    /// Forgets the history: another scene, or a frame that is not resolved.
    pub fn restart(&mut self) {
        self.last = None;
    }

    /// Leaves a frame out: it draws `projection` as it is and is not resolved.
    pub fn skip(&mut self) {
        self.open = None;
        self.restart();
    }
}

/// In doubles: the two cameras' positions cancel, and a scene may lie far from its origin.
fn reprojection(last: &Drawn, now: &Drawn) -> Mat4 {
    (clip(last) * clip(now).inverse()).as_mat4()
}

/// From the world to `drawn`'s clip space.
fn clip(drawn: &Drawn) -> DMat4 {
    wide(&drawn.projection) * wide(&drawn.view)
}

fn wide(matrix: &Mat4) -> DMat4 {
    matrix.as_dmat4()
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use super::*;
    use crate::viewport::SceneViewport;

    const SIZE: (u32, u32) = (640, 360);

    fn lens_of(fov: f32) -> Mat4 {
        lens::perspective(fov, 16.0 / 9.0, 0.1, 500.0, SceneViewport::FULL)
    }

    fn eye_at(eye: Vec3) -> Mat4 {
        glam::camera::rh::view::look_at_mat4(eye, eye - Vec3::Z, Vec3::Y)
    }

    /// Any ten frames in a row, and any sixty-four, average to the pixel's centre and reach every part of it.
    #[test]
    fn every_run_of_frames_covers_the_pixel() {
        for start in [0, 1, 7, 100, PATTERN - 20] {
            for (run, off) in [(MOVING_FRAMES, 0.12), (HELD_FRAMES, 0.02)] {
                let samples: Vec<Vec2> = (start..start + run).map(jitter).collect();
                let mean = samples.iter().sum::<Vec2>() / run as f32;
                assert!(mean.abs().max_element() < off, "{run} from {start}: {mean}");
                for quarter in 0..4 {
                    let side = |bit: u32| if quarter & bit == 0 { -1.0 } else { 1.0 };
                    let hits = samples
                        .iter()
                        .filter(|s| s.x * side(1) >= 0.0 && s.y * side(2) >= 0.0)
                        .count();
                    assert!(
                        hits as u32 * 8 >= run,
                        "{run} from {start}: quarter {quarter}"
                    );
                }
            }
        }
    }

    /// The jittered projection moves a point by the sample in pixels, whatever its distance.
    #[test]
    fn a_frames_projection_moves_the_picture_by_its_sample() {
        let mut temporal = TemporalView::default();
        let (view, projection) = (eye_at(Vec3::ZERO), lens_of(45.0));
        let mut seen = Vec::new();
        for _ in 0..3 {
            let jittered = temporal.begin(view, projection, (SIZE, SIZE));
            let expected = 2.0 * jitter(temporal.resolved) / Vec2::new(640.0, 360.0);
            for point in [Vec3::new(0.2, -0.1, -1.0), Vec3::new(-40.0, 25.0, -300.0)] {
                let moved = jittered.project_point3(point) - projection.project_point3(point);
                assert!((moved.truncate() - expected).abs().max_element() < 1e-5);
                assert!(moved.z.abs() < 1e-6, "the depth stays: {moved}");
            }
            assert_eq!(temporal.resolve(true).jitter, expected);
            seen.push(expected);
        }
        assert!(seen[0] != seen[1] && seen[1] != seen[2]);
    }

    /// The matrix takes a point's place in this frame to its place in the last, also far from the origin; one infinitely
    /// far away, as the sky is, moves with the camera's turn alone.
    #[test]
    fn the_reprojection_finds_a_point_where_the_last_frame_saw_it() {
        for origin in [Vec3::ZERO, Vec3::new(8000.0, 120.0, -3000.0)] {
            let mut temporal = TemporalView::default();
            let (before, after) = (eye_at(origin), eye_at(origin + Vec3::new(0.3, -0.1, 0.5)));
            let (lens, wider) = (lens_of(45.0), lens_of(47.0));
            temporal.begin(before, lens, (SIZE, SIZE));
            assert_eq!(temporal.resolve(true).frames, 0, "nothing to reproject yet");
            temporal.begin(after, wider, (SIZE, SIZE));
            let resolve = temporal.resolve(true);
            assert!(!resolve.held, "the camera moved");
            let place = |clip: glam::Vec4| clip.truncate() / clip.w;
            let check = |now: Vec3, expected: Vec3| {
                let found = place(resolve.reprojection * now.extend(1.0));
                let off = (found - expected).truncate() * 320.0;
                assert!(off.length() < 0.01, "{now} from {origin}: {off} pixels off");
            };
            for offset in [Vec3::new(0.4, 0.2, -3.0), Vec3::new(-30.0, 12.0, -200.0)] {
                let clip = |view: Mat4, lens: Mat4| {
                    let seen = view.as_dmat4() * (origin + offset).as_dvec3().extend(1.0);
                    (lens.as_dmat4() * seen).as_vec4()
                };
                let seen = place(clip(before, lens));
                check(place(clip(after, wider)), seen);
                let last = resolve.last_view_projection;
                let off = (last.project_point3(origin + offset) - seen).truncate() * 320.0;
                // A world point eight thousand units out has lost a few thousandths of one in f32.
                assert!(
                    off.length() < 1.0,
                    "{offset} from {origin}: {off} pixels off"
                );
            }
            let sky = |lens: Mat4| place(lens * Vec3::new(0.2, -0.1, -1.0).extend(0.0));
            assert!((sky(wider).z - resolve.sky_depth).abs() < 1e-7);
            check(sky(wider), sky(lens));
        }
    }

    /// The first frame stands alone. A mean spans ten frames under a moving camera, more under a still one and most while
    /// nothing changes, which waits until a change has settled; another size is another history, in which nothing is wrong.
    #[test]
    fn a_mean_spans_more_frames_the_less_changes() {
        let mut temporal = TemporalView::default();
        let mut frame = |x: Option<f32>, unchanged: bool, size| {
            match x {
                Some(x) => drop(temporal.begin(eye_at(Vec3::X * x), lens_of(45.0), (size, size))),
                None => temporal.restart(),
            }
            let resolve = temporal.resolve(unchanged);
            let same = resolve.reprojection == Mat4::IDENTITY;
            (resolve.frames, resolve.held, same)
        };
        let small = (320, 180);
        let held = (HELD_FRAMES, true, true);
        assert_eq!(frame(Some(0.0), true, SIZE), (0, false, true));
        assert_eq!(frame(Some(0.0), true, SIZE), held);
        assert_eq!(frame(Some(0.1), true, SIZE), (MOVING_FRAMES, false, false));
        // Changes while others settle, the last of which counts.
        for unchanged in [true, false, true, false] {
            let most = if unchanged {
                MOVING_FRAMES
            } else {
                STILL_FRAMES
            };
            assert_eq!(frame(Some(0.1), unchanged, SIZE), (most, false, true));
        }
        for _ in 0..SETTLING_FRAMES {
            let settling = frame(Some(0.1), true, SIZE);
            assert_eq!(settling, (MOVING_FRAMES, false, true));
        }
        assert_eq!(frame(Some(0.1), true, SIZE), held);
        assert_eq!(frame(Some(0.2), true, SIZE), (MOVING_FRAMES, false, false));
        assert_eq!(frame(Some(0.2), true, small), (0, false, true));
        assert_eq!(frame(Some(0.2), true, small), held);
        assert_eq!(frame(None, true, small), (0, false, true));
    }

    /// A scene of another size goes on with the picture's mean, but no longer holds it; its textures are sampled as finely
    /// as the picture shows them.
    #[test]
    fn a_smaller_scene_fills_the_same_picture() {
        let mut temporal = TemporalView::default();
        let (view, projection) = (eye_at(Vec3::ZERO), lens_of(45.0));
        let half = (SIZE.0 / 2, SIZE.1 / 2);
        let mut frame = |scene| {
            let jittered = temporal.begin(view, projection, (scene, SIZE));
            let resolve = temporal.resolve(true);
            (jittered != projection, resolve.frames, resolve.held)
        };
        assert_eq!(frame(SIZE), (true, 0, false));
        assert_eq!(frame(SIZE), (true, HELD_FRAMES, true));
        assert_eq!(frame(half), (true, MOVING_FRAMES, false));
        for _ in 0..SETTLING_FRAMES {
            assert_eq!(frame(half), (true, MOVING_FRAMES, false));
        }
        assert_eq!(frame(half), (true, HELD_FRAMES, true));
        assert_eq!(mip_bias(half, SIZE), -1.0);
        assert_eq!(mip_bias(SIZE, SIZE), 0.0);
        assert_eq!(mip_bias((0, 0), (0, 0)), 0.0);
        assert_eq!(mip_bias(SIZE, half), 0.0, "never coarser");
    }

    /// A caller that opens a frame twice, or draws one it never opened, leaves no sample out and keeps no wrong history.
    #[test]
    fn a_frame_keeps_its_sample_until_it_is_resolved() {
        let mut temporal = TemporalView::default();
        assert_eq!(temporal.resolve(true), Resolve::default(), "never opened");
        let (view, projection) = (eye_at(Vec3::ZERO), lens_of(45.0));
        let first = temporal.begin(view, projection, (SIZE, SIZE));
        assert_eq!(temporal.begin(view, projection, (SIZE, SIZE)), first);
        let drawn = temporal.resolve(true);
        let again = temporal.resolve(true);
        assert_eq!((again.jitter, again.held), (drawn.jitter, true));
        assert_ne!(temporal.begin(view, projection, (SIZE, SIZE)), first);
        temporal.skip();
        assert_eq!(temporal.resolve(true), Resolve::default(), "left out");
        temporal.begin(view, projection, (SIZE, SIZE));
        assert_eq!(
            temporal.resolve(true).frames,
            0,
            "the next one stands alone"
        );
    }
}
