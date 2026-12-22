//! Pure keyframe sampling over glTF animation tracks; [`crate::animator`] retargets the sampled values.

use glam::{Quat, Vec3, Vec4};

use crate::scene::Interpolation;

/// Returns `(i0, i1, frac, td)`: bracketing keyframes, lerp fraction in `[0,1]`, segment duration.
/// `td` is the unclamped span CUBICSPLINE tangents scale by; never substitute `frac`'s clamped one.
pub fn keyframe_lerp_indices(times: &[f32], t: f32) -> (usize, usize, f32, f32) {
    let (Some(&first), Some(&last_time)) = (times.first(), times.last()) else {
        return (0, 0, 0.0, 0.0);
    };
    // NaN fails both end tests, which left the search at 0 and underflowed `- 1`.
    if t.is_nan() || first.is_nan() || t <= first {
        return (0, 0, 0.0, 0.0);
    }
    let last = times.len() - 1;
    if last_time.is_nan() || t >= last_time {
        return (last, last, 0.0, 0.0);
    }
    // glTF sorts `times`; the clamps keep bad data in range. A key's own time starts its segment, or STEP would lag.
    let i = times
        .partition_point(|&x| x <= t)
        .saturating_sub(1)
        .min(last - 1);
    let span = times[i + 1] - times[i];
    let frac = (t - times[i]) / span.max(1e-6);
    let frac = if frac.is_finite() {
        frac.clamp(0.0, 1.0)
    } else {
        0.0
    };
    (i, i + 1, frac, span)
}

/// glTF CUBICSPLINE Hermite weights for (v0, out0, v1, in1) at `t`, tangents scaled by `td`.
pub fn cubic_spline_weights(t: f32, td: f32) -> (f32, f32, f32, f32) {
    let t2 = t * t;
    let t3 = t2 * t;
    (
        2.0 * t3 - 3.0 * t2 + 1.0,
        td * (t3 - 2.0 * t2 + t),
        -2.0 * t3 + 3.0 * t2,
        td * (t3 - t2),
    )
}

/// `mix` of two keys, but equal ones hold to the last bit: a rounding error would let a still clip seem to move.
fn between<T: Copy + PartialEq>(a: T, b: T, mix: impl Fn(T, T) -> T) -> T {
    if a == b {
        a
    } else {
        mix(a, b)
    }
}

/// Samples a translation/scale channel between keyframes `i0` and `i1` at `frac`.
/// CubicSpline stores (in-tangent, value, out-tangent) per keyframe and scales tangents by `dt`.
pub fn sample_vec3(
    values: &[Vec3],
    interp: Interpolation,
    i0: usize,
    i1: usize,
    frac: f32,
    dt: f32,
) -> Option<Vec3> {
    match interp {
        Interpolation::Step => values.get(i0).copied(),
        Interpolation::Linear => Some(between(*values.get(i0)?, *values.get(i1)?, |a, b| {
            a.lerp(b, frac)
        })),
        Interpolation::CubicSpline => {
            let p0 = *values.get(3 * i0 + 1)?;
            let m0 = *values.get(3 * i0 + 2)?;
            let m1 = *values.get(3 * i1)?;
            let p1 = *values.get(3 * i1 + 1)?;
            let (w0, w1, w2, w3) = cubic_spline_weights(frac, dt);
            Some(p0 * w0 + m0 * w1 + p1 * w2 + m1 * w3)
        }
    }
}

/// `v` as a rotation. A key stored in four normalized bytes is up to 0.8 % off unit length, which would scale the mesh.
fn unit_quat(v: Vec4) -> Quat {
    Quat::from_vec4(v.normalize_or(Vec4::W))
}

/// Samples a rotation channel; CubicSpline Hermite-blends components and renormalizes, per glTF.
pub fn sample_quat(
    values: &[Quat],
    interp: Interpolation,
    i0: usize,
    i1: usize,
    frac: f32,
    dt: f32,
) -> Option<Quat> {
    let stored = |index: usize| values.get(index).map(|q| Vec4::from_array(q.to_array()));
    let key = |index: usize| stored(index).map(unit_quat);
    match interp {
        Interpolation::Step => key(i0),
        Interpolation::Linear => Some(between(key(i0)?, key(i1)?, |a, b| a.slerp(b, frac))),
        Interpolation::CubicSpline => {
            let p0 = stored(3 * i0 + 1)?;
            let m0 = stored(3 * i0 + 2)?;
            let m1 = stored(3 * i1)?;
            let p1 = stored(3 * i1 + 1)?;
            let (w0, w1, w2, w3) = cubic_spline_weights(frac, dt);
            Some(unit_quat(p0 * w0 + m0 * w1 + p1 * w2 + m1 * w3))
        }
    }
}

