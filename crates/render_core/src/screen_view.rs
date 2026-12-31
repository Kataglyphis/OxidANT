//! The scene's rectangle on screen: which ray leaves a point of it, and where a place in the world lies in it.

use glam::{Vec2, Vec3};

use crate::ray::Ray;

/// How near the eye a line is cut off, in shares of its own reach.
const NEAREST: f32 = 1e-3;

/// Which corners of a box its twelve edges join, x turning fastest, then y.
pub(crate) fn box_edges() -> impl Iterator<Item = (usize, usize)> {
    [1usize, 2, 4].into_iter().flat_map(|bit| {
        let from = (0..8).filter(move |corner| corner & bit == 0);
        from.map(move |corner| (corner, corner | bit))
    })
}

/// A camera over a rectangle of `size` points, whose origin is the upper left corner with y down, as both editors count.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenView {
    pub eye: Vec3,
    /// Unit vectors along the picture's x, against its y, and into it.
    axes: [Vec3; 3],
    /// Points across a place one unit wide and one unit away.
    focal: f32,
    centre: Vec2,
}

impl ScreenView {
    /// `None` for a rectangle, an opening or a direction that shows nothing.
    pub fn new(eye: Vec3, forward: Vec3, fov_y_deg: f32, size: Vec2) -> Option<Self> {
        let forward = forward.try_normalize()?;
        // A camera that looks straight up or down has the world's x to its right.
        let right = forward.cross(Vec3::Y).try_normalize().unwrap_or(Vec3::X);
        let focal = 0.5 * size.y / (0.5 * fov_y_deg.to_radians()).tan();
        let shows = eye.is_finite() && size.x > 0.0 && focal.is_finite() && focal > 0.0;
        shows.then(|| Self {
            eye,
            axes: [right, right.cross(forward), forward],
            focal,
            centre: 0.5 * size,
        })
    }

    pub fn forward(&self) -> Vec3 {
        self.axes[2]
    }

    /// The ray under the pointer; its distances are lengths in the world.
    pub fn ray(&self, pointer: Vec2) -> Ray {
        let [right, up, forward] = self.axes;
        let aside = (pointer - self.centre) / self.focal;
        Ray {
            origin: self.eye,
            toward: (forward + aside.x * right - aside.y * up).normalize(),
        }
    }

    /// How deep `place` lies in the picture; negative behind the eye.
    fn depth(&self, place: Vec3) -> f32 {
        (place - self.eye).dot(self.axes[2])
    }

    /// The world's length of a point on screen at `place`'s depth.
    pub fn point_at(&self, place: Vec3) -> f32 {
        self.depth(place) / self.focal
    }

    /// Where `place` lies on screen, the rectangle's edges apart; `None` from the eye backwards.
    pub fn project(&self, place: Vec3) -> Option<Vec2> {
        let depth = self.depth(place);
        let from = place - self.eye;
        let aside = Vec2::new(from.dot(self.axes[0]), -from.dot(self.axes[1]));
        let at = self.centre + aside * (self.focal / depth);
        (depth > 0.0 && at.is_finite()).then_some(at)
    }

    /// The part of a line before the eye.
    pub fn line(&self, from: Vec3, to: Vec3) -> Option<[Vec2; 2]> {
        let depths = [self.depth(from), self.depth(to)];
        let near = NEAREST * (to - from).length();
        let cut = |here: Vec3, there: Vec3, depth: f32, other: f32| {
            if depth >= near {
                here
            } else {
                here.lerp(there, (near - depth) / (other - depth))
            }
        };
        if depths[0].max(depths[1]) <= near {
            return None;
        }
        let from_cut = cut(from, to, depths[0], depths[1]);
        let to_cut = cut(to, from, depths[1], depths[0]);
        Some([self.project(from_cut)?, self.project(to_cut)?])
    }

