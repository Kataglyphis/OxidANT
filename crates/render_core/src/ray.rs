//! A ray and what it meets, for the bakes and the editor's clicks.

use glam::{Mat4, Vec3};

/// `toward` need not be a unit vector: every distance counts in its lengths, so a moved ray keeps its distances.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ray {
    pub origin: Vec3,
    pub toward: Vec3,
}

impl Ray {
    /// The ray as `matrix`'s own space has it, `None` where the matrix leaves no volume.
    pub fn within(&self, matrix: Mat4) -> Option<Self> {
        let inverse = matrix.inverse();
        let inner = Self {
            origin: inverse.transform_point3(self.origin),
            toward: inverse.transform_vector3(self.toward),
        };
        (inner.origin.is_finite() && inner.toward.is_finite() && inner.toward != Vec3::ZERO)
            .then_some(inner)
    }

    pub fn at(&self, distance: f32) -> Vec3 {
        self.origin + distance * self.toward
    }

    /// Möller and Trumbore's distance to the triangle at `corner` with the two `edges`, in (near, far), from either side.
    pub fn meets_triangle(
        &self,
        corner: Vec3,
        [first, second]: [Vec3; 2],
        near: f32,
        far: f32,
    ) -> Option<f32> {
        let across = self.toward.cross(second);
        let scale = 1.0 / first.dot(across);
        let from = self.origin - corner;
        let u = from.dot(across) * scale;
        let turned = from.cross(first);
        let v = self.toward.dot(turned) * scale;
        let distance = second.dot(turned) * scale;
        // An edge-on triangle's infinite scale makes a NaN, which fails here.
        (u >= 0.0 && v >= 0.0 && u + v <= 1.0 && distance > near && distance < far)
            .then_some(distance)
    }

    /// Whether the box is met ahead of the ray and before `far`.
    pub fn meets_box(&self, (low, high): (Vec3, Vec3), far: f32) -> bool {
        let inverse = self
            .toward
            .map(|c| if c.abs() > 1e-20 { 1.0 / c } else { 1e20 });
        let a = (low - self.origin) * inverse;
        let b = (high - self.origin) * inverse;
        let enter = a.min(b).max_element().max(0.0);
        enter <= a.max(b).min_element().min(far) * 1.000_001
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOWN: Ray = Ray {
        origin: Vec3::new(0.25, 0.25, 5.0),
        toward: Vec3::NEG_Z,
    };

    #[test]
    fn a_triangle_is_met_inside_its_edges_and_the_range_alone() {
        let edges = [Vec3::X, Vec3::Y];
        let meets = |corner, near, far| DOWN.meets_triangle(corner, edges, near, far);
        assert_eq!(meets(Vec3::ZERO, 0.0, 9.0), Some(5.0));
        assert_eq!(meets(Vec3::ZERO, 0.0, 4.0), None, "past the range");
        assert_eq!(meets(Vec3::ZERO, 6.0, 9.0), None, "before the range");
        assert_eq!(meets(Vec3::X, 0.0, 9.0), None, "beside the triangle");
        let edge_on = DOWN.meets_triangle(Vec3::ZERO, [Vec3::X, Vec3::Z], 0.0, 9.0);
        assert_eq!(edge_on, None);
    }

    #[test]
    fn a_box_is_met_ahead_and_within_reach() {
        let cube = (Vec3::ZERO, Vec3::ONE);
        assert!(DOWN.meets_box(cube, 9.0));
        assert!(!DOWN.meets_box(cube, 3.0), "it starts four away");
        let up = Ray {
            toward: Vec3::Z,
            ..DOWN
        };
        assert!(!up.meets_box(cube, 9.0), "it lies behind");
        let within = Ray {
            origin: Vec3::splat(0.5),
            ..up
        };
        assert!(within.meets_box(cube, 9.0), "from inside");
        let beside = Ray {
            origin: Vec3::new(2.0, 0.5, 5.0),
            ..DOWN
        };
        assert!(!beside.meets_box(cube, 9.0));
    }

    #[test]
    fn a_ray_keeps_its_distances_in_another_space() {
        let place = Mat4::from_scale_rotation_translation(
            Vec3::new(2.0, 3.0, 0.5),
            glam::Quat::from_rotation_y(0.7),
            Vec3::new(4.0, -1.0, 2.0),
        );
        let inner = DOWN.within(place).expect("the space has a volume");
        let there = place.transform_point3(inner.at(3.0));
        assert!((there - DOWN.at(3.0)).length() < 1e-5, "{there}");
        let flat = Mat4::from_scale(Vec3::new(1.0, 0.0, 1.0));
        assert_eq!(DOWN.within(flat), None);
    }
}
