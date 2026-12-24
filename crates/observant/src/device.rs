//! Which device the model runs on: at the start, and when the page picks another one while the stream runs.

use anyhow::Context as _;
use kataglyphis_inference::person_detection::{
    engine_device, known_device, DeviceProbe, PersonDetector, AUTO,
};

use crate::status::{Running, Status};

/// Loads `model` on a setting's `device`; `auto` is the app's own rule, a named device runs or fails.
pub fn open(model: &str, device: &str) -> anyhow::Result<PersonDetector> {
    let device = known_device(device)?;
    match engine_device(&device) {
        Some(named) => PersonDetector::on_device(model, &named),
        None => PersonDetector::new(model),
    }
    .with_context(|| format!("load ONNX model {model} on the device {device}"))
}

/// The start's detector on the page's `saved` device, else on the `configured` one. A saved one that does not load gives
/// way to `auto`, with the reason: a camera keeps detecting after a driver update breaks its GPU.
pub fn at_start<D>(
    configured: &str,
    saved: Option<&str>,
    load: impl Fn(&str) -> anyhow::Result<D>,
) -> anyhow::Result<(D, Option<String>)> {
    match load(saved.unwrap_or(configured)) {
        Err(err) if saved.is_some_and(|saved| saved != AUTO) => {
            let reason = format!("{err:#}");
            log::warn!("the device the page saved gives way to {AUTO}: {reason}");
            load(AUTO).map(|detector| (detector, Some(reason)))
        }
        loaded => loaded.map(|detector| (detector, None)),
    }
}

/// Puts the device the page picked in `running`'s place, when it picked one. The new one loads first, so one that does
/// not load leaves the old one at work and its reason in `status`.
pub(crate) fn follow<D>(
    running: &mut D,
    status: &Status,
    load: impl Fn(&str) -> anyhow::Result<(D, Running)>,
) {
    let Some(device) = status.device_to_load() else {
        return;
    };
    match load(&device) {
        Ok((detector, engine)) => {
            log::info!(
                "the model runs on {device} now ({}, {})",
                engine.backend,
                engine.provider
            );
            *running = detector;
            status.switched(&device, engine);
        }
        Err(err) => {
            log::warn!("the model stays where it runs: {err:#}");
            status.not_switched(&device, format!("{err:#}"));
        }
    }
}

