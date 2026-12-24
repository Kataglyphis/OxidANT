//! XNNPACK and oneDNN with the real model: each runs, names itself and finds the CPU provider's boxes, or is ProviderUnavailable.
// Windows' ORT carries both on x86_64 alone.
#![cfg(any(
    all(
        target_os = "linux",
        any(target_arch = "x86_64", target_arch = "aarch64")
    ),
    all(windows, target_arch = "x86_64")
))]

mod common;

use common::{assert_both_cats, model, photo, unavailable};
use kataglyphis_core::detection::Detection;
use kataglyphis_inference::ort_runtime::ensure_ort_loaded;
use kataglyphis_inference::person_detection::PersonDetector;

/// Intersection over union of two boxes.
fn overlap(a: &Detection, b: &Detection) -> f32 {
    let area = |d: &Detection| (d.x2 - d.x1) * (d.y2 - d.y1);
    let w = (a.x2.min(b.x2) - a.x1.max(b.x1)).max(0.0);
    let h = (a.y2.min(b.y2) - a.y1.max(b.y1)).max(0.0);
    w * h / (area(a) + area(b) - w * h)
}

/// `detector` runs on `provider` and finds both cats, and what the CPU provider is sure of within the parity script's limits.
fn assert_matches_the_cpu(path: &str, mut detector: PersonDetector, provider: &str) {
    assert_eq!(
        (detector.backend_name(), detector.execution_provider()),
        ("ort", provider)
    );
    let (rgba, w, h) = photo();
    let found = detector.infer_rgba(&rgba, w, h, 0.4, None).unwrap();
    assert_both_cats(&found, h, w);
    let mut cpu = PersonDetector::with_ort_device(path, "cpu").unwrap();
    // Above the threshold by more than the score may differ, so rounding cannot drop a box from one side.
    for sure in cpu.infer_rgba(&rgba, w, h, 0.5, None).unwrap() {
        assert!(
            found.iter().any(|d| d.class_id == sure.class_id
                && (d.score - sure.score).abs() <= 0.05
                && overlap(d, &sure) >= 0.9),
            "{sure:?} is not among {provider}'s {found:?}"
        );
    }
}

#[test]
fn xnnpack_runs_on_every_chain_architecture() {
    let Some(path) = model() else { return };
    let detector = PersonDetector::with_ort_device(&path, "xnnpack").unwrap();
    assert_matches_the_cpu(&path, detector, "xnnpack");
}

/// Whether DNNL must run: the amd64 Linux image ships oneDNN, so a missing one there is a lost library.
fn dnnl_required() -> bool {
    let amd64 = cfg!(target_arch = "x86_64");
    // On Windows oneDNN lies beside ONNX Runtime, and not every ONNX Runtime a test meets there brings it.
    amd64 && (cfg!(target_os = "linux") || beside_ort_loads("dnnl.dll"))
}

fn beside_ort_loads(library: &str) -> bool {
    let library = ensure_ort_loaded().unwrap().with_file_name(library);
    // SAFETY: loading oneDNN runs only its own initialisers, which take no arguments.
    unsafe { libloading::Library::new(library) }.is_ok()
}

#[test]
fn dnnl_runs_on_amd64_and_is_unavailable_elsewhere() {
    let Some(path) = model() else { return };
    let result = PersonDetector::with_ort_device(&path, "dnnl");
    if dnnl_required() {
        assert_matches_the_cpu(&path, result.unwrap(), "dnnl");
    } else {
        assert_eq!(unavailable(result).provider, "DnnlExecutionProvider");
    }
}

#[test]
fn the_default_session_runs_on_the_cpu_provider() {
    let Some(path) = model() else { return };
    let detector = PersonDetector::with_ort_device(&path, "cpu").unwrap();
    assert_eq!(detector.execution_provider(), "cpu");
}

#[test]
fn an_absent_gpu_provider_is_unavailable_not_a_cpu_session() {
    use kataglyphis_inference::ort_ext::{Builtin, Provider};
    use ort::ep::CUDA;
    let Some(path) = model() else { return };
    ensure_ort_loaded().unwrap();
    let cuda = Builtin(CUDA::default());
    let candidates = [
        ("cuda", cuda.name(), cuda.is_available()),
        // A plugin is available when its module is on disk; GetAvailableProviders never lists it.
        #[cfg(target_os = "linux")]
        {
            use kataglyphis_inference::ort_plugin::{PluginEp, MIGRAPHX};
            let migraphx = PluginEp(&MIGRAPHX);
            ("migraphx", migraphx.name(), migraphx.is_available())
        },
    ];
    let absent: Vec<_> = candidates
        .into_iter()
        .filter(|(_, _, available)| !available.as_ref().unwrap())
        .collect();
    assert!(
        !absent.is_empty(),
        "every GPU provider is present: nothing absent to test"
    );
    for (device, provider, _) in absent {
        let error = unavailable(PersonDetector::with_ort_device(&path, device));
        assert_eq!(error.provider, provider, "{device}");
    }
}
