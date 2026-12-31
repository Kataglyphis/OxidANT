//! The cat's visits: the one now, the log `/healthz` lists, the history behind the statistics, and the file that keeps them.

use std::collections::VecDeque;
use std::path::Path;
use std::time::Instant;

use serde::{Deserialize, Serialize};

use super::{rounded, write_atomic, Status};
use crate::notify::unix_now;
use crate::presence::{Change, Zone};

/// The cat's visits, kept across restarts in the state directory.
const VISITS_FILE: &str = "visits.json";

/// The visits file's name before ObservANT (2026-10-14), read when [`VISITS_FILE`] is not there yet.
const LEGACY_VISITS_FILE: &str = "cat.json";

/// The visits file in `dir`, or the one from before ObservANT when only that exists.
fn read_visits(dir: &Path) -> std::io::Result<String> {
    match std::fs::read_to_string(dir.join(VISITS_FILE)) {
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            std::fs::read_to_string(dir.join(LEGACY_VISITS_FILE))
        }
        other => other,
    }
}

/// How many visits `/healthz` lists and the state directory keeps.
const RECENT_VISITS: usize = 20;

/// How far back `/visits`, the page's statistics, reaches.
const HISTORY_DAYS: u64 = 30;

/// The most visits the history keeps, whatever their age: a month of a busy feeding trough.
const HISTORY_MAX: usize = 10_000;

/// One visit for the statistics: its arrival and, once it has left, its stay in seconds.
pub type Stay = (u64, Option<u64>);

/// Drops the visits older than [`HISTORY_DAYS`] before `now`, and any beyond [`HISTORY_MAX`].
fn prune(history: &mut VecDeque<Stay>, now: u64) {
    let since = now.saturating_sub(HISTORY_DAYS * 86_400);
    while history.back().is_some_and(|(arrived, _)| *arrived < since) {
        history.pop_back();
    }
    history.truncate(HISTORY_MAX);
}

/// One visit: when the cat was confirmed, how long it stayed once it has left, and where its boxes
/// were, which the Camera page offers to mark "not a cat" after the fact.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Visit {
    arrived: u64,
    stayed_s: Option<u64>,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        serialize_with = "serialize_rounded"
    )]
    boxes: Vec<Zone>,
    /// The COCO class it arrived as; visits from before classes keep none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    class: Option<String>,
}

fn serialize_rounded<S: serde::Serializer>(
    zones: &[Zone],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    rounded(zones).serialize(serializer)
}

/// What a restart should not forget about the cat.
#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
struct Remembered {
    last_seen: Option<u64>,
    visits: u64,
    last_score: Option<f32>,
    /// Newest first; a cat.json from before the log has none.
    #[serde(default)]
    recent: Vec<Visit>,
    /// Newest first, the last [`HISTORY_DAYS`] days; a file from before it starts from `recent`.
    #[serde(default)]
    history: Vec<Stay>,
}

#[derive(Default)]
pub(super) struct Detected {
    in_view: bool,
    last_seen: Option<u64>,
    visits: u64,
    best_score: f32,
    runs: u64,
    /// The last run saw a cat, confirmed or not.
    hit: bool,
    /// Newest first, at most [`RECENT_VISITS`].
    recent: VecDeque<Visit>,
    /// Newest first, the statistics' visits.
    history: VecDeque<Stay>,
    /// The arrival the current clip shows.
    pub(super) clip: Option<u64>,
    /// The boxes drawn into the picture now, as fractions of it.
    boxes: Vec<Zone>,
}

