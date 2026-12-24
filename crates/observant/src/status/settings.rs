//! What the settings page can change while the service runs: checked, applied and kept across a restart.

use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

use kataglyphis_inference::person_detection::known_device;
use serde::{Deserialize, Serialize};

use super::{rounded, write_atomic, Status};
use crate::config::Privacy;
use crate::presence::Zone;

/// What the settings page set; each value in it wins over `catcam.toml`, which the service cannot write.
const SETTINGS_FILE: &str = "settings.json";

/// The angles `videoflip` turns a picture by, clockwise.
pub const ROTATIONS: [u32; 4] = [0, 90, 180, 270];

/// The detection score the page may set: lower counts noise as cats, higher misses them.
pub const SCORES: std::ops::RangeInclusive<f32> = 0.05..=0.95;

/// The longest name the page may give the camera.
const NAME_MAX: usize = 64;

/// The most spots the page may mark "not a cat".
const IGNORE_MAX: usize = 16;

/// The settings the page can change while the service runs; a value left out stays as it is.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rotate: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Spots marked "not a cat", as fractions of the picture; a detection over one is dropped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ignore: Option<Vec<Zone>>,
    /// The COCO classes that count, by name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub classes: Option<Vec<String>>,
    /// `auto`, or a device `GET /devices` lists; the inference thread loads it while the stream runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
}

/// What the page set in `dir`, or `None` when nothing or something damaged is there.
pub fn saved_settings(dir: &Path) -> Option<Settings> {
    let text = std::fs::read_to_string(dir.join(SETTINGS_FILE)).ok()?;
    let page: Settings = serde_json::from_str(&text).ok()?;
    // Not the device: one an update took away must not cost the camera its name and rotation.
    let others = Settings {
        device: None,
        ..page.clone()
    };
    others.validate().is_ok().then_some(page)
}

/// `classes` is one to all 80 COCO names, each once.
pub fn check_classes(classes: &[String]) -> anyhow::Result<()> {
    if classes.is_empty() {
        anyhow::bail!("classes must name at least one COCO class");
    }
    if let Some(unknown) = classes.iter().find(|c| crate::coco::id(c).is_none()) {
        anyhow::bail!(
            "{unknown:?} is no COCO class; known: {}",
            crate::coco::NAMES.join(", ")
        );
    }
    let mut seen = std::collections::HashSet::new();
    if let Some(twice) = classes.iter().find(|c| !seen.insert(c.as_str())) {
        anyhow::bail!("classes names {twice:?} twice");
    }
    Ok(())
}

impl Settings {
    /// Every value it carries, checked before any is applied, so a bad one changes nothing.
    pub fn validate(&self) -> anyhow::Result<()> {
        if let Some(degrees) = self.rotate {
            if !ROTATIONS.contains(&degrees) {
                anyhow::bail!("rotate must be 0, 90, 180 or 270 (got {degrees})");
            }
        }
        if let Some(score) = self.score {
            if !SCORES.contains(&score) {
                anyhow::bail!("score must lie in 0.05..=0.95 (got {score})");
            }
        }
        if let Some(name) = &self.name {
            let name = name.trim();
            if name.is_empty()
                || name.chars().count() > NAME_MAX
                || name.chars().any(char::is_control)
            {
                anyhow::bail!("name must be 1 to {NAME_MAX} printable characters");
            }
        }
        if let Some(classes) = &self.classes {
            check_classes(classes)?;
        }
        if let Some(device) = &self.device {
            known_device(device)?;
        }
        if let Some(zones) = &self.ignore {
            if zones.len() > IGNORE_MAX {
                anyhow::bail!("at most {IGNORE_MAX} ignored spots (got {})", zones.len());
            }
            let fraction = |v: f32| (0.0..=1.0).contains(&v);
            if let Some(bad) = zones
                .iter()
                .find(|z| !z.iter().all(|&v| fraction(v)) || z[0] >= z[2] || z[1] >= z[3])
            {
                anyhow::bail!("an ignored spot is x1, y1, x2, y2 as fractions 0 to 1, x1 < x2 and y1 < y2 (got {bad:?})");
            }
        }
        Ok(())
    }
}

/// The values in effect, the device apart: `catcam.toml`'s until the page sets its own.
pub(super) struct Chosen {
    name: Mutex<String>,
    /// The COCO classes that count, and whether every class does.
    classes: Mutex<Vec<String>>,
    pub(super) all_classes: bool,
    /// Clockwise degrees the capture turns the picture by; the capture thread follows a change.
    rotate: AtomicU32,
    /// The detection score threshold as `f32` bits; the inference thread reads it each run.
    score: AtomicU32,
    /// Spots marked "not a cat"; the inference thread reads them each run.
    ignore: Mutex<Vec<Zone>>,
    /// What the page set so far, the content of [`SETTINGS_FILE`].
    page: Mutex<Settings>,
}

