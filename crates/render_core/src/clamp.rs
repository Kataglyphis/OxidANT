//! The settings structs' clamp: a number in its editor range, one that is not finite at its default.

use std::ops::RangeInclusive;

use glam::Vec3;

/// `value` in `range`, or `fallback` in it where `value` is not finite.
pub(crate) fn within(value: f32, fallback: f32, range: &RangeInclusive<f32>) -> f32 {
    let finite = if value.is_finite() { value } else { fallback };
    finite.clamp(*range.start(), *range.end())
}

/// [`within`] for each axis.
pub(crate) fn axes_within(value: Vec3, fallback: Vec3, range: &RangeInclusive<f32>) -> Vec3 {
    Vec3::new(
        within(value.x, fallback.x, range),
        within(value.y, fallback.y, range),
        within(value.z, fallback.z, range),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_keeps_to_its_range_and_one_that_is_not_finite_takes_its_default() {
        let range = 1.0..=4.0;
        for (value, kept) in [
            (2.5, 2.5),
            (0.0, 1.0),
            (9.0, 4.0),
            (f32::NAN, 3.0),
            (f32::INFINITY, 3.0),
            (f32::NEG_INFINITY, 3.0),
        ] {
            assert_eq!(within(value, 3.0, &range), kept, "{value}");
        }
    }

    #[test]
    fn each_axis_takes_its_own_default() {
        let value = Vec3::new(f32::NAN, 9.0, f32::INFINITY);
        let kept = axes_within(value, Vec3::new(1.0, 2.0, 3.0), &(0.0..=4.0));
        assert_eq!(kept, Vec3::new(1.0, 4.0, 3.0));
    }
}