impl Status {
    /// Takes over the visits an earlier run kept in `dir`.
    pub(super) fn restore_visits(&mut self, dir: &Path) {
        match read_visits(dir) {
            Ok(text) => match serde_json::from_str::<Remembered>(&text) {
                Ok(r) => {
                    if let Ok(cat) = self.detected.get_mut() {
                        cat.last_seen = r.last_seen;
                        cat.visits = r.visits;
                        cat.best_score = r.last_score.unwrap_or_default();
                        cat.history = if r.history.is_empty() {
                            r.recent.iter().map(|v| (v.arrived, v.stayed_s)).collect()
                        } else {
                            r.history.into()
                        };
                        prune(&mut cat.history, unix_now());
                        cat.recent = r.recent.into_iter().take(RECENT_VISITS).collect();
                        // The service stopped with the cat in view: it stayed at least until last_seen.
                        if let (Some(open), Some(seen)) = (cat.recent.front_mut(), cat.last_seen) {
                            if open.stayed_s.is_none() {
                                open.stayed_s = Some(seen.saturating_sub(open.arrived));
                            }
                        }
                        if let (Some(open), Some(seen)) = (cat.history.front_mut(), cat.last_seen) {
                            open.1.get_or_insert(seen.saturating_sub(open.0));
                        }
                    }
                }
                Err(err) => log::warn!(
                    "{}: {err}; starting afresh",
                    dir.join(VISITS_FILE).display()
                ),
            },
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => log::warn!("{}: {err}", dir.join(VISITS_FILE).display()),
        }
    }

    /// Writes what a restart should keep; called on every arrival and departure.
    pub fn persist(&self) {
        let Some(dir) = &self.state_dir else {
            return;
        };
        let Ok(remembered) = self.detected.lock().map(|cat| Remembered {
            last_seen: cat.last_seen,
            visits: cat.visits,
            last_score: cat.last_seen.map(|_| cat.best_score),
            recent: cat.recent.iter().cloned().collect(),
            history: cat.history.iter().copied().collect(),
        }) else {
            return;
        };
        let json = serde_json::to_vec(&remembered).unwrap_or_default();
        if let Err(err) = write_atomic(&dir.join(VISITS_FILE), &json) {
            log::warn!("{}: {err}", dir.join(VISITS_FILE).display());
        }
    }

    /// The boxes drawn into the picture now, for `/healthz` and the page's "not a cat".
    pub fn set_boxes(&self, boxes: Vec<Zone>) {
        if let Ok(mut cat) = self.detected.lock() {
            cat.boxes = boxes;
        }
    }

    /// Records one inference run's view of the cat, after presence smoothing, and the visit it starts or ends.
    pub fn set_detection(&self, in_view: bool, best_score: Option<f32>, change: Option<&Change>) {
        if let Ok(mut last) = self.last_run.lock() {
            *last = Some(Instant::now());
        }
        if let Ok(mut cat) = self.detected.lock() {
            cat.runs += 1;
            cat.hit = best_score.is_some();
            cat.in_view = in_view;
            if in_view {
                cat.last_seen = Some(unix_now());
                cat.best_score = best_score.unwrap_or(cat.best_score);
            }
            match change {
                Some(Change::Arrived { class, .. }) => {
                    let now = unix_now();
                    cat.visits += 1;
                    let boxes = cat.boxes.clone();
                    cat.recent.push_front(Visit {
                        arrived: now,
                        stayed_s: None,
                        boxes,
                        class: crate::coco::name(*class).map(str::to_owned),
                    });
                    cat.recent.truncate(RECENT_VISITS);
                    cat.history.push_front((now, None));
                    prune(&mut cat.history, now);
                }
                Some(Change::Left { stayed }) => {
                    if let Some(open) = cat.recent.front_mut() {
                        open.stayed_s.get_or_insert(stayed.as_secs());
                    }
                    if let Some(open) = cat.history.front_mut() {
                        open.1.get_or_insert(stayed.as_secs());
                    }
                }
                None => {}
            }
        }
    }

    /// Model runs so far.
    pub(super) fn runs(&self) -> u64 {
        self.detected.lock().map(|c| c.runs).unwrap_or(0)
    }