impl Chosen {
    pub(super) fn new(name: &str) -> Self {
        Self {
            name: Mutex::new(name.to_owned()),
            classes: Mutex::new(vec!["cat".into()]),
            all_classes: false,
            rotate: AtomicU32::new(0),
            score: AtomicU32::new(0.25f32.to_bits()),
            ignore: Mutex::new(Vec::new()),
            page: Mutex::new(Settings::default()),
        }
    }
}

impl Status {
    /// The spots marked "not a cat".
    pub fn ignored(&self) -> Vec<Zone> {
        self.chosen
            .ignore
            .lock()
            .map(|z| z.clone())
            .unwrap_or_default()
    }

    /// The rotation `catcam.toml` asks for; one the page saved overrides it in [`Self::remember_in`].
    pub fn rotated(self, degrees: u32) -> Self {
        self.chosen.rotate.store(degrees, Ordering::Relaxed);
        self
    }

    /// The detection score `catcam.toml` asks for; one the page saved overrides it.
    pub fn scored(self, score: f32) -> Self {
        self.chosen.score.store(score.to_bits(), Ordering::Relaxed);
        self
    }

    /// The COCO classes that count; `all` keeps every class.
    pub fn watching(mut self, classes: Vec<String>, all: bool) -> Self {
        self.chosen.classes = Mutex::new(classes);
        self.chosen.all_classes = all;
        self
    }

    pub fn classes(&self) -> Vec<String> {
        self.chosen
            .classes
            .lock()
            .map(|c| c.clone())
            .unwrap_or_default()
    }

    /// The class ids the model's results keep; `None` keeps every class.
    pub fn wanted_classes(&self) -> Option<Vec<i64>> {
        (!self.chosen.all_classes).then(|| {
            self.classes()
                .iter()
                .filter_map(|c| crate::coco::id(c))
                .collect()
        })
    }

    /// What a visit is of, in words: the watched classes, or every class.
    pub fn watching_text(&self) -> String {
        if self.chosen.all_classes {
            return "any object".into();
        }
        self.chosen
            .classes
            .lock()
            .map(|classes| classes.join(", "))
            .unwrap_or_default()
    }

    /// Clockwise degrees the picture is turned by.
    pub fn rotation(&self) -> u32 {
        self.chosen.rotate.load(Ordering::Relaxed)
    }

    /// The score a detection needs to count.
    pub fn score(&self) -> f32 {
        f32::from_bits(self.chosen.score.load(Ordering::Relaxed))
    }

    /// The score to two places, so JSON says 0.45 rather than the `f32`'s 0.44999998807907104.
    pub(super) fn score_rounded(&self) -> f64 {
        (f64::from(self.score()) * 100.0).round() / 100.0
    }

    /// The camera's name, as viewers and webhook events see it.
    pub fn name(&self) -> String {
        self.chosen
            .name
            .lock()
            .map(|n| n.clone())
            .unwrap_or_default()
    }

    /// Turns the picture as the settings page does; the tests' shorthand for [`Self::apply`].
    #[cfg(test)]
    pub fn set_rotation(&self, degrees: u32) -> anyhow::Result<()> {
        self.apply(Settings {
            rotate: Some(degrees),
            ..Settings::default()
        })
    }

    /// The values the page can change, as `GET /settings` answers them.
    pub fn settings_json(&self) -> String {
        let (device, switching, error) = self
            .model
            .device
            .lock()
            .map(|d| (d.chosen.clone(), d.switching, d.error.clone()))
            .unwrap_or_default();
        serde_json::json!({
            "device": device,
            "device_switching": switching,
            "device_error": error,
            "name": self.name(),
            "rotate": self.rotation(),
            "score": self.score_rounded(),
            "ignore": rounded(&self.ignored()),
            "classes": self.classes(),
            "privacy": self.privacy,
        })
        .to_string()
    }

