//! What the camera saw: per-class counts in one-second buckets for an hour, and the latest boxes with their time. The
//! app's webcam and OrchestrANT's monitor (`crates/py_bridge`) keep one each for their agent.

use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::detection::Detection;

/// The counts' resolution: a window takes every bucket it overlaps.
const BUCKET: Duration = Duration::from_secs(1);
/// The longest window a caller can ask for; a longer one is cut to this.
const MAX_WINDOW: Duration = Duration::from_secs(3600);
const MAX_BUCKETS: usize = 3600;
/// The latest boxes kept one by one; older ones live on only in the counts.
const MAX_RECENT: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ClassCount {
    pub class_id: i64,
    /// Detections of the class summed over every frame in the window.
    pub detections: u64,
    /// The most the class had in one frame.
    pub peak: u32,
}

/// The engine that inferred a frame: `ort` or `tract`, and its execution provider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RanOn {
    pub backend: &'static str,
    pub execution_provider: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimedDetection {
    pub detection: Detection,
    pub unix_ms: u64,
    pub frame_sequence: u64,
    pub ran_on: RanOn,
}

#[derive(Debug, Default, PartialEq)]
pub struct Summary {
    pub window: Duration,
    /// Inferred frames in the window, those without a detection too.
    pub frames: u64,
    /// By class id.
    pub counts: Vec<ClassCount>,
    /// Newest first.
    pub recent: Vec<TimedDetection>,
    /// The newest frame's engine; `None` when the window holds no frame.
    pub ran_on: Option<RanOn>,
}

struct Bucket {
    start: Instant,
    frames: u64,
    counts: Vec<ClassCount>,
    ran_on: RanOn,
}

#[derive(Default)]
struct Log {
    buckets: VecDeque<Bucket>,
    recent: VecDeque<(Instant, TimedDetection)>,
}

/// One writer, the inference worker, and any number of readers; the frame path to the texture never touches it.
#[derive(Default)]
pub struct DetectionLog {
    log: Mutex<Log>,
}

/// Milliseconds since the Unix epoch.
pub fn unix_ms_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| {
            u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
        })
}

/// Each class once with its count in this frame, by class id.
fn per_class(detections: &[Detection]) -> Vec<(i64, u32)> {
    let mut counts: Vec<(i64, u32)> = Vec::new();
    for detection in detections {
        match counts.binary_search_by_key(&detection.class_id, |&(class, _)| class) {
            Ok(i) => counts[i].1 += 1,
            Err(i) => counts.insert(i, (detection.class_id, 1)),
        }
    }
    counts
}

fn add_frame(bucket: &mut Bucket, frame: &[(i64, u32)]) {
    bucket.frames += 1;
    for &(class_id, n) in frame {
        match bucket
            .counts
            .binary_search_by_key(&class_id, |c| c.class_id)
        {
            Ok(i) => {
                let count = &mut bucket.counts[i];
                count.detections += u64::from(n);
                count.peak = count.peak.max(n);
            }
            Err(i) => bucket.counts.insert(
                i,
                ClassCount {
                    class_id,
                    detections: u64::from(n),
                    peak: n,
                },
            ),
        }
    }
}

impl DetectionLog {
    fn locked(&self) -> MutexGuard<'_, Log> {
        self.log
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Records one inferred frame now.
    pub fn record(&self, frame_sequence: u64, ran_on: RanOn, detections: &[Detection]) {
        self.record_at(
            Instant::now(),
            unix_ms_now(),
            frame_sequence,
            ran_on,
            detections,
        );
    }

    pub fn record_at(
        &self,
        at: Instant,
        unix_ms: u64,
        frame_sequence: u64,
        ran_on: RanOn,
        detections: &[Detection],
    ) {
        // Counted before the lock, so a reader waits only for the merge.
        let frame = per_class(detections);
        let mut log = self.locked();
        let fresh = log
            .buckets
            .back()
            .is_none_or(|last| at.saturating_duration_since(last.start) >= BUCKET);
        if fresh {
            log.buckets.push_back(Bucket {
                start: at,
                frames: 0,
                counts: Vec::new(),
                ran_on,
            });
        }
        let bucket = log.buckets.back_mut().expect("a bucket was just ensured");
        bucket.ran_on = ran_on;
        add_frame(bucket, &frame);
        while log.buckets.len() > MAX_BUCKETS
            || log.buckets.front().is_some_and(|first| {
                at.saturating_duration_since(first.start) > MAX_WINDOW + BUCKET
            })
        {
            log.buckets.pop_front();
        }
        for &detection in detections {
            let timed = TimedDetection {
                detection,
                unix_ms,
                frame_sequence,
                ran_on,
            };
            log.recent.push_back((at, timed));
        }
        while log.recent.len() > MAX_RECENT {
            log.recent.pop_front();
        }
    }

    /// Forgets every frame and box; the agent's `clear_detection_history`, once the user approved it.
    pub fn clear(&self) {
        let mut log = self.locked();
        log.buckets.clear();
        log.recent.clear();
    }

    /// The window ending now, with at most `max_recent` of its latest boxes.
    pub fn summary(&self, window: Duration, max_recent: usize) -> Summary {
        self.summary_at(Instant::now(), window, max_recent)
    }

    pub fn summary_at(&self, now: Instant, window: Duration, max_recent: usize) -> Summary {
        let window = window.min(MAX_WINDOW);
        let log = self.locked();
        // `None` early after boot: the window then reaches back past every kept entry.
        let cutoff = now.checked_sub(window);
        let overlaps = |start: Instant| cutoff.is_none_or(|cut| start + BUCKET > cut);
        let mut summary = Summary {
            window,
            ..Summary::default()
        };
        for bucket in log.buckets.iter().filter(|b| overlaps(b.start)) {
            summary.frames += bucket.frames;
            summary.ran_on = Some(bucket.ran_on);
            for count in &bucket.counts {
                merge_count(&mut summary.counts, *count);
            }
        }
        summary.recent = log
            .recent
            .iter()
            .rev()
            .take_while(|(at, _)| cutoff.is_none_or(|cut| *at >= cut))
            .take(max_recent)
            .map(|(_, timed)| *timed)
            .collect();
        summary
    }
}

