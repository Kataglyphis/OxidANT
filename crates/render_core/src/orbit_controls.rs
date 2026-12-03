//! How a drag turns an orbit and the wheel zooms it, which the Rust viewers' `OrbitController` and the C++ editor share.

/// Degrees of orbit per logical pixel of drag, so a HiDPI screen turns as far per hand travel as 100 %.
pub const ROTATE_DEG_PER_POINT: f32 = 0.25;
/// The share of the radius one wheel notch takes off.
pub const ZOOM_STEP: f32 = 0.1;
/// The radius range before a scene is framed: twice the default camera's 0.1 m near plane, half its 1 km far one.
pub const DEFAULT_RADIUS_RANGE: (f32, f32) = (0.2, 500.0);

/// `radius` within `range`, or within [`DEFAULT_RADIUS_RANGE`] while `range` is not a positive interval.
pub fn clamp_radius(radius: f32, range: (f32, f32)) -> f32 {
    let (low, high) = range;
    let (low, high) = if low > 0.0 && low <= high && high.is_finite() {
        (low, high)
    } else {
        DEFAULT_RADIUS_RANGE
    };
    radius.clamp(low, high)
}

/// The radius after `notches` of the wheel, positive zooming in, each by `step`, within `range`.
pub fn zoomed_radius(radius: f32, notches: f32, step: f32, range: (f32, f32)) -> f32 {
    // A power, not `1 - notches * step`: that hit zero at ten notches, and in-then-out drifted.
    let factor = (1.0 - step).max(f32::MIN_POSITIVE).powf(notches);
    if factor.is_finite() {
        clamp_radius(radius * factor, range)
    } else {
        radius
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notch_takes_the_step_off_and_out_again_returns() {
        let range = (0.5, 50.0);
        let closer = zoomed_radius(10.0, 1.0, ZOOM_STEP, range);
        assert!((closer - 9.0).abs() < 1e-5, "{closer}");
        let back = zoomed_radius(closer, -1.0, ZOOM_STEP, range);
        assert!((back - 10.0).abs() < 1e-4, "{back}");
        let ten = zoomed_radius(10.0, 10.0, ZOOM_STEP, range);
        assert!(
            ten > 3.0 && ten < 3.5,
            "ten notches must not reach zero: {ten}"
        );
    }

    #[test]
    fn the_range_holds_and_a_broken_one_falls_back_to_the_default() {
        let range = (0.5, 50.0);
        assert_eq!(zoomed_radius(10.0, 100.0, ZOOM_STEP, range), 0.5);
        assert_eq!(zoomed_radius(10.0, -100.0, ZOOM_STEP, range), 50.0);
        for broken in [
            (0.0, 50.0),
            (60.0, 50.0),
            (0.5, f32::INFINITY),
            (f32::NAN, 50.0),
        ] {
            assert_eq!(
                clamp_radius(1e9, broken),
                DEFAULT_RADIUS_RANGE.1,
                "{broken:?}"
            );
            assert_eq!(
                clamp_radius(0.0, broken),
                DEFAULT_RADIUS_RANGE.0,
                "{broken:?}"
            );
        }
        assert_eq!(
            zoomed_radius(10.0, f32::NEG_INFINITY, ZOOM_STEP, range),
            10.0
        );
        assert_eq!(zoomed_radius(10.0, f32::NAN, ZOOM_STEP, range), 10.0);
    }
}