    /// Applies what `update` carries, all or nothing, and keeps it in the state directory.
    pub fn apply(&self, mut update: Settings) -> anyhow::Result<()> {
        update.validate()?;
        if let Some(device) = &mut update.device {
            *device = known_device(device)?;
        }
        if self.privacy == Privacy::Pixelate
            && update
                .classes
                .as_ref()
                .is_some_and(|c| *c != self.classes())
        {
            anyhow::bail!(
                "the privacy filter is on, so only observant.toml sets the classes: a box of another class would show it unblurred"
            );
        }
        let turned = update.rotate.is_some_and(|r| r != self.rotation());
        if turned && update.ignore.is_none() && !self.ignored().is_empty() {
            log::info!("the picture turned, so the spots marked not a cat no longer fit: cleared");
            update.ignore = Some(Vec::new());
        }
        self.take(&update);
        if let Some(device) = &update.device {
            self.choose_device(device);
        }
        let Ok(mut page) = self.chosen.page.lock() else {
            return Ok(());
        };
        if update.rotate.is_some() {
            page.rotate = update.rotate;
        }
        if update.score.is_some() {
            page.score = update.score;
        }
        if let Some(name) = &update.name {
            page.name = Some(name.trim().to_owned());
        }
        if update.ignore.is_some() {
            page.ignore.clone_from(&update.ignore);
        }
        if update.classes.is_some() {
            page.classes.clone_from(&update.classes);
        }
        if update.device.is_some() {
            page.device.clone_from(&update.device);
        }
        if let Some(dir) = &self.state_dir {
            write_atomic(&dir.join(SETTINGS_FILE), &serde_json::to_vec(&*page)?)?;
        }
        log::info!(
            "settings from the page: {}",
            serde_json::to_string(&update)?
        );
        Ok(())
    }

    /// Sets the values `settings` carries, the device apart; [`Settings::validate`] has passed.
    fn take(&self, settings: &Settings) {
        if let Some(degrees) = settings.rotate {
            self.chosen.rotate.store(degrees, Ordering::Relaxed);
        }
        if let Some(score) = settings.score {
            self.chosen.score.store(score.to_bits(), Ordering::Relaxed);
        }
        if let (Some(name), Ok(mut current)) = (&settings.name, self.chosen.name.lock()) {
            *current = name.trim().to_owned();
        }
        if let (Some(zones), Ok(mut current)) = (&settings.ignore, self.chosen.ignore.lock()) {
            current.clone_from(zones);
        }
        if let (Some(classes), Ok(mut current)) = (&settings.classes, self.chosen.classes.lock()) {
            current.clone_from(classes);
        }
    }

    /// What an earlier run's page set wins over the configuration again.
    pub(super) fn restore_page(&mut self, dir: &Path) {
        let Some(mut page) = saved_settings(dir) else {
            return;
        };
        if self.privacy == Privacy::Pixelate && page.classes.take().is_some() {
            log::warn!("the privacy filter is on: the classes the page once set give way to observant.toml's");
        }
        log::info!(
            "settings the page set: {}",
            serde_json::to_string(&page).unwrap_or_default()
        );
        self.take(&page);
        // The start has already loaded it, or put the reason it could not beside it.
        if let (Some(device), Ok(current)) = (&page.device, self.model.device.get_mut()) {
            device.clone_into(&mut current.chosen);
        }
        if let Ok(saved) = self.chosen.page.get_mut() {
            *saved = page;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presence::Change;

    #[test]
    fn a_turn_from_the_page_outlives_a_restart_and_wins_over_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let status = Status::new("Cam", true, 4, 4)
            .rotated(180)
            .remember_in(dir.path().to_path_buf());
        assert_eq!(
            status.rotation(),
            180,
            "catcam.toml's rotate until the page sets one"
        );
        status.set_rotation(270).unwrap();
        assert!(status.set_rotation(45).is_err());
        assert_eq!(status.rotation(), 270);

        let after = Status::new("Cam", true, 4, 4)
            .rotated(180)
            .remember_in(dir.path().to_path_buf());
        assert_eq!(after.rotation(), 270);
        let json: serde_json::Value = serde_json::from_str(&after.to_json()).unwrap();
        assert_eq!(json["rotate"], 270);
    }

    #[test]
    fn the_page_keeps_only_what_it_set_across_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let status = Status::new("From The File", true, 4, 4)
            .scored(0.25)
            .remember_in(dir.path().to_path_buf());
        status
            .apply(Settings {
                name: Some(" Futtertrog ".into()),
                ..Settings::default()
            })
            .unwrap();
        // catcam.toml's score moved meanwhile, and the page never set one: the file's counts.
        let after = Status::new("From The File", true, 4, 4)
            .scored(0.4)
            .remember_in(dir.path().to_path_buf());
        assert_eq!(after.name(), "Futtertrog");
        assert_eq!(after.score(), 0.4);
        // Two places in the JSON, not the f32's 0.4000000059604645.
        let settings: serde_json::Value = serde_json::from_str(&after.settings_json()).unwrap();
        assert_eq!(settings["score"].to_string(), "0.4");
        let json: serde_json::Value = serde_json::from_str(&after.to_json()).unwrap();
        assert_eq!(json["name"], "Futtertrog");
    }