    /// `/visits`: the last `HISTORY_DAYS` days' visits, newest first, each `[arrived, stayed_s]`.
    pub fn visits_json(&self) -> String {
        let since = unix_now().saturating_sub(HISTORY_DAYS * 86_400);
        let visits: Vec<Stay> = self
            .detected
            .lock()
            .map(|cat| {
                cat.history
                    .iter()
                    .copied()
                    .filter(|(t, _)| *t >= since)
                    .collect()
            })
            .unwrap_or_default();
        serde_json::json!({ "days": HISTORY_DAYS, "visits": visits }).to_string()
    }

    /// The history `/visits` serves, newest first.
    pub fn stays(&self) -> Vec<Stay> {
        self.detected
            .lock()
            .map(|cat| cat.history.iter().copied().collect())
            .unwrap_or_default()
    }

    /// A cat is in view, or the last run saw one that is not confirmed yet.
    pub fn anything_seen(&self) -> bool {
        self.detected.lock().is_ok_and(|cat| cat.in_view || cat.hit)
    }

    /// How long the visit that began at `arrived` lasted; `None` while it goes on or once it left the log.
    pub fn visit_stay(&self, arrived: u64) -> Option<u64> {
        self.detected.lock().ok().and_then(|cat| {
            cat.recent
                .iter()
                .find(|v| v.arrived == arrived)
                .and_then(|v| v.stayed_s)
        })
    }

    /// When the newest visit began, as its log entry says.
    pub fn latest_arrival(&self) -> Option<u64> {
        self.detected
            .lock()
            .ok()
            .and_then(|cat| cat.recent.front().map(|v| v.arrived))
    }

