use super::*;

#[path = "../../../inference/tests/common/mod.rs"]
mod common;

#[test]
fn auto_comes_first_and_tract_last_on_every_target() {
    let names = devices();
    assert_eq!(names.first(), Some(&"auto"));
    assert_eq!(names.last(), Some(&"tract"));
    #[cfg(target_os = "linux")]
    assert!(
        names.contains(&"migraphx") && !names.contains(&"directml"),
        "{names:?}"
    );
    #[cfg(windows)]
    assert!(
        names.contains(&"directml") && !names.contains(&"migraphx"),
        "{names:?}"
    );
    #[cfg(target_os = "android")]
    assert_eq!(names, ["auto", "cpu", "xnnpack", "tract"]);
    #[cfg(not(any(target_os = "linux", target_os = "android", windows)))]
    assert_eq!(names, ["auto", "tract"]);
}

#[test]
fn an_unknown_device_is_refused_with_the_names_this_build_takes() {
    let error = Detector::load("unused.onnx", "npu").err().unwrap();
    let text = format!("{error:#}");
    assert!(text.contains("unknown device 'npu'"), "{text}");
    assert!(text.contains("tract"), "{text}");
}

#[test]
fn a_device_name_is_taken_in_any_case_and_padding() {
    let error = Detector::load("missing.onnx", " TRACT ").err().unwrap();
    assert!(format!("{error:#}").contains("missing.onnx"), "{error:#}");
}

#[test]
fn the_labels_are_coco_at_their_ids() {
    let names = labels();
    assert_eq!(names.len(), 80);
    assert_eq!(names[common::PERSON as usize], "person");
    assert_eq!(names[common::CAT as usize], "cat");
}

#[test]
fn tract_finds_both_cats_through_the_bridge() {
    let Some(path) = common::model() else { return };
    let (rgba, w, h) = common::photo();
    let mut detector = Detector::load(&path, "tract").unwrap();
    assert_eq!((detector.backend(), detector.device()), ("tract", "tract"));
    assert_eq!(detector.fallback_reason(), None);
    let found = detector.detect(&rgba, w, h, 0.4, None).unwrap();
    common::assert_both_cats(&found, h, w);
    let cats = detector
        .detect(&rgba, w, h, 0.4, Some(&[common::CAT]))
        .unwrap();
    assert!(cats.iter().all(|d| d.class_id == common::CAT), "{cats:?}");
}

#[test]
fn auto_loads_ort_or_names_why_tract_runs() {
    let Some(path) = common::model() else { return };
    let detector = Detector::load(&path, "auto").unwrap();
    match detector.backend() {
        "ort" => assert_eq!(detector.fallback_reason(), None),
        _ if cfg!(any(target_os = "linux", target_os = "android", windows)) => {
            assert!(detector.fallback_reason().is_some_and(|r| !r.is_empty()));
        }
        _ => assert_eq!(detector.fallback_reason(), None),
    }
}

#[test]
fn a_frame_of_the_wrong_size_is_refused_before_inference() {
    let Some(path) = common::model() else { return };
    let mut detector = Detector::load(&path, "tract").unwrap();
    let error = detector.detect(&[0; 12], 2, 2, 0.5, None).unwrap_err();
    assert_eq!(
        format!("{error:#}"),
        "an RGBA frame of 2x2 holds 16 bytes, not 12"
    );
}

#[test]
fn a_threshold_below_the_floor_keeps_the_floor() {
    let Some(path) = common::model() else { return };
    let (rgba, w, h) = common::photo();
    let mut detector = Detector::load(&path, "tract").unwrap();
    let found = detector.detect(&rgba, w, h, 0.0, None).unwrap();
    assert!(found.iter().all(|d| d.score >= SCORE_FLOOR), "{found:?}");
}

#[test]
fn a_named_ort_device_fails_on_its_own_without_trying_tract() {
    let error = Detector::load("missing.onnx", "cpu").err().unwrap();
    assert!(!format!("{error:#}").contains("tract"), "{error:#}");
}