/// Samples `n` morph weights; CubicSpline stores three `n`-blocks (in, value, out) per keyframe.
/// Out-of-range samples read as 0 so a malformed channel cannot panic.
pub fn sample_morph_weights(
    values: &[f32],
    n: usize,
    interp: Interpolation,
    i0: usize,
    i1: usize,
    frac: f32,
    dt: f32,
) -> Vec<f32> {
    if n == 0 {
        return Vec::new();
    }
    let at = |idx: usize| values.get(idx).copied().unwrap_or(0.0);
    match interp {
        Interpolation::Step => (0..n).map(|k| at(i0 * n + k)).collect(),
        Interpolation::Linear => (0..n)
            .map(|k| {
                let a = at(i0 * n + k);
                let b = at(i1 * n + k);
                a + (b - a) * frac
            })
            .collect(),
        Interpolation::CubicSpline => {
            let (w0, w1, w2, w3) = cubic_spline_weights(frac, dt);
            (0..n)
                .map(|k| {
                    let p0 = at(i0 * 3 * n + n + k); // value at start
                    let m0 = at(i0 * 3 * n + 2 * n + k); // out-tangent at start
                    let m1 = at(i1 * 3 * n + k); // in-tangent at end
                    let p1 = at(i1 * 3 * n + n + k); // value at end
                    p0 * w0 + m0 * w1 + p1 * w2 + m1 * w3
                })
                .collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cubic_spline_weights_collapse_to_the_keyframe_at_the_ends() {
        // At t=0 only the value0 weight is 1; at t=1 only the value1 weight is 1.
        let (a, b, c, d) = cubic_spline_weights(0.0, 3.0);
        assert!((a - 1.0).abs() < 1e-6 && b.abs() < 1e-6 && c.abs() < 1e-6 && d.abs() < 1e-6);
        let (a, b, c, d) = cubic_spline_weights(1.0, 3.0);
        assert!(a.abs() < 1e-6 && b.abs() < 1e-6 && (c - 1.0).abs() < 1e-6 && d.abs() < 1e-6);
    }

    #[test]
    fn cubic_spline_vec3_hits_keyframe_values_at_segment_ends() {
        // Layout [in0, v0, out0, in1, v1, out1]; non-zero tangents prove the ends ignore them.
        let v0 = Vec3::new(1.0, 2.0, 3.0);
        let v1 = Vec3::new(4.0, 5.0, 6.0);
        let vals = vec![
            Vec3::ONE,
            v0,
            Vec3::splat(9.0),
            Vec3::splat(-7.0),
            v1,
            Vec3::ONE,
        ];
        let start = sample_vec3(&vals, Interpolation::CubicSpline, 0, 1, 0.0, 2.0).unwrap();
        let end = sample_vec3(&vals, Interpolation::CubicSpline, 0, 1, 1.0, 2.0).unwrap();
        assert!(
            (start - v0).length() < 1e-5,
            "t=0 should be v0, got {start:?}"
        );
        assert!((end - v1).length() < 1e-5, "t=1 should be v1, got {end:?}");
    }

    #[test]
    fn cubic_spline_vec3_zero_tangents_reduce_to_smoothstep_midpoint() {
        // Zero tangents leave h00·v0 + h01·v1, and both weights are 0.5 at t=0.5.
        let vals = vec![
            Vec3::ZERO,
            Vec3::ZERO,
            Vec3::ZERO,
            Vec3::ZERO,
            Vec3::ONE,
            Vec3::ZERO,
        ];
        let mid = sample_vec3(&vals, Interpolation::CubicSpline, 0, 1, 0.5, 1.0).unwrap();
        assert!(
            (mid - Vec3::splat(0.5)).length() < 1e-5,
            "zero-tangent cubic midpoint should be 0.5, got {mid:?}"
        );
    }

    #[test]
    fn step_holds_and_linear_interpolates_vec3() {
        let vals = vec![Vec3::ZERO, Vec3::splat(2.0)];
        assert_eq!(
            sample_vec3(&vals, Interpolation::Step, 0, 1, 0.9, 1.0).unwrap(),
            Vec3::ZERO,
            "Step must hold the left keyframe"
        );
        let lin = sample_vec3(&vals, Interpolation::Linear, 0, 1, 0.5, 1.0).unwrap();
        assert!((lin - Vec3::splat(1.0)).length() < 1e-6);
    }

    #[test]
    fn a_step_changes_at_its_keys_own_time() {
        let times = [0.0, 0.5, 1.0, 1.5];
        let values: Vec<Vec3> = times.iter().map(|&t| Vec3::splat(t)).collect();
        for (t, held) in [(0.49, 0.0), (0.5, 0.5), (0.99, 0.5), (1.0, 1.0), (1.5, 1.5)] {
            let (i0, i1, frac, dt) = keyframe_lerp_indices(&times, t);
            let value = sample_vec3(&values, Interpolation::Step, i0, i1, frac, dt).unwrap();
            assert_eq!(value, Vec3::splat(held), "at {t}");
        }
    }

    #[test]
    fn equal_keys_hold_their_value_to_the_last_bit() {
        let (place, turn) = (Vec3::new(0.3, -1.7, 0.1), Quat::from_rotation_x(0.7));
        for frac in (1..100).map(|percent| percent as f32 / 100.0) {
            let at = sample_vec3(&[place; 2], Interpolation::Linear, 0, 1, frac, 1.0);
            assert_eq!(at, Some(place), "at {frac}");
            let turned = sample_quat(&[turn; 2], Interpolation::Linear, 0, 1, frac, 1.0);
            let first = sample_quat(&[turn; 2], Interpolation::Step, 0, 1, frac, 1.0);
            assert_eq!(turned, first, "at {frac}");
        }
    }

    #[test]
    fn a_rotation_stored_in_bytes_turns_without_scaling() {
        // Halves round up to 64 / 127, so these keys are 0.8 % too long.
        let byte = |sign: f32| Quat::from_xyzw(64.0, 64.0, 64.0 * sign, 64.0) / 127.0;
        let values = [byte(1.0), byte(-1.0)];
        assert!((values[0].length() - 1.0).abs() > 0.007);
        for interp in [Interpolation::Step, Interpolation::Linear] {
            let turned = sample_quat(&values, interp, 0, 1, 0.3, 1.0).unwrap();
            assert!((turned.length() - 1.0).abs() < 1e-6, "{interp:?}: {turned}");
        }
    }

    #[test]
    fn cubic_spline_quat_ends_are_the_normalized_keyframes() {
        let q0 = Quat::from_rotation_y(0.3);
        let q1 = Quat::from_rotation_y(1.1);
        let vals = vec![
            Quat::IDENTITY,
            q0,
            Quat::IDENTITY,
            Quat::IDENTITY,
            q1,
            Quat::IDENTITY,
        ];
        let start = sample_quat(&vals, Interpolation::CubicSpline, 0, 1, 0.0, 1.0).unwrap();
        let end = sample_quat(&vals, Interpolation::CubicSpline, 0, 1, 1.0, 1.0).unwrap();
        // dot ~= 1 means (near-)identical orientation (sign-agnostic).
        assert!(start.dot(q0).abs() > 0.999, "t=0 should match q0");
        assert!(end.dot(q1).abs() > 0.999, "t=1 should match q1");
        assert!(
            (start.length() - 1.0).abs() < 1e-5,
            "result must be a unit quaternion"
        );
    }

    #[test]
    fn morph_weights_linear_and_step_stride_two_targets() {
        // 2 targets, 2 keyframes, flattened [k0t0, k0t1, k1t0, k1t1].
        let vals = vec![0.0, 1.0, 1.0, 3.0];
        let lin = sample_morph_weights(&vals, 2, Interpolation::Linear, 0, 1, 0.5, 1.0);
        assert_eq!(lin, vec![0.5, 2.0], "each target lerps independently");
        let step = sample_morph_weights(&vals, 2, Interpolation::Step, 0, 1, 0.9, 1.0);
        assert_eq!(
            step,
            vec![0.0, 1.0],
            "Step holds the left keyframe per target"
        );
    }

    #[test]
    fn morph_weights_cubic_hits_keyframe_values_at_ends() {
        // Layout [in0, v0, out0, in1, v1, out1]; non-zero tangents prove the ends ignore them.
        let vals = vec![9.0, 0.2, -4.0, 7.0, 0.8, -3.0];
        let start = sample_morph_weights(&vals, 1, Interpolation::CubicSpline, 0, 1, 0.0, 1.0);
        let end = sample_morph_weights(&vals, 1, Interpolation::CubicSpline, 0, 1, 1.0, 1.0);
        assert!(
            (start[0] - 0.2).abs() < 1e-5,
            "t=0 is value0, got {}",
            start[0]
        );
        assert!((end[0] - 0.8).abs() < 1e-5, "t=1 is value1, got {}", end[0]);
    }

    #[test]
    fn keyframe_lookup_matches_a_linear_scan_over_many_times() {
        // Irregularly spaced sorted times.
        let times: Vec<f32> = (0..64)
            .map(|i| i as f32 * 0.37 + (i as f32 * 1.7).sin() * 0.1)
            .scan(0.0, |acc, x| {
                *acc += x.max(0.01);
                Some(*acc)
            })
            .collect();

        fn linear_scan(times: &[f32], t: f32) -> (usize, usize, f32) {
            if times.is_empty() {
                return (0, 0, 0.0);
            }
            if t <= times[0] {
                return (0, 0, 0.0);
            }
            if t >= *times.last().unwrap() {
                let last = times.len() - 1;
                return (last, last, 0.0);
            }
            let mut i = 0;
            while i + 1 < times.len() && times[i + 1] <= t {
                i += 1;
            }
            let span = (times[i + 1] - times[i]).max(1e-6);
            (i, i + 1, (t - times[i]) / span)
        }

        let mut probes: Vec<f32> = vec![times[0] - 1.0, *times.last().unwrap() + 1.0];
        for &kt in &times {
            probes.push(kt);
        }
        for w in times.windows(2) {
            probes.push((w[0] + w[1]) * 0.5);
        }

        for t in probes {
            let (i0, i1, frac, _dt) = keyframe_lerp_indices(&times, t);
            let (ei0, ei1, efrac) = linear_scan(&times, t);
            assert_eq!((i0, i1), (ei0, ei1), "index mismatch at t={t}");
            assert!(
                (frac - efrac).abs() < 1e-6,
                "frac mismatch at t={t}: got {frac}, expected {efrac}"
            );
        }
    }

    #[test]
    fn keyframe_lookup_returns_the_segment_duration() {
        let times = [0.0, 1.0, 3.0, 6.0];
        let (i0, i1, _frac, dt) = keyframe_lerp_indices(&times, 2.0);
        assert_eq!((i0, i1), (1, 2));
        assert!((dt - (times[2] - times[1])).abs() < 1e-6);

        let (i0, i1, _frac, dt) = keyframe_lerp_indices(&times, -1.0);
        assert_eq!((i0, i1), (0, 0));
        assert_eq!(dt, 0.0);

        let (i0, i1, _frac, dt) = keyframe_lerp_indices(&times, 10.0);
        assert_eq!((i0, i1), (3, 3));
        assert_eq!(dt, 0.0);
    }

    #[test]
    fn nan_times_or_a_nan_time_never_panic() {
        // Both end tests fail for NaN, which left the search at 0 and underflowed.
        for (times, t) in [
            (&[f32::NAN][..], 0.5),
            (&[f32::NAN, 1.0][..], 0.5),
            (&[0.0, f32::NAN, 2.0][..], 1.0),
            (&[0.0, 1.0][..], f32::NAN),
            (&[0.0, 1.0][..], f32::INFINITY),
        ] {
            let (i0, i1, frac, _dt) = keyframe_lerp_indices(times, t);
            assert!(
                i0 < times.len() && i1 < times.len(),
                "indices out of range for {times:?} at {t}"
            );
            assert!(
                (0.0..=1.0).contains(&frac),
                "frac {frac} for {times:?} at {t}"
            );
        }
    }

    #[test]
    fn morph_weights_out_of_range_falls_back_to_zero() {
        // A malformed/short channel must not panic; missing samples read 0.
        let vals = vec![0.5];
        let w = sample_morph_weights(&vals, 3, Interpolation::Linear, 0, 1, 0.5, 1.0);
        assert_eq!(w.len(), 3);
        assert_eq!(w[1], 0.0);
        assert_eq!(w[2], 0.0);
        assert!(sample_morph_weights(&vals, 0, Interpolation::Linear, 0, 1, 0.5, 1.0).is_empty());
    }
}