fn merge_count(counts: &mut Vec<ClassCount>, count: ClassCount) {
    match counts.binary_search_by_key(&count.class_id, |c| c.class_id) {
        Ok(i) => {
            counts[i].detections += count.detections;
            counts[i].peak = counts[i].peak.max(count.peak);
        }
        Err(i) => counts.insert(i, count),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CPU: RanOn = RanOn {
        backend: "ort",
        execution_provider: "cpu",
    };
    const CUDA: RanOn = RanOn {
        backend: "ort",
        execution_provider: "cuda",
    };

    fn of(class_id: i64) -> Detection {
        Detection {
            class_id,
            score: 0.9,
            ..Detection::default()
        }
    }

    fn count(class_id: i64, detections: u64, peak: u32) -> ClassCount {
        ClassCount {
            class_id,
            detections,
            peak,
        }
    }

    #[test]
    fn counts_sum_over_frames_and_peak_is_the_most_in_one_frame() {
        let log = DetectionLog::default();
        let t = Instant::now();
        log.record_at(t, 1, 1, CPU, &[of(16), of(15), of(16)]);
        log.record_at(t + Duration::from_millis(100), 2, 2, CPU, &[of(16)]);
        log.record_at(t + Duration::from_millis(200), 3, 3, CPU, &[]);
        let summary = log.summary_at(t + Duration::from_millis(300), Duration::from_secs(10), 10);
        assert_eq!(summary.frames, 3);
        assert_eq!(summary.counts, [count(15, 1, 1), count(16, 3, 2)]);
        assert_eq!(summary.ran_on, Some(CPU));
        let sequences: Vec<u64> = summary.recent.iter().map(|r| r.frame_sequence).collect();
        assert_eq!(sequences, [2, 1, 1, 1], "newest first");
    }

    #[test]
    fn a_window_leaves_out_the_buckets_and_boxes_before_it() {
        let log = DetectionLog::default();
        let t = Instant::now();
        log.record_at(t, 1, 1, CPU, &[of(0)]);
        log.record_at(t + Duration::from_secs(10), 2, 2, CUDA, &[of(15)]);
        let now = t + Duration::from_secs(11);
        let summary = log.summary_at(now, Duration::from_secs(5), 10);
        assert_eq!((summary.frames, summary.counts), (1, vec![count(15, 1, 1)]));
        assert_eq!(summary.recent.len(), 1);
        assert_eq!(summary.recent[0].ran_on, CUDA);
        let all = log.summary_at(now, Duration::from_secs(60), 10);
        assert_eq!(all.counts, [count(0, 1, 1), count(15, 1, 1)]);
        assert_eq!(all.ran_on, Some(CUDA), "the newest frame's engine");
    }

    #[test]
    fn an_empty_window_names_no_engine_and_a_long_one_is_cut_to_an_hour() {
        let log = DetectionLog::default();
        let summary = log.summary_at(Instant::now(), Duration::from_secs(86_400), 10);
        assert_eq!(summary.window, MAX_WINDOW);
        assert_eq!((summary.frames, summary.ran_on), (0, None));
    }

    #[test]
    fn memory_stays_bounded_by_the_bucket_and_box_caps() {
        let log = DetectionLog::default();
        let t = Instant::now();
        // Two hours at 10 fps, two boxes a frame.
        for i in 0..72_000u64 {
            log.record_at(
                t + Duration::from_millis(100 * i),
                i,
                i,
                CPU,
                &[of(0), of(1)],
            );
        }
        let inner = log.locked();
        assert!(
            inner.buckets.len() <= MAX_BUCKETS,
            "{}",
            inner.buckets.len()
        );
        assert_eq!(inner.recent.len(), MAX_RECENT);
        drop(inner);
        let summary = log.summary_at(t + Duration::from_millis(7_200_000), MAX_WINDOW, usize::MAX);
        assert_eq!(summary.recent.len(), MAX_RECENT);
        // An hour of 10 fps, give or take the bucket the window cuts into.
        assert!(
            (35_990..=36_010).contains(&summary.frames),
            "{}",
            summary.frames
        );
    }

    #[test]
    fn a_clear_forgets_every_frame_and_box() {
        let log = DetectionLog::default();
        log.record(1, CPU, &[of(15)]);
        log.clear();
        let summary = log.summary(Duration::from_secs(60), 10);
        assert_eq!(
            (summary.frames, summary.counts.len(), summary.recent.len()),
            (0, 0, 0)
        );
        log.record(2, CUDA, &[of(16)]);
        assert_eq!(log.summary(Duration::from_secs(60), 10).ran_on, Some(CUDA));
    }

    #[test]
    fn readers_and_the_writer_share_the_log_across_threads() {
        let log = std::sync::Arc::new(DetectionLog::default());
        let writer = {
            let log = log.clone();
            std::thread::spawn(move || {
                for i in 0..1000 {
                    log.record(i, CPU, &[of(0)]);
                }
            })
        };
        for _ in 0..100 {
            let summary = log.summary(Duration::from_secs(60), 5);
            assert!(summary.counts.first().map_or(0, |c| c.detections) == summary.frames);
        }
        writer.join().unwrap();
        assert_eq!(log.summary(Duration::from_secs(60), 0).frames, 1000);
    }
}
