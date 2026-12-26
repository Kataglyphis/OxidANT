//! A device the probe refuses fails a request by name; `cpu` keeps its tract fallback; neither reads the environment.
#![cfg(any(target_os = "linux", windows))]

use kataglyphis_inference::person_detection::{probe_devices, PersonDetector};

fn load_error(model: &str, device: &str) -> String {
    match PersonDetector::on_device(model, device) {
        Ok(_) => panic!("{device} loaded a file that is no model"),
        Err(error) => format!("{error:#}"),
    }
}

#[test]
fn a_device_that_cannot_load_fails_by_name_and_the_cpu_falls_back() {
    let directory =
        std::env::temp_dir().join(format!("oxidant-device-request-{}", std::process::id()));
    std::fs::create_dir_all(&directory).unwrap();
    let model = directory.join("model.onnx");
    std::fs::write(&model, b"not a model").unwrap();
    let model = model.to_str().unwrap();
    // A request names its device: this one must not reach it.
    std::env::set_var("KATAGLYPHIS_ORT_DEVICE", "cuda");

    let cpu = load_error(model, "cpu");
    assert!(cpu.contains("tract could not load"), "{cpu}");
    for probe in probe_devices().iter().filter(|p| p.name != "cpu") {
        let Some(refused) = &probe.error else {
            continue;
        };
        let error = load_error(model, &probe.name);
        assert!(
            !error.contains("tract could not load"),
            "{}: {error}",
            probe.name
        );
        if refused.starts_with("ProviderUnavailable") {
            // AMD's plugin prints an uninitialised `GPU=` number, so each call's text ends differently.
            let reason = refused.split("; GPU=").next().unwrap_or(refused);
            assert!(error.contains(reason), "{}: {error}", probe.name);
        }
    }
    assert!(load_error(model, "gpu").contains("Unsupported"));
    std::fs::remove_dir_all(directory).unwrap();
}