/// `GET /devices`: what the probe found, as the app's own device list has it.
pub(crate) fn devices_json(probed: &[DeviceProbe]) -> String {
    let devices: Vec<_> = probed
        .iter()
        .map(|d| {
            serde_json::json!({"name": d.name, "kind": d.kind.as_str(), "adapter": d.adapter,
                               "loads": d.error.is_none(), "reason": d.error})
        })
        .collect();
    serde_json::json!({ "devices": devices }).to_string()
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;
    use crate::status::Settings;

    fn pick(status: &Status, device: &str) {
        let device = Some(device.to_owned());
        status
            .apply(Settings {
                device,
                ..Settings::default()
            })
            .unwrap();
    }

    fn json(text: &str) -> serde_json::Value {
        serde_json::from_str(text).unwrap()
    }

    /// `auto` and `cpu` load, every other device is one whose driver broke.
    fn broken_gpu(device: &str) -> anyhow::Result<String> {
        match device {
            "auto" | "cpu" => Ok(device.to_owned()),
            _ => anyhow::bail!("no driver for {device}"),
        }
    }

    #[test]
    fn a_saved_device_that_does_not_load_gives_way_to_auto_and_a_configured_one_fails() {
        let start = |configured, saved| {
            at_start(configured, saved, broken_gpu).map_err(|e| e.to_string())
        };
        assert_eq!(start("auto", None), Ok(("auto".into(), None)));
        assert_eq!(start("auto", Some("cpu")), Ok(("cpu".into(), None)));
        assert_eq!(
            start("cpu", Some("cuda")),
            Ok(("auto".into(), Some("no driver for cuda".into())))
        );
        assert_eq!(start("cuda", None), Err("no driver for cuda".into()));
    }

    #[test]
    fn a_model_that_loads_nowhere_fails_once_on_auto() {
        let tried = RefCell::new(Vec::new());
        let nowhere = |device: &str| -> anyhow::Result<()> {
            tried.borrow_mut().push(device.to_owned());
            anyhow::bail!("no model")
        };
        assert!(at_start("cpu", Some("auto"), nowhere).is_err());
        assert_eq!(*tried.borrow(), ["auto"]);
        tried.borrow_mut().clear();
        assert!(at_start("cpu", Some("cuda"), nowhere).is_err());
        assert_eq!(*tried.borrow(), ["cuda", "auto"]);
    }

    fn load(device: &str) -> anyhow::Result<(String, Running)> {
        let engine = Running {
            backend: "ort",
            provider: "xnnpack",
            fallback: None,
        };
        broken_gpu(device).map(|detector| (detector, engine))
    }

    #[test]
    fn a_picked_device_replaces_the_running_one_once() {
        let status = Status::new("Cam", true, 4, 4).running_on(Some(("tract", "cpu")));
        let mut running = "old".to_owned();
        follow(&mut running, &status, |_| -> anyhow::Result<_> {
            panic!("nobody picked a device")
        });
        pick(&status, " CPU ");
        let settings = json(&status.settings_json());
        assert_eq!(settings["device"], "cpu");
        assert_eq!(settings["device_switching"], true, "{settings}");
        follow(&mut running, &status, load);
        assert_eq!(running, "cpu");
        let settings = json(&status.settings_json());
        assert_eq!(settings["device_switching"], false, "{settings}");
        assert_eq!(settings["device_error"], serde_json::Value::Null);
        let health = json(&status.to_json());
        assert_eq!(health["backend"], "ort");
        assert_eq!(health["execution_provider"], "xnnpack");
        // The page posts its whole form, so the same device again is no switch.
        pick(&status, "cpu");
        assert_eq!(status.device_to_load(), None);
    }

    #[test]
    fn a_device_that_does_not_load_leaves_the_old_one_running_and_says_why() {
        let status = Status::new("Cam", true, 4, 4).running_on(Some(("ort", "cpu")));
        let mut running = "old".to_owned();
        pick(&status, "cuda");
        follow(&mut running, &status, load);
        assert_eq!(running, "old");
        let settings = json(&status.settings_json());
        assert_eq!(settings["device"], "cuda");
        assert_eq!(settings["device_error"], "no driver for cuda");
        assert_eq!(settings["device_switching"], false);
        assert_eq!(json(&status.to_json())["execution_provider"], "cpu");
        // Picked again, as after a driver came back, it is tried again; another device clears the reason.
        pick(&status, "cuda");
        assert_eq!(status.device_to_load().as_deref(), Some("cuda"));
        pick(&status, "auto");
        follow(&mut running, &status, load);
        assert_eq!(running, "auto");
        assert_eq!(
            json(&status.settings_json())["device_error"],
            serde_json::Value::Null
        );
    }

    #[test]
    fn a_device_picked_while_another_loads_is_the_next_one() {
        let status = Status::new("Cam", true, 4, 4);
        let mut running = "old".to_owned();
        pick(&status, "cuda");
        follow(&mut running, &status, |device| {
            pick(&status, "cpu");
            load(device)
        });
        let settings = json(&status.settings_json());
        assert_eq!(settings["device_error"], serde_json::Value::Null);
        assert_eq!(status.device_to_load().as_deref(), Some("cpu"));
    }

    #[test]
    fn an_unknown_device_is_refused_before_the_model_is_read() {
        let error = format!("{:#}", open("/no/model.onnx", "hailo").err().unwrap());
        assert!(error.contains("no device \"hailo\""), "{error}");
        let error = format!("{:#}", open("/no/model.onnx", "cpu").err().unwrap());
        assert!(error.contains("on the device cpu"), "{error}");
    }
}
