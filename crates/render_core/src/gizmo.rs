//! The handles that move and turn the model on screen: three arrows and three rings along the world's axes.

use glam::{EulerRot, Quat, Vec2, Vec3};

use crate::model_transform::ModelTransform;
use crate::ray::Ray;
use crate::screen_view::ScreenView;

/// Points from the middle to an arrow's tip, whatever the distance.
const ARROW: f32 = 90.0;
/// Where an arrow starts, as a share of its length: the middle stays free for the orbit's drag.
const ARROW_FROM: f32 = 0.2;
const RING: f32 = 0.75;
const RING_PARTS: usize = 48;
/// Points beside a line that still grab it.
const REACH: f32 = 7.0;
/// How far an axis may point at the eye and still have an arrow, as a cosine.
const ARROW_SEEN: f32 = 0.97;
/// How flat a ring may lie to the eye and still be turned by the angle under the pointer, as a cosine.
const RING_OPEN: f32 = 0.3;

/// What a handle does, along or about the world axis with that number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    Move(usize),
    Turn(usize),
}

/// A stroke to draw, in the view's points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    pub from: Vec2,
    pub to: Vec2,
    pub handle: Handle,
    /// Held, or under the pointer.
    pub hot: bool,
}

/// The model as the handles see it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub transform: ModelTransform,
    /// The middle of the model in its own space, which the handles sit on and a turn keeps in place.
    pub pivot: Vec3,
}

/// The handles, and the drag that holds one.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gizmo {
    held: Option<Held>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Held {
    handle: Handle,
    /// The model as the drag began, which every step of it starts from.
    start: Placed,
    grip: Vec2,
}

impl Placed {
    fn middle(&self) -> Vec3 {
        self.transform.matrix().transform_point3(self.pivot)
    }

    /// Moved by `offset` in the world.
    fn moved(&self, offset: Vec3) -> ModelTransform {
        ModelTransform {
            position: self.transform.position + offset,
            ..self.transform
        }
    }

    /// Turned about its middle by `angle` around the world's `axis`.
    fn turned(&self, axis: Vec3, angle: f32) -> ModelTransform {
        let rotation = Quat::from_axis_angle(axis, angle)
            * Quat::from_mat4(&self.transform.matrix()).normalize();
        ModelTransform {
            position: self.middle() - rotation * self.pivot,
            rotation_deg: degrees_near(rotation, self.transform.rotation_deg),
        }
    }
}

impl Gizmo {
    pub fn is_held(&self) -> bool {
        self.held.is_some()
    }

    /// The handle held, else the one `pointer` would grab.
    pub fn hot(&self, view: &ScreenView, at: &Placed, pointer: Option<Vec2>) -> Option<Handle> {
        match self.held {
            Some(held) => Some(held.handle),
            None => under(&strokes(view, at.middle()), pointer?),
        }
    }

    /// Every stroke of the handles, the hot one marked.
    pub fn strokes(&self, view: &ScreenView, at: &Placed, pointer: Option<Vec2>) -> Vec<Stroke> {
        let hot = self.hot(view, at, pointer);
        let mut strokes = strokes(view, at.middle());
        for stroke in &mut strokes {
            stroke.hot = hot == Some(stroke.handle);
        }
        strokes
    }

    /// Takes hold of what lies under `pointer`; false where nothing does.
    pub fn press(&mut self, view: &ScreenView, at: &Placed, pointer: Vec2) -> bool {
        self.held = under(&strokes(view, at.middle()), pointer).map(|handle| Held {
            handle,
            start: *at,
            grip: pointer,
        });
        self.is_held()
    }

    /// The model's transform with the held handle dragged to `pointer`; `None` while nothing is held or where the
    /// pointer says nothing about it.
    pub fn drag(&self, view: &ScreenView, pointer: Vec2) -> Option<ModelTransform> {
        let Held {
            handle,
            start,
            grip,
        } = self.held?;
        let middle = start.middle();
        let moved = match handle {
            Handle::Move(axis) => {
                let axis = Vec3::AXES[axis];
                let along = |pointer| along_line(&view.ray(pointer), middle, axis);
                start.moved((along(pointer)? - along(grip)?) * axis)
            }
            Handle::Turn(axis) => {
                let axis = Vec3::AXES[axis];
                start.turned(axis, turn(view, middle, axis, [grip, pointer])?)
            }
        };
        moved.matrix().is_finite().then_some(moved)
    }