    /// `/healthz`'s `detection`.
    pub(super) fn detection_json(&self) -> serde_json::Value {
        // Copied out and released before any other lock, so no lock order has to hold by convention.
        let (in_view, last_seen, visits, best, clip, boxes, recent) = self
            .detected
            .lock()
            .map(|c| {
                (
                    c.in_view,
                    c.last_seen,
                    c.visits,
                    c.best_score,
                    c.clip,
                    rounded(&c.boxes),
                    c.recent.iter().cloned().collect::<Vec<Visit>>(),
                )
            })
            .unwrap_or_default();
        // The arrivals whose clips /arrival.mp4?t= still serves, newest first.
        let clips: Vec<u64> = self
            .clips
            .lock()
            .map(|c| c.iter().map(|(t, _)| *t).collect())
            .unwrap_or_default();
        serde_json::json!({
            "in_view": in_view,
            "last_seen": last_seen,
            "visits": visits,
            "last_score": (last_seen.is_some()).then_some(best),
            "recent": recent,
            "clip": clip,
            "clips": clips,
            "boxes": boxes,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::status::tests::{arrived, left};

    #[test]
    fn a_visit_is_counted_once_and_last_seen_stays_after_it_ends() {
        let status = Status::new("Cam", true, 4, 4);
        status.set_detection(true, Some(0.8), Some(&arrived()));
        status.set_detection(true, Some(0.6), None);
        status.set_detection(false, None, None);
        let json: serde_json::Value = serde_json::from_str(&status.to_json()).unwrap();
        assert_eq!(json["detection"]["in_view"], false);
        assert_eq!(json["detection"]["visits"], 1);
        assert_eq!(json["model_runs"], 3);
        assert!(!status.anything_seen());
        status.set_detection(false, Some(0.3), None);
        assert!(status.anything_seen());
        assert!(json["detection"]["last_seen"].as_u64().unwrap() > 0);
        assert!((json["detection"]["last_score"].as_f64().unwrap() - 0.6).abs() < 1e-6);
    }

    #[test]
    fn a_restart_remembers_the_visits_and_the_arrival_frame() {
        let dir = tempfile::tempdir().unwrap();
        let before = Status::new("Cam", true, 4, 4).remember_in(dir.path().to_path_buf());
        before.set_detection(true, Some(0.7), Some(&arrived()));
        let arrived = before.latest_arrival().unwrap();
        before.set_arrival(vec![0xFF, 0xD8, 0xFF, 0xD9], arrived);
        before.set_detection(false, None, Some(&left(42)));
        before.persist();

        let after = Status::new("Cam", true, 4, 4).remember_in(dir.path().to_path_buf());
        let json: serde_json::Value = serde_json::from_str(&after.to_json()).unwrap();
        assert_eq!(json["detection"]["visits"], 1);
        assert_eq!(json["detection"]["in_view"], false);
        assert!(json["detection"]["last_seen"].as_u64().unwrap() > 0);
        assert!((json["detection"]["last_score"].as_f64().unwrap() - 0.7).abs() < 1e-6);
        assert_eq!(
            after.arrival_jpeg(None).unwrap(),
            [0xFF, 0xD8, 0xFF, 0xD9][..]
        );
        assert_eq!(
            after.arrival_jpeg(Some(arrived)).unwrap(),
            [0xFF, 0xD8, 0xFF, 0xD9][..]
        );
        assert_eq!(json["detection"]["recent"][0]["stayed_s"], 42);
        assert!(!dir.path().join("cat.partial").exists());
    }

    #[test]
    fn the_history_counts_every_visit_with_its_stay_and_survives_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let before = Status::new("Cam", true, 4, 4).remember_in(dir.path().to_path_buf());
        for stay in [30, 90] {
            before.set_detection(true, Some(0.8), Some(&arrived()));
            before.set_detection(false, None, Some(&left(stay)));
        }
        before.set_detection(true, Some(0.8), Some(&arrived()));
        before.persist();
        let visits =
            |s: &Status| serde_json::from_str::<serde_json::Value>(&s.visits_json()).unwrap();
        let now = visits(&before);
        assert_eq!(now["days"], 30);
        let stays: Vec<_> = now["visits"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v[1].clone())
            .collect();
        assert_eq!(stays, [serde_json::Value::Null, 90.into(), 30.into()]);
        // Stopped with the cat in view, the open visit stayed at least until it was last seen.
        let after = Status::new("Cam", true, 4, 4).remember_in(dir.path().to_path_buf());
        let restored = visits(&after);
        assert_eq!(restored["visits"].as_array().unwrap().len(), 3);
        assert!(restored["visits"][0][1].is_u64(), "{restored}");
        assert_eq!(restored["visits"][1], now["visits"][1]);
    }

    #[test]
    fn an_older_visits_file_starts_the_history_and_a_visit_past_30_days_is_dropped() {
        let dir = tempfile::tempdir().unwrap();
        let now = unix_now();
        let old = now - 31 * 86_400;
        let file = serde_json::json!({
            "last_seen": now - 100,
            "visits": 2,
            "recent": [
                {"arrived": now - 200, "stayed_s": 60},
                {"arrived": now - 29 * 86_400, "stayed_s": 7},
                {"arrived": old, "stayed_s": 5},
            ],
        });
        std::fs::write(dir.path().join(VISITS_FILE), file.to_string()).unwrap();
        let status = Status::new("Cam", true, 4, 4).remember_in(dir.path().to_path_buf());
        let json: serde_json::Value = serde_json::from_str(&status.visits_json()).unwrap();
        assert_eq!(
            json["visits"],
            serde_json::json!([[now - 200, 60], [now - 29 * 86_400, 7]])
        );
    }

    #[test]
    fn a_visit_of_four_weeks_ago_is_still_served() {
        let dir = tempfile::tempdir().unwrap();
        let arrived = unix_now() - 28 * 86_400;
        let file = format!(
            r#"{{"last_seen": {arrived}, "visits": 1, "recent": [], "history": [[{arrived}, 5]]}}"#
        );
        std::fs::write(dir.path().join(VISITS_FILE), file).unwrap();
        let status = Status::new("Cam", true, 4, 4).remember_in(dir.path().to_path_buf());
        let served: serde_json::Value = serde_json::from_str(&status.visits_json()).unwrap();
        assert_eq!(served["visits"], serde_json::json!([[arrived, 5]]));
    }

    #[test]
    fn the_history_keeps_exactly_30_days_and_at_most_its_cap() {
        let now = 100 * 86_400;
        let edge = now - 30 * 86_400;
        let mut history: VecDeque<Stay> =
            [(now, None), (edge, Some(1)), (edge - 1, Some(2))].into();
        prune(&mut history, now);
        assert_eq!(history, VecDeque::from([(now, None), (edge, Some(1))]));
        let mut many: VecDeque<Stay> = (0..HISTORY_MAX as u64 + 5)
            .map(|i| (now - i, None))
            .collect();
        prune(&mut many, now);
        assert_eq!(many.len(), HISTORY_MAX);
        assert_eq!(many.front(), Some(&(now, None)));
    }

    #[test]
    fn the_log_keeps_each_visit_and_its_stay_newest_first() {
        let status = Status::new("Cam", true, 4, 4);
        status.set_detection(true, Some(0.8), Some(&arrived()));
        let json: serde_json::Value = serde_json::from_str(&status.to_json()).unwrap();
        assert!(json["detection"]["recent"][0]["arrived"].as_u64().unwrap() > 0);
        assert!(json["detection"]["recent"][0]["stayed_s"].is_null());
        status.set_detection(false, None, Some(&left(95)));
        for _ in 0..RECENT_VISITS + 4 {
            status.set_detection(true, Some(0.8), Some(&arrived()));
            status.set_detection(false, None, Some(&left(7)));
        }
        let json: serde_json::Value = serde_json::from_str(&status.to_json()).unwrap();
        let recent = json["detection"]["recent"].as_array().unwrap();
        assert_eq!(recent.len(), RECENT_VISITS);
        assert!(recent.iter().all(|v| v["stayed_s"] == 7));
        assert_eq!(json["detection"]["visits"], RECENT_VISITS + 5);
    }

    #[test]
    fn a_restart_closes_the_visit_it_cut_short_at_last_seen() {
        let dir = tempfile::tempdir().unwrap();
        let open = Remembered {
            last_seen: Some(1_000_030),
            visits: 2,
            last_score: Some(0.7),
            recent: vec![
                Visit {
                    arrived: 1_000_000,
                    stayed_s: None,
                    boxes: Vec::new(),
                    class: None,
                },
                Visit {
                    arrived: 900_000,
                    stayed_s: Some(60),
                    boxes: Vec::new(),
                    class: None,
                },
            ],
            history: Vec::new(),
        };
        std::fs::write(
            dir.path().join(VISITS_FILE),
            serde_json::to_vec(&open).unwrap(),
        )
        .unwrap();
        let status = Status::new("Cam", true, 4, 4).remember_in(dir.path().to_path_buf());
        let json: serde_json::Value = serde_json::from_str(&status.to_json()).unwrap();
        assert_eq!(json["detection"]["recent"][0]["stayed_s"], 30);
        assert_eq!(json["detection"]["recent"][1]["stayed_s"], 60);
    }

    #[test]
    fn a_cat_json_from_before_the_log_still_loads() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join(VISITS_FILE),
            r#"{"last_seen":1791763273,"visits":3,"last_score":0.76}"#,
        )
        .unwrap();
        let status = Status::new("Cam", true, 4, 4).remember_in(dir.path().to_path_buf());
        let json: serde_json::Value = serde_json::from_str(&status.to_json()).unwrap();
        assert_eq!(json["detection"]["visits"], 3);
        assert_eq!(json["detection"]["recent"], serde_json::json!([]));
    }