    #[test]
    fn a_saved_device_survives_a_restart_and_an_unknown_one_costs_no_other_setting() {
        let dir = tempfile::tempdir().unwrap();
        let before = Status::new("Cam", true, 4, 4).remember_in(dir.path().to_path_buf());
        before
            .apply(Settings {
                name: Some("Futtertrog".into()),
                device: Some("CUDA:1".into()),
                ..Settings::default()
            })
            .unwrap();
        let saved = saved_settings(dir.path()).unwrap();
        assert_eq!(saved.device.as_deref(), Some("cuda:1"));
        // As main.rs builds it when the saved device did not load: chosen still, with its reason, and nothing to load.
        let after = Status::new("Cam", true, 4, 4)
            .on_device("cpu", Some("no driver".into()))
            .remember_in(dir.path().to_path_buf());
        let settings: serde_json::Value = serde_json::from_str(&after.settings_json()).unwrap();
        assert_eq!(settings["device"], "cuda:1");
        assert_eq!(settings["device_error"], "no driver");
        assert_eq!(after.device_to_load(), None);
        assert!(after
            .device_problem()
            .unwrap()
            .contains("cuda:1: no driver"));

        let gone = r#"{"name": "Futtertrog", "device": "hailo"}"#;
        std::fs::write(dir.path().join(SETTINGS_FILE), gone).unwrap();
        let after = Status::new("Cam", true, 4, 4).remember_in(dir.path().to_path_buf());
        assert_eq!(after.name(), "Futtertrog");
        let error = after
            .apply(Settings {
                device: Some("hailo".into()),
                ..Settings::default()
            })
            .unwrap_err()
            .to_string();
        assert!(error.contains("no device"), "{error}");
    }

    #[test]
    fn a_device_picked_without_a_model_waits_for_the_next_start() {
        let status = Status::new("Cam", false, 4, 4);
        let device = Some("cpu".to_owned());
        status
            .apply(Settings {
                device,
                ..Settings::default()
            })
            .unwrap();
        assert_eq!(status.device_to_load(), None);
        assert!(status.settings_json().contains(r#""device":"cpu""#));
    }

    #[test]
    fn a_settings_update_is_checked_whole_before_any_of_it_applies() {
        let status = Status::new("Cam", true, 4, 4).scored(0.25);
        let mixed = Settings {
            rotate: Some(90),
            score: Some(0.99),
            name: Some("New".into()),
            ignore: None,
            classes: None,
            device: None,
        };
        assert!(status.apply(mixed).is_err());
        assert_eq!(
            (status.rotation(), status.score(), status.name()),
            (0, 0.25, "Cam".into())
        );
        let long = Settings {
            name: Some("x".repeat(65)),
            ..Settings::default()
        };
        assert!(status.apply(long).is_err());
    }

    #[test]
    fn spots_marked_not_a_cat_are_checked_kept_and_cleared_when_the_picture_turns() {
        let dir = tempfile::tempdir().unwrap();
        let status = Status::new("Cam", true, 640, 480).remember_in(dir.path().to_path_buf());
        let rack = [0.25, 0.75, 0.75, 1.0];
        let zones = |z: Vec<Zone>| Settings {
            ignore: Some(z),
            ..Settings::default()
        };
        status.apply(zones(vec![rack])).unwrap();
        assert_eq!(status.ignored(), vec![rack]);
        let json: serde_json::Value = serde_json::from_str(&status.settings_json()).unwrap();
        assert_eq!(json["ignore"], serde_json::json!([[0.25, 0.75, 0.75, 1.0]]));
        // Kept across a restart, as every other setting the page makes.
        let again = Status::new("Cam", true, 640, 480).remember_in(dir.path().to_path_buf());
        assert_eq!(again.ignored(), vec![rack]);
        // A bad spot, or too many, changes nothing.
        for bad in [
            vec![[0.5, 0.5, 0.4, 0.9]],
            vec![[0.0, 0.0, 1.5, 1.0]],
            vec![[f32::NAN, 0.0, 1.0, 1.0]],
            vec![rack; 17],
        ] {
            assert!(status.apply(zones(bad)).is_err());
        }
        assert_eq!(status.ignored(), vec![rack]);
        // The same angle again keeps them; a turned picture no longer fits them.
        status.set_rotation(0).unwrap();
        assert_eq!(status.ignored(), vec![rack]);
        status.set_rotation(90).unwrap();
        assert!(status.ignored().is_empty());
        let again = Status::new("Cam", true, 640, 480).remember_in(dir.path().to_path_buf());
        assert!(again.ignored().is_empty());
        assert_eq!(again.rotation(), 90);
    }

    #[test]
    fn with_the_privacy_filter_no_page_changes_the_classes() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join(SETTINGS_FILE),
            r#"{"classes":["person"],"score":0.4}"#,
        )
        .unwrap();
        let status = Status::new("Cam", true, 16, 8)
            .private(Privacy::Pixelate)
            .remember_in(dir.path().into());
        // A choice the page made before the filter was on must not unblur people now.
        assert_eq!(status.classes(), vec!["cat"]);
        assert!(
            (status.score() - 0.4).abs() < 1e-6,
            "the rest of it still holds"
        );
        let person = Settings {
            classes: Some(vec!["person".into()]),
            ..Settings::default()
        };
        let err = status.apply(person).unwrap_err();
        assert!(format!("{err}").contains("privacy filter"), "{err}");
        assert_eq!(status.classes(), vec!["cat"]);
        // The page sends the classes it has with its other changes; those still go through.
        let same = Settings {
            classes: Some(vec!["cat".into()]),
            score: Some(0.5),
            ..Settings::default()
        };
        status.apply(same).unwrap();
        let json: serde_json::Value = serde_json::from_str(&status.settings_json()).unwrap();
        assert_eq!(json["privacy"], "pixelate");
        assert_eq!(json["score"], 0.5);
    }

