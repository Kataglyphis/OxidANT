//! The files kept per arrival, a picture and a clip each: the last few, in memory and in the state directory.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use super::{write_atomic, Status};

/// The frame of the last arrival as an earlier version kept it; taken over as that arrival's.
const LEGACY_ARRIVAL_FILE: &str = "arrival.jpg";

/// How many arrivals' clips and pictures stay addressable: a false visit must not replace the ones a
/// notification links.
const CLIPS_KEPT: usize = 5;

/// How far a requested arrival time may be from a kept clip's or picture's and still name it.
const CLIP_TIME_SLACK_S: u64 = 2;

/// A kind of file kept per arrival in the state directory, `<prefix><arrival time><suffix>`.
#[derive(Clone, Copy)]
struct Kept {
    prefix: &'static str,
    suffix: &'static str,
}

const CLIPS: Kept = Kept {
    prefix: "clip-",
    suffix: ".mp4",
};

const PHOTOS: Kept = Kept {
    prefix: "arrival-",
    suffix: ".jpg",
};

impl Kept {
    fn file(self, arrived: u64) -> String {
        format!("{}{arrived}{}", self.prefix, self.suffix)
    }
}

/// The newest of `store`, or with `at` the one kept for the arrival at that time.
fn pick(store: &Mutex<VecDeque<(u64, bytes::Bytes)>>, at: Option<u64>) -> Option<bytes::Bytes> {
    let kept = store.lock().ok()?;
    match at {
        None => kept.front().map(|(_, bytes)| bytes.clone()),
        Some(at) => kept
            .iter()
            .filter(|(t, _)| t.abs_diff(at) <= CLIP_TIME_SLACK_S)
            .min_by_key(|(t, _)| t.abs_diff(at))
            .map(|(_, bytes)| bytes.clone()),
    }
}

/// An earlier version's single `arrival.jpg` becomes the photo of the arrival at `arrived`.
fn adopt_legacy_photo(dir: &Path, arrived: u64) {
    let legacy = dir.join(LEGACY_ARRIVAL_FILE);
    if legacy.is_file() {
        let adopted = dir.join(PHOTOS.file(arrived));
        if let Err(err) = std::fs::rename(&legacy, &adopted) {
            log::warn!("{}: {err}", legacy.display());
        }
    }
}

/// The files of `kind` a previous run left in `dir`, newest first, at most [`CLIPS_KEPT`].
fn read_kept(dir: &Path, kind: Kept) -> VecDeque<(u64, bytes::Bytes)> {
    let mut found: Vec<(u64, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let name = entry.file_name().into_string().ok()?;
            let time = name
                .strip_prefix(kind.prefix)?
                .strip_suffix(kind.suffix)?
                .parse()
                .ok()?;
            Some((time, entry.path()))
        })
        .collect();
    found.sort_by_key(|(time, _)| std::cmp::Reverse(*time));
    found
        .into_iter()
        .take(CLIPS_KEPT)
        .filter_map(|(time, path)| std::fs::read(path).ok().map(|bytes| (time, bytes.into())))
        .collect()
}

impl Status {
    /// Takes over the pictures and clips an earlier run left in `dir`, after its visits.
    pub(super) fn restore_kept(&mut self, dir: &Path) {
        adopt_legacy_photo(dir, self.latest_arrival().unwrap_or(0));
        if let Ok(photos) = self.photos.get_mut() {
            *photos = read_kept(dir, PHOTOS);
        }
        let restored = read_kept(dir, CLIPS);
        if let (Ok(cat), Some((newest, _))) = (self.detected.get_mut(), restored.front()) {
            cat.clip = Some(*newest);
        }
        if let Ok(clips) = self.clips.get_mut() {
            *clips = restored;
        }
    }

    /// Keeps the frame the arrival at `arrived` was confirmed on with the last few, on disk too.
    pub fn set_arrival(&self, jpeg: Vec<u8>, arrived: u64) {
        self.keep(PHOTOS, &self.photos, arrived, jpeg);
    }

    /// The newest arrival's frame, or with `at` that arrival's own; `None` once it is dropped.
    pub fn arrival_jpeg(&self, at: Option<u64>) -> Option<bytes::Bytes> {
        pick(&self.photos, at)
    }

    /// Keeps the clip of the arrival at `arrived` with the last few, on disk too, and names it in `/healthz`.
    pub fn set_clip(&self, mp4: Vec<u8>, arrived: u64) {
        self.keep(CLIPS, &self.clips, arrived, mp4);
        if let Ok(mut cat) = self.detected.lock() {
            cat.clip = Some(arrived);
        }
    }

    /// The newest clip, or with `at` the one of the arrival at that time; `None` once it is dropped.
    pub fn clip_mp4(&self, at: Option<u64>) -> Option<bytes::Bytes> {
        pick(&self.clips, at)
    }

