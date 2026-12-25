//! A flight through saved views: a smooth path, at each view at its time, at rest at both ends.

use crate::views::{wrapped, View, ViewCamera, PITCH_LIMIT_DEG};

#[derive(Clone, Debug, PartialEq)]
pub struct Flight {
    /// When each view is reached, the first at 0.
    times: Vec<f32>,
    /// Eye, yaw without a jump over half a turn, pitch, and the logarithms of what scales: field of view, near and far.
    points: Vec<[f32; 8]>,
}

impl Flight {
    /// `None` for fewer than two views: there is nowhere to fly.
    pub fn new(views: &[View]) -> Option<Self> {
        if views.len() < 2 {
            return None;
        }
        let mut now = 0.0;
        let mut yaw = 0.0;
        let mut times = Vec::with_capacity(views.len());
        let mut points = Vec::with_capacity(views.len());
        for (i, view) in views.iter().enumerate() {
            let camera = &view.camera;
            now += if i == 0 { 0.0 } else { view.seconds };
            yaw = if i == 0 {
                camera.yaw_deg
            } else {
                yaw + wrapped(camera.yaw_deg - yaw)
            };
            let [x, y, z] = camera.eye;
            times.push(now);
            points.push([
                x,
                y,
                z,
                yaw,
                camera.pitch(),
                camera.fov_y_deg.ln(),
                camera.near.ln(),
                camera.far.ln(),
            ]);
        }
        Some(Self { times, points })
    }

    /// How long it takes.
    pub fn seconds(&self) -> f32 {
        self.times.last().copied().unwrap_or(0.0)
    }

    /// The camera after `time` seconds; before the start and past the end it stands at the first and the last view.
    pub fn camera(&self, time: f32) -> ViewCamera {
        let last = self.points.len() - 1;
        let time = time.clamp(0.0, self.seconds());
        let i = self.times[1..last].partition_point(|&t| t <= time);
        let span = self.times[i + 1] - self.times[i];
        let t = (time - self.times[i]) / span;
        // Hermite's four weights over one span.
        let (t2, t3) = (t * t, t * t * t);
        let (from, to) = (2.0 * t3 - 3.0 * t2 + 1.0, 3.0 * t2 - 2.0 * t3);
        let (leaving, arriving) = (t3 - 2.0 * t2 + t, t3 - t2);
        let (a, b) = (self.slope(i), self.slope(i + 1));
        let at = |c: usize| {
            from * self.points[i][c]
                + to * self.points[i + 1][c]
                + span * (leaving * a[c] + arriving * b[c])
        };
        ViewCamera {
            eye: [at(0), at(1), at(2)],
            yaw_deg: wrapped(at(3)),
            pitch_deg: at(4).clamp(-PITCH_LIMIT_DEG, PITCH_LIMIT_DEG),
            fov_y_deg: at(5).exp().clamp(1.0, 170.0),
            near: at(6).exp(),
            far: at(7).exp().max(at(6).exp() * 1.001),
        }
    }

    /// The speed at view `i`: none at the ends, between them the way from the view before to the one after.
    fn slope(&self, i: usize) -> [f32; 8] {
        if i == 0 || i + 1 == self.points.len() {
            return [0.0; 8];
        }
        let time = self.times[i + 1] - self.times[i - 1];
        std::array::from_fn(|c| (self.points[i + 1][c] - self.points[i - 1][c]) / time)
    }
}

#[cfg(test)]
mod tests {
    use glam::Vec3;

    use super::*;
    use crate::views::tests::view;

    #[test]
    fn a_flight_is_at_each_view_at_its_time_and_smooth_between() {
        let mut views = vec![
            view("a", [0.0, 1.0, 0.0], 170.0),
            view("b", [10.0, 1.0, 0.0], -170.0),
            view("c", [10.0, 5.0, 8.0], -90.0),
        ];
        views[2].camera.fov_y_deg = 20.0;
        views[1].seconds = 4.0;
        assert_eq!(Flight::new(&views[..1]), None);
        let flight = Flight::new(&views).unwrap();
        assert_eq!(flight.seconds(), 6.0);
        let near = |got: ViewCamera, want: &ViewCamera| {
            let close = |a: f32, b: f32| (a - b).abs() < 1e-3 * b.abs().max(1.0);
            Vec3::from(got.eye).abs_diff_eq(Vec3::from(want.eye), 1e-3)
                && close(got.yaw_deg, want.yaw_deg)
                && close(got.pitch_deg, want.pitch_deg)
                && close(got.fov_y_deg, want.fov_y_deg)
                && close(got.near, want.near)
                && close(got.far, want.far)
        };
        for (time, i) in [(-1.0, 0), (0.0, 0), (4.0, 1), (6.0, 2), (99.0, 2)] {
            let got = flight.camera(time);
            assert!(near(got, &views[i].camera), "{time}: {got:?}");
        }
        // Over the seam at half a turn the short way: never back through 0.
        let steps: Vec<ViewCamera> = (0..=600).map(|i| flight.camera(i as f32 * 0.01)).collect();
        assert!(steps[..400].iter().all(|c| c.yaw_deg.abs() > 165.0));
        // No jump in place or speed, and at rest at both ends.
        let ways: Vec<Vec3> = steps
            .windows(2)
            .map(|w| Vec3::from(w[1].eye) - Vec3::from(w[0].eye))
            .collect();
        assert!(ways.iter().all(|way| way.length() < 0.07));
        assert!(ways.windows(2).all(|w| (w[1] - w[0]).length() < 2e-3));
        assert!(ways[0].length() < 1e-3 && ways[599].length() < 1e-3);
        assert!(ways[398].length() > 1e-2, "it does not stop on the way");
    }
}