    #[test]
    fn a_name_and_the_ignored_spots_may_reach_their_limits_but_not_pass_them() {
        let named = |n: usize| Settings {
            name: Some("x".repeat(n)),
            ..Settings::default()
        };
        assert!(named(NAME_MAX).validate().is_ok());
        assert!(named(NAME_MAX + 1).validate().is_err());
        let spots = |n: usize| Settings {
            ignore: Some(vec![[0.1, 0.1, 0.2, 0.2]; n]),
            ..Settings::default()
        };
        assert!(spots(IGNORE_MAX).validate().is_ok());
        assert!(spots(IGNORE_MAX + 1).validate().is_err());
    }

    #[test]
    fn the_watched_classes_come_from_the_settings_and_name_each_visit() {
        let status = Status::new("Cam", true, 4, 4);
        assert_eq!(status.classes(), ["cat"]);
        assert_eq!(status.wanted_classes(), Some(vec![15]));
        status
            .apply(Settings {
                classes: Some(vec!["cat".into(), "dog".into()]),
                ..Settings::default()
            })
            .unwrap();
        assert_eq!(status.wanted_classes(), Some(vec![15, 16]));
        let settings: serde_json::Value = serde_json::from_str(&status.settings_json()).unwrap();
        assert_eq!(settings["classes"], serde_json::json!(["cat", "dog"]));
        // A dog arrives: its visit says so.
        status.set_detection(
            true,
            Some(0.8),
            Some(&Change::Arrived {
                count: 1,
                best: 0.8,
                class: 16,
            }),
        );
        let json: serde_json::Value = serde_json::from_str(&status.to_json()).unwrap();
        assert_eq!(json["classes"], serde_json::json!(["cat", "dog"]));
        assert_eq!(json["detection"]["recent"][0]["class"], "dog");
        // Every class: no filter.
        assert_eq!(
            Status::new("Cam", true, 4, 4)
                .watching(vec![], true)
                .wanted_classes(),
            None
        );
    }

    #[test]
    fn a_bad_class_list_changes_nothing() {
        let status = Status::new("Cam", true, 4, 4);
        for bad in [
            vec![],
            vec!["unicorn".to_owned()],
            vec!["cat".to_owned(), "cat".to_owned()],
        ] {
            assert!(status
                .apply(Settings {
                    classes: Some(bad),
                    score: Some(0.5),
                    ..Settings::default()
                })
                .is_err());
        }
        assert_eq!(status.classes(), ["cat"]);
        assert_eq!(status.score(), 0.25);
    }

    #[test]
    fn page_classes_survive_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let before = Status::new("Cam", true, 4, 4).remember_in(dir.path().to_path_buf());
        before
            .apply(Settings {
                classes: Some(vec!["bird".into()]),
                ..Settings::default()
            })
            .unwrap();
        let after = Status::new("Cam", true, 4, 4).remember_in(dir.path().to_path_buf());
        assert_eq!(after.classes(), ["bird"]);
    }
}