    pub fn release(&mut self) {
        self.held = None;
    }
}

/// The strokes of every handle a view of `middle` shows, none hot.
fn strokes(view: &ScreenView, middle: Vec3) -> Vec<Stroke> {
    let length = ARROW * view.point_at(middle);
    if length <= 0.0 || !length.is_finite() {
        return Vec::new();
    }
    let toward = (middle - view.eye).normalize_or_zero();
    let mut strokes = Vec::new();
    for (index, axis) in Vec3::AXES.into_iter().enumerate() {
        let mut draw = |handle, line: Option<[Vec2; 2]>| {
            strokes.extend(line.map(|[from, to]| Stroke {
                from,
                to,
                handle,
                hot: false,
            }));
        };
        if axis.dot(toward).abs() < ARROW_SEEN {
            let tip = middle + length * axis;
            let shaft = view.line(middle + ARROW_FROM * length * axis, tip);
            draw(Handle::Move(index), shaft);
            let aside = 0.05 * length * axis.cross(toward).normalize_or_zero();
            for side in [aside, -aside] {
                let barb = tip - 0.12 * length * axis + side;
                draw(Handle::Move(index), view.line(barb, tip));
            }
        }
        // Only the half before the middle, so a ring reads as one and its far side grabs nothing.
        let [u, v] = [Vec3::AXES[(index + 1) % 3], Vec3::AXES[(index + 2) % 3]];
        let at = |part: usize| {
            let angle = part as f32 / RING_PARTS as f32 * std::f32::consts::TAU;
            RING * (angle.cos() * u + angle.sin() * v)
        };
        let open = axis.dot(toward).abs() > ARROW_SEEN;
        for part in 0..RING_PARTS {
            let [from, to] = [at(part), at(part + 1)];
            if open || (from + to).dot(toward) < 0.0 {
                let line = view.line(middle + length * from, middle + length * to);
                draw(Handle::Turn(index), line);
            }
        }
    }
    strokes
}

/// The handle whose stroke lies nearest to `pointer`, within reach. An arrow goes before a ring: a ring on its edge lies
/// along two of them, and has its other half to be grabbed by.
fn under(strokes: &[Stroke], pointer: Vec2) -> Option<Handle> {
    let nearest = |arrows: bool| {
        let mut nearest = (REACH, None);
        for stroke in strokes {
            let distance = distance_to_segment(pointer, stroke.from, stroke.to);
            if matches!(stroke.handle, Handle::Move(_)) == arrows && distance < nearest.0 {
                nearest = (distance, Some(stroke.handle));
            }
        }
        nearest.1
    };
    nearest(true).or_else(|| nearest(false))
}

fn distance_to_segment(point: Vec2, from: Vec2, to: Vec2) -> f32 {
    let along = to - from;
    let share = (point - from).dot(along) / along.length_squared().max(f32::MIN_POSITIVE);
    (from + share.clamp(0.0, 1.0) * along - point).length()
}

/// How far along `axis` from `middle` the line comes nearest to `ray`; `None` where they run side by side.
fn along_line(ray: &Ray, middle: Vec3, axis: Vec3) -> Option<f32> {
    let from = ray.origin - middle;
    let shared = axis.dot(ray.toward);
    let apart = 1.0 - shared * shared;
    (apart > 1e-4).then(|| (axis.dot(from) - shared * ray.toward.dot(from)) / apart)
}

/// The angle about `axis` through `middle` between two places of the pointer.
fn turn(view: &ScreenView, middle: Vec3, axis: Vec3, [grip, pointer]: [Vec2; 2]) -> Option<f32> {
    let toward = (middle - view.eye).normalize_or_zero();
    if axis.dot(toward).abs() > RING_OPEN {
        let spoke = |pointer| {
            let ray = view.ray(pointer);
            let distance = axis.dot(middle - ray.origin) / axis.dot(ray.toward);
            (distance > 0.0 && distance.is_finite()).then(|| ray.at(distance) - middle)
        };
        let (from, to) = (spoke(grip)?, spoke(pointer)?);
        return Some(axis.dot(from.cross(to)).atan2(from.dot(to)));
    }
    // Seen from its edge, a ring turns like a wheel under a finger: by the way across its nearest point.
    let across = toward.cross(axis).normalize_or_zero();
    let radius = RING * ARROW;
    let step = radius * view.point_at(middle);
    let [from, to] = view.line(middle, middle + step * across)?;
    Some((pointer - grip).dot((to - from) / (to - from).length()) / radius)
}