    /// The edges of a box given by its corners, x turning fastest, then y.
    pub fn box_lines(&self, corners: &[Vec3; 8]) -> Vec<[Vec2; 2]> {
        box_edges()
            .filter_map(|(from, to)| self.line(corners[from], corners[to]))
            .collect()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::orbit_camera::OrbitCamera;

    pub(crate) const SIZE: Vec2 = Vec2::new(800.0, 600.0);

    /// Ten away from the origin on +z, looking at it.
    pub(crate) fn front() -> ScreenView {
        ScreenView::new(Vec3::new(0.0, 0.0, 10.0), Vec3::NEG_Z, 45.0, SIZE).expect("it shows")
    }

    #[test]
    fn a_place_lies_where_the_renderers_matrices_draw_it() {
        let camera = OrbitCamera {
            target: Vec3::new(1.0, 2.0, 3.0),
            ..OrbitCamera::default()
        };
        let forward = camera.target - camera.eye();
        let view = ScreenView::new(camera.eye(), forward, camera.fov_y_deg, SIZE);
        let view = view.expect("it shows");
        let clip = camera.view_projection(SIZE.x / SIZE.y);
        for place in [Vec3::ZERO, camera.target, Vec3::new(2.0, 1.0, -0.5)] {
            let drawn = clip.project_point3(place).truncate();
            let drawn = SIZE * (0.5 * drawn * Vec2::new(1.0, -1.0) + 0.5);
            let at = view.project(place).expect("it is before the eye");
            assert!((at - drawn).length() < 0.05, "{at} is not {drawn}");
            let ray = view.ray(at);
            let there = ray.at((place - view.eye).length());
            assert!((there - place).length() < 1e-3, "{there} is not {place}");
        }
    }

    #[test]
    fn a_point_is_as_long_as_it_looks() {
        let view = front();
        let point = view.point_at(Vec3::ZERO);
        let apart = view.project(Vec3::X * point).expect("in sight").x - 0.5 * SIZE.x;
        assert!((apart - 1.0).abs() < 1e-3, "{apart}");
        assert_eq!(view.forward(), Vec3::NEG_Z);
    }

    #[test]
    fn a_line_ends_at_the_eye_and_one_behind_it_is_not_there() {
        let view = front();
        let behind = Vec3::new(1.0, 0.0, 20.0);
        assert_eq!(view.project(behind), None);
        assert_eq!(view.line(behind, behind + Vec3::X), None);
        let [from, to] = view.line(Vec3::X, behind).expect("half of it is seen");
        assert_eq!(view.project(Vec3::X), Some(from));
        assert!(to.x > SIZE.x, "it leaves the picture: {to}");
        assert_eq!(view.line(behind, Vec3::X), Some([to, from]));
    }

    #[test]
    fn a_box_has_twelve_edges_and_loses_those_behind_the_eye() {
        let corner = |i: usize| Vec3::new((i & 1) as f32, (i >> 1 & 1) as f32, (i >> 2) as f32);
        let whole = std::array::from_fn(corner);
        assert_eq!(front().box_lines(&whole).len(), 12);
        let through = whole.map(|c| c * Vec3::new(1.0, 1.0, 30.0));
        assert_eq!(front().box_lines(&through).len(), 8);
    }

    #[test]
    fn a_view_of_nothing_is_none_and_one_straight_down_is_one() {
        let of = |forward, fov, size| ScreenView::new(Vec3::ZERO, forward, fov, size);
        assert_eq!(of(Vec3::ZERO, 45.0, SIZE), None);
        assert_eq!(of(Vec3::X, 0.0, SIZE), None);
        assert_eq!(of(Vec3::X, 45.0, Vec2::ZERO), None);
        let down = of(Vec3::NEG_Y, 45.0, SIZE).expect("it shows the floor");
        let floor = down.project(Vec3::new(0.1, -1.0, 0.0)).expect("in sight");
        assert!(floor.x > 0.5 * SIZE.x);
    }
}
