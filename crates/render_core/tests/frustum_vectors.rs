//! The frustum verdicts BeschleunigerBallett's `frustumSuite.cpp` reads too, against this crate's `Frustum`.

use std::collections::HashMap;

use glam::camera::rh::proj::directx as clip;
use glam::camera::rh::view::look_at_mat4;
use glam::{Mat4, Vec3};
use kataglyphis_render_core::frustum::Frustum;
use kataglyphis_render_core::lens;
use kataglyphis_render_core::viewport::SceneViewport;
use serde_json::Value;

/// Embedded: the Windows arm64 cross lane runs this binary on a device without the source tree.
fn vectors() -> Value {
    serde_json::from_str(include_str!("vectors/frustum_verdicts.json")).unwrap()
}

fn float(value: &Value, key: &str) -> f32 {
    value[key]
        .as_f64()
        .unwrap_or_else(|| panic!("{key}: {value}")) as f32
}

fn vec3(value: &Value, key: &str) -> Vec3 {
    let axes: Vec<f32> = value[key]
        .as_array()
        .unwrap_or_else(|| panic!("{key}: {value}"))
        .iter()
        .map(|axis| axis.as_f64().unwrap() as f32)
        .collect();
    Vec3::from_slice(&axes)
}

/// A frustum's view-projection as the camera has it and as a light has it: the camera's depth is reversed.
fn view_projections(frustum: &Value) -> [Mat4; 2] {
    if frustum["kind"].as_str() == Some("matrix") {
        let rows: [[f32; 4]; 4] = serde_json::from_value(frustum["rows"].clone()).unwrap();
        return [Mat4::from_cols_array_2d(&rows).transpose(); 2];
    }
    let view = look_at_mat4(
        vec3(frustum, "eye"),
        vec3(frustum, "target"),
        vec3(frustum, "up"),
    );
    let (near, far) = (float(frustum, "near"), float(frustum, "far"));
    let projections = match frustum["kind"].as_str() {
        Some("perspective") => {
            let (fov, aspect) = (float(frustum, "fov_y_deg"), float(frustum, "aspect"));
            [
                lens::perspective(fov, aspect, near, far, SceneViewport::FULL),
                clip::perspective(fov.to_radians(), aspect, near, far),
            ]
        }
        Some("orthographic") => {
            let [left, right] = ["left", "right"].map(|side| float(frustum, side));
            let [bottom, top] = ["bottom", "top"].map(|side| float(frustum, side));
            [clip::orthographic(left, right, bottom, top, near, far); 2]
        }
        other => panic!("an unknown frustum kind {other:?}"),
    };
    projections.map(|projection| projection * view)
}

#[test]
fn every_shared_verdict_holds() {
    let vectors = vectors();
    let frusta: HashMap<&str, [Frustum; 2]> = vectors["frusta"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(name, frustum)| {
            let planes = view_projections(frustum).map(|matrix| Frustum::from_view_proj(&matrix));
            (name.as_str(), planes)
        })
        .collect();
    let cases = vectors["cases"].as_array().unwrap();
    assert!(cases.len() >= 30, "the shared file lost its cases");
    let mut verdicts = [0usize; 4];
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let [camera, light] = &frusta[case["frustum"].as_str().unwrap()];
        let (min, max) = (vec3(case, "min"), vec3(case, "max"));
        let visible = case["visible"].as_bool().unwrap();
        let caster = case["caster"].as_bool().unwrap();
        for (whose, frustum) in [("the camera", camera), ("a light", light)] {
            let seen = frustum.intersects_aabb(min, max);
            assert_eq!(seen, visible, "{name}: visible to {whose}");
        }
        let casts = light.intersects_aabb_as_caster(min, max);
        assert_eq!(casts, caster, "{name}: caster");
        verdicts[usize::from(visible) * 2 + usize::from(caster)] += 1;
    }
    // Culled, caster only, both: a file that lost a kind of verdict would pass without them.
    assert!(
        verdicts[0] > 0 && verdicts[1] > 0 && verdicts[3] > 0,
        "{verdicts:?}"
    );
    assert_eq!(verdicts[2], 0, "a visible box always casts");
    assert_eq!(frusta.len(), 3);
}