/// `rotation` as the model's degrees about x, y and z, out of all that say the same the ones nearest to `before`.
fn degrees_near(rotation: Quat, before: Vec3) -> Vec3 {
    let (z, y, x) = rotation.to_euler(EulerRot::ZYX);
    let one = Vec3::new(x, y, z).map(f32::to_degrees);
    let other = Vec3::new(one.x + 180.0, 180.0 - one.y, one.z + 180.0);
    let [one, other] = [one, other].map(|degrees| {
        let turns = ((before - degrees) / 360.0).round();
        degrees + 360.0 * turns
    });
    if one.distance_squared(before) <= other.distance_squared(before) {
        one
    } else {
        other
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen_view::tests::{front, SIZE};

    const MIDDLE: Vec2 = Vec2::new(0.5 * SIZE.x, 0.5 * SIZE.y);

    fn at_origin() -> Placed {
        Placed {
            transform: ModelTransform::default(),
            pivot: Vec3::ZERO,
        }
    }

    /// Over the shoulder, so that every arrow and every ring is seen.
    fn aslant() -> ScreenView {
        let eye = Vec3::new(6.0, 6.0, 7.0);
        ScreenView::new(eye, -eye, 45.0, SIZE).expect("it shows")
    }

    /// The middle of the longest stroke that grabs `handle` there.
    fn grip_of(view: &ScreenView, at: &Placed, handle: Handle) -> Vec2 {
        let strokes = strokes(view, at.middle());
        let middle = |stroke: &Stroke| 0.5 * (stroke.from + stroke.to);
        let grabs = |stroke: &&Stroke| under(&strokes, middle(stroke)) == Some(handle);
        let longest = strokes.iter().filter(grabs).max_by(|a, b| {
            let length = |stroke: &Stroke| stroke.from.distance(stroke.to);
            length(a).total_cmp(&length(b))
        });
        middle(longest.expect("the handle can be grabbed"))
    }

    #[test]
    fn an_arrow_moves_the_model_along_its_axis_as_far_as_the_pointer_goes() {
        let view = aslant();
        for (axis, along) in Vec3::AXES.into_iter().enumerate() {
            let mut gizmo = Gizmo::default();
            let at = Placed {
                transform: ModelTransform {
                    position: Vec3::new(0.3, -0.2, 0.1),
                    rotation_deg: Vec3::new(10.0, 20.0, 30.0),
                },
                pivot: Vec3::new(0.2, 0.0, 0.1),
            };
            let grip = grip_of(&view, &at, Handle::Move(axis));
            assert!(gizmo.press(&view, &at, grip));
            assert_eq!(gizmo.hot(&view, &at, None), Some(Handle::Move(axis)));
            // The place of the axis under the grip, moved on by one, is where the pointer goes.
            let held = along_line(&view.ray(grip), at.middle(), along).expect("they cross");
            let goal = view.project(at.middle() + (held + 1.0) * along);
            let moved = gizmo
                .drag(&view, goal.expect("in sight"))
                .expect("it moves");
            let offset = moved.position - at.transform.position;
            assert!((offset - along).length() < 0.02, "{offset} is not {along}");
            assert_eq!(moved.rotation_deg, at.transform.rotation_deg);
        }
    }

    #[test]
    fn a_ring_turns_the_model_about_its_middle_which_stays_put() {
        let view = aslant();
        for (axis, about) in Vec3::AXES.into_iter().enumerate() {
            let mut gizmo = Gizmo::default();
            let at = Placed {
                transform: ModelTransform {
                    position: Vec3::new(0.1, 0.0, 0.0),
                    rotation_deg: Vec3::new(0.0, 45.0, 0.0),
                },
                pivot: Vec3::new(1.0, 0.0, 0.0),
            };
            let grip = grip_of(&view, &at, Handle::Turn(axis));
            assert!(gizmo.press(&view, &at, grip));
            let ray = view.ray(grip);
            let distance = about.dot(at.middle() - ray.origin) / about.dot(ray.toward);
            let spoke = Quat::from_axis_angle(about, 0.5) * (ray.at(distance) - at.middle());
            let goal = view.project(at.middle() + spoke).expect("in sight");
            let moved = gizmo.drag(&view, goal).expect("it turns");
            let expected =
                Quat::from_axis_angle(about, 0.5) * Quat::from_rotation_y(45f32.to_radians());
            let turned = Quat::from_mat4(&moved.matrix());
            assert!(turned.angle_between(expected) < 2e-3, "{axis}: {moved:?}");
            let middle = Placed {
                transform: moved,
                ..at
            }
            .middle();
            assert!((middle - at.middle()).length() < 1e-4, "{middle}");
        }
    }

    #[test]
    fn a_ring_on_its_edge_turns_by_the_way_across_it() {
        let view = front();
        let mut gizmo = Gizmo::default();
        let grip = MIDDLE - Vec2::new(30.0, 0.0);
        assert!(gizmo.press(&view, &at_origin(), grip));
        assert_eq!(
            gizmo.hot(&view, &at_origin(), None),
            Some(Handle::Turn(1)),
            "about y, which runs left to right here"
        );
        let quarter = std::f32::consts::FRAC_PI_2 * RING * ARROW;
        let turned = gizmo.drag(&view, grip + Vec2::new(quarter, 9.0));
        let turned = turned.expect("it turns").rotation_deg;
        assert!(
            (turned - Vec3::new(0.0, 90.0, 0.0)).length() < 0.1,
            "{turned}"
        );
    }

    #[test]
    fn what_lies_under_the_pointer_is_hot_and_an_arrow_at_the_eye_is_not_there() {
        let (view, gizmo) = (front(), Gizmo::default());
        let hot = |pointer| gizmo.hot(&view, &at_origin(), pointer);
        assert_eq!(
            hot(Some(MIDDLE + Vec2::new(85.0, 1.0))),
            Some(Handle::Move(0))
        );
        assert_eq!(
            hot(Some(MIDDLE - Vec2::new(1.0, 85.0))),
            Some(Handle::Move(1))
        );
        // The ring about x stands on its edge along the y arrow, which has its upper half.
        let up = Vec2::new(0.0, -50.0);
        assert_eq!(hot(Some(MIDDLE + up)), Some(Handle::Move(1)));
        assert_eq!(hot(Some(MIDDLE - up)), Some(Handle::Turn(0)));
        let diagonal = Vec2::splat(RING * ARROW * std::f32::consts::FRAC_1_SQRT_2);
        assert_eq!(hot(Some(MIDDLE - diagonal)), Some(Handle::Turn(2)));
        assert_eq!(hot(Some(MIDDLE + Vec2::splat(200.0))), None);
        assert_eq!(hot(None), None);
        let strokes = gizmo.strokes(&view, &at_origin(), Some(MIDDLE + Vec2::new(85.0, 1.0)));
        assert!(strokes.iter().all(|s| s.handle != Handle::Move(2)));
        let hot = strokes.iter().filter(|stroke| stroke.hot);
        assert_eq!(hot.count(), 3, "the shaft and its two barbs");
    }

    #[test]
    fn nothing_is_dragged_without_a_grip_or_behind_the_eye() {
        let view = front();
        let mut gizmo = Gizmo::default();
        assert!(!gizmo.press(&view, &at_origin(), Vec2::ZERO));
        assert_eq!(gizmo.drag(&view, MIDDLE), None);
        assert!(gizmo.press(&view, &at_origin(), MIDDLE + Vec2::new(85.0, 0.0)));
        assert!(gizmo.is_held());
        gizmo.release();
        assert!(!gizmo.is_held());
        let behind = Placed {
            pivot: Vec3::new(0.0, 0.0, 20.0),
            ..at_origin()
        };
        assert_eq!(gizmo.strokes(&view, &behind, None), []);
        let side = Vec3::Z;
        assert_eq!(along_line(&view.ray(MIDDLE), Vec3::ZERO, side), None);
    }

    #[test]
    fn the_degrees_stay_near_the_ones_before() {
        for before in [
            Vec3::new(0.0, 100.0, 0.0),
            Vec3::new(350.0, -20.0, 725.0),
            Vec3::new(-170.0, 130.0, 60.0),
        ] {
            let of = |degrees: Vec3| ModelTransform {
                rotation_deg: degrees,
                ..ModelTransform::default()
            };
            let rotation = Quat::from_mat4(&of(before).matrix());
            let read = degrees_near(rotation, before);
            assert!((read - before).length() < 0.05, "{read} is not {before}");
        }
    }
}