    /// Puts `bytes` first in `store` and on disk as `kind`, dropping the oldest beyond [`CLIPS_KEPT`].
    fn keep(
        &self,
        kind: Kept,
        store: &Mutex<VecDeque<(u64, bytes::Bytes)>>,
        arrived: u64,
        bytes: Vec<u8>,
    ) {
        if let Some(dir) = &self.state_dir {
            let path = dir.join(kind.file(arrived));
            if let Err(err) = write_atomic(&path, &bytes) {
                log::warn!("{}: {err}", path.display());
            }
        }
        if let Ok(mut kept) = store.lock() {
            kept.retain(|(t, _)| *t != arrived);
            kept.push_front((arrived, bytes.into()));
            while kept.len() > CLIPS_KEPT {
                if let (Some((old, _)), Some(dir)) = (kept.pop_back(), &self.state_dir) {
                    let _ = std::fs::remove_file(dir.join(kind.file(old)));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::status::tests::{arrived, left};

    #[test]
    fn a_restart_keeps_the_clip_and_the_arrival_it_shows() {
        let dir = tempfile::tempdir().unwrap();
        let before = Status::new("Cam", true, 4, 4).remember_in(dir.path().to_path_buf());
        assert!(before.clip_mp4(None).is_none());
        before.set_detection(true, Some(0.7), Some(&arrived()));
        // As the inference thread does after every arrival and departure.
        before.persist();
        let arrived_at = before.latest_arrival().unwrap();
        before.set_clip(b"\0\0\0\x18ftypisom".to_vec(), arrived_at);

        let after = Status::new("Cam", true, 4, 4).remember_in(dir.path().to_path_buf());
        let json: serde_json::Value = serde_json::from_str(&after.to_json()).unwrap();
        assert_eq!(json["detection"]["clip"], arrived_at);
        assert_eq!(json["detection"]["recent"][0]["arrived"], arrived_at);
        assert_eq!(&after.clip_mp4(None).unwrap()[4..8], b"ftyp");
        assert!(!dir
            .path()
            .join(format!("clip-{arrived_at}.partial"))
            .exists());
    }

    #[test]
    fn healthz_lists_the_kept_clips_and_a_visit_knows_its_stay() {
        let status = Status::new("Cam", true, 4, 4);
        status.set_detection(true, Some(0.8), Some(&arrived()));
        let at = status.latest_arrival().unwrap();
        assert_eq!(status.visit_stay(at), None);
        status.set_clip(vec![1], at);
        status.set_clip(vec![2], at + 60);
        status.set_detection(false, None, Some(&left(42)));
        assert_eq!(status.visit_stay(at), Some(42));
        assert_eq!(status.visit_stay(at + 1), None);
        let json: serde_json::Value = serde_json::from_str(&status.to_json()).unwrap();
        assert_eq!(json["detection"]["clips"], serde_json::json!([at + 60, at]));
    }

    #[test]
    fn each_of_the_last_five_arrivals_keeps_its_own_clip() {
        let dir = tempfile::tempdir().unwrap();
        let status = Status::new("Cam", true, 4, 4).remember_in(dir.path().to_path_buf());
        for t in 1..=7u64 {
            status.set_clip(vec![t as u8], 1_000 * t);
        }
        // A later false visit does not take an earlier arrival's clip.
        assert_eq!(status.clip_mp4(Some(4_000)).unwrap()[..], [4]);
        assert_eq!(status.clip_mp4(Some(4_001)).unwrap()[..], [4]);
        assert_eq!(status.clip_mp4(None).unwrap()[..], [7]);
        // Two arrivals ago and older than the five kept: gone, in memory and on disk.
        assert!(status.clip_mp4(Some(2_000)).is_none());
        assert!(status.clip_mp4(Some(4_500)).is_none());
        assert!(!dir.path().join("clip-2000.mp4").exists());
        assert!(dir.path().join("clip-3000.mp4").exists());

        let after = Status::new("Cam", true, 4, 4).remember_in(dir.path().to_path_buf());
        let json: serde_json::Value = serde_json::from_str(&after.to_json()).unwrap();
        assert_eq!(json["detection"]["clip"], 7_000);
        assert_eq!(after.clip_mp4(Some(3_000)).unwrap()[..], [3]);
    }

    #[test]
    fn a_cat_json_from_before_clips_still_loads() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("visits.json"),
            r#"{"last_seen":5,"visits":3,"last_score":0.5,"recent":[{"arrived":4,"stayed_s":1}]}"#,
        )
        .unwrap();
        let status = Status::new("Cam", true, 4, 4).remember_in(dir.path().to_path_buf());
        let json: serde_json::Value = serde_json::from_str(&status.to_json()).unwrap();
        assert_eq!(json["detection"]["visits"], 3);
        assert!(json["detection"]["clip"].is_null());
    }

    #[test]
    fn each_of_the_last_five_arrivals_keeps_its_own_picture_and_an_old_one_is_taken_over() {
        let dir = tempfile::tempdir().unwrap();
        // An earlier version kept one arrival.jpg: it becomes the newest visit's picture.
        std::fs::write(dir.path().join(LEGACY_ARRIVAL_FILE), [1u8]).unwrap();
        let status = Status::new("Cam", true, 4, 4).remember_in(dir.path().to_path_buf());
        assert_eq!(status.arrival_jpeg(Some(0)).unwrap(), [1u8][..]);
        assert!(!dir.path().join(LEGACY_ARRIVAL_FILE).exists());
        for t in 1..=6u64 {
            status.set_arrival(vec![t as u8 + 10], t * 100);
        }
        assert_eq!(status.arrival_jpeg(None).unwrap(), [16u8][..]);
        assert_eq!(status.arrival_jpeg(Some(301)).unwrap(), [13u8][..]);
        // Six arrivals after the adopted one: the adopted and the first new one are gone, files too.
        assert!(status.arrival_jpeg(Some(0)).is_none());
        assert!(status.arrival_jpeg(Some(100)).is_none());
        assert!(!dir.path().join("arrival-100.jpg").exists());
        let after = Status::new("Cam", true, 4, 4).remember_in(dir.path().to_path_buf());
        assert_eq!(after.arrival_jpeg(Some(200)).unwrap(), [12u8][..]);
    }
}
