//! A package's own device is a build value, so the lane's `test` step builds this file once more with it.
#![cfg(any(target_os = "linux", windows))]

use kataglyphis_core::config;
use kataglyphis_inference::person_detection::{
    check_requested_device, engine_device, PersonDetector,
};

const CHILD: &str = "PACKAGE_DEVICE_TEST_CHILD";

fn message<T>(result: anyhow::Result<T>) -> String {
    result
        .err()
        .map_or_else(|| "taken".into(), |e| format!("{e:#}"))
}

// A process reads the setting once, so the foreign device needs a process of its own.
#[test]
#[ignore = "needs a build with KATAGLYPHIS_PACKAGE_ORT_DEVICE=cuda"]
fn the_package_s_device_reaches_every_reader() {
    let Some(package) = option_env!("KATAGLYPHIS_PACKAGE_ORT_DEVICE") else {
        panic!("build this test with KATAGLYPHIS_PACKAGE_ORT_DEVICE=cuda");
    };
    if std::env::var_os(CHILD).is_some() {
        let refusal = format!(
            "KATAGLYPHIS_ORT_DEVICE='dnnl' is not in this package; it takes {package}, cpu and auto"
        );
        assert_eq!(message(check_requested_device()), refusal);
        assert_eq!(message(PersonDetector::new("Cargo.toml")), refusal);
        return;
    }
    assert_eq!(config::ort_device(), package);
    assert!(config::ort_device_is_chosen());
    assert_eq!(engine_device("auto"), None);
    check_requested_device().unwrap();
    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .arg("--ignored")
        .env(CHILD, "1")
        .env("KATAGLYPHIS_ORT_DEVICE", "dnnl")
        .output()
        .unwrap();
    assert!(
        child.status.success(),
        "{}",
        String::from_utf8_lossy(&child.stdout)
    );
}