    #[test]
    fn a_visit_keeps_the_boxes_it_arrived_with_across_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let status = Status::new("Cam", true, 640, 480).remember_in(dir.path().to_path_buf());
        let rack = [0.25, 0.75, 0.75, 1.0];
        status.set_boxes(vec![rack]);
        status.set_detection(
            true,
            Some(0.36),
            Some(&Change::Arrived {
                count: 1,
                best: 0.36,
                class: 15,
            }),
        );
        // The boxes move on with the picture; the visit keeps the ones it arrived with.
        status.set_boxes(Vec::new());
        status.set_detection(
            false,
            None,
            Some(&Change::Left {
                stayed: std::time::Duration::from_secs(172),
            }),
        );
        status.persist();
        let recent = |s: &Status| {
            serde_json::from_str::<serde_json::Value>(&s.to_json()).unwrap()["detection"]["recent"]
                [0]
            .clone()
        };
        assert_eq!(
            recent(&status)["boxes"],
            serde_json::json!([[0.25, 0.75, 0.75, 1.0]])
        );
        let again = Status::new("Cam", true, 640, 480).remember_in(dir.path().to_path_buf());
        assert_eq!(
            recent(&again)["boxes"],
            serde_json::json!([[0.25, 0.75, 0.75, 1.0]])
        );
        assert_eq!(recent(&again)["stayed_s"], 172);
        // A fraction no f32 holds exactly is written as the three places it means.
        status.set_boxes(vec![[0.1, 0.2, 0.3, 0.4]]);
        status.set_detection(
            true,
            Some(0.5),
            Some(&Change::Arrived {
                count: 1,
                best: 0.5,
                class: 15,
            }),
        );
        assert_eq!(
            recent(&status)["boxes"],
            serde_json::json!([[0.1, 0.2, 0.3, 0.4]])
        );
        status.persist();
        let file = std::fs::read_to_string(dir.path().join(VISITS_FILE)).unwrap();
        assert!(file.contains("[0.1,0.2,0.3,0.4]"), "{file}");
    }

    #[test]
    fn healthz_lists_the_boxes_drawn_now() {
        let status = Status::new("Cam", true, 640, 480);
        let boxes = |s: &Status| {
            serde_json::from_str::<serde_json::Value>(&s.to_json()).unwrap()["detection"]["boxes"]
                .clone()
        };
        assert_eq!(boxes(&status), serde_json::json!([]));
        status.set_boxes(vec![[0.1, 0.2, 0.3, 0.4]]);
        assert_eq!(boxes(&status), serde_json::json!([[0.1, 0.2, 0.3, 0.4]]));
    }

    #[test]
    fn a_broken_or_missing_state_starts_afresh() {
        let dir = tempfile::tempdir().unwrap();
        let fresh = Status::new("Cam", true, 4, 4).remember_in(dir.path().to_path_buf());
        assert!(fresh.arrival_jpeg(None).is_none());
        std::fs::write(dir.path().join(VISITS_FILE), "{not json").unwrap();
        let status = Status::new("Cam", true, 4, 4).remember_in(dir.path().to_path_buf());
        let json: serde_json::Value = serde_json::from_str(&status.to_json()).unwrap();
        assert_eq!(json["detection"]["visits"], 0);
        assert!(json["detection"]["last_seen"].is_null());
    }

    #[test]
    fn only_a_missing_visits_file_falls_back_to_the_old_name() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(LEGACY_VISITS_FILE), "legacy").unwrap();
        assert_eq!(read_visits(dir.path()).unwrap(), "legacy");
        // A visits file that cannot be read is an error, not the old file's stale count.
        std::fs::create_dir(dir.path().join(VISITS_FILE)).unwrap();
        assert!(read_visits(dir.path()).is_err());
        std::fs::remove_dir(dir.path().join(VISITS_FILE)).unwrap();
        std::fs::write(dir.path().join(VISITS_FILE), "current").unwrap();
        assert_eq!(read_visits(dir.path()).unwrap(), "current");
    }

    #[test]
    fn the_visits_of_a_cat_cam_from_before_observant_carry_over() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join(LEGACY_VISITS_FILE),
            r#"{"last_seen":5,"visits":3,"last_score":0.5,"recent":[{"arrived":4,"stayed_s":1}]}"#,
        )
        .unwrap();
        let status = Status::new("Cam", true, 4, 4).remember_in(dir.path().to_path_buf());
        let json: serde_json::Value = serde_json::from_str(&status.to_json()).unwrap();
        assert_eq!(json["detection"]["visits"], 3);
        // From then on it keeps them under the new name.
        status.persist();
        assert!(dir.path().join(VISITS_FILE).is_file());
    }
}
