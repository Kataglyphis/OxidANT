//! What the monitor's camera saw, for the agent's `detection_history`: the app's own log, fed frame by frame.

use std::collections::BTreeSet;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use kataglyphis_core::coco;
use kataglyphis_core::detection::Detection;
use kataglyphis_core::detection_history::{DetectionLog, RanOn, Summary};
use kataglyphis_text::app_tools::{
    DEFAULT_RECENT, DEFAULT_WINDOW_MS, DETECTION_HISTORY, MAX_RECENT, MAX_WINDOW_MS,
};
use kataglyphis_text::tools::{call_arguments, whole_number};
use kataglyphis_text::ToolCall;
use serde_json::{json, Value};

/// The names engines gave so far; the log holds them for good, and a process has a handful.
static NAMES: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());

fn kept(name: &str) -> &'static str {
    let mut names = NAMES.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(known) = names.get(name) {
        return known;
    }
    let fresh: &'static str = Box::leak(name.to_owned().into_boxed_str());
    names.insert(fresh);
    fresh
}

/// An hour of counts and the latest 256 boxes; any thread records and asks.
pub struct History {
    log: DetectionLog,
    ran_on: RanOn,
}

impl History {
    /// For frames that `backend` infers on `execution_provider`, such as `ort` on `cuda`.
    pub fn new(backend: &str, execution_provider: &str) -> Self {
        Self {
            log: DetectionLog::default(),
            ran_on: RanOn {
                backend: kept(backend),
                execution_provider: kept(execution_provider),
            },
        }
    }

    /// One inferred frame, one without a detection too.
    pub fn record(&self, frame_sequence: u64, detections: &[Detection]) {
        self.log.record(frame_sequence, self.ran_on, detections);
    }

    /// Forgets every frame and box.
    pub fn clear(&self) {
        self.log.clear();
    }

    /// The tool's answer to its JSON arguments, or the error the model reads.
    pub fn answer(&self, arguments: &str) -> Result<String, String> {
        let args = call_arguments(&ToolCall {
            id: String::new(),
            name: DETECTION_HISTORY.to_owned(),
            arguments: arguments.to_owned(),
        })?;
        let window = whole_number(&args, "window_ms", DEFAULT_WINDOW_MS, MAX_WINDOW_MS)?;
        let recent = whole_number(&args, "max_recent", DEFAULT_RECENT, MAX_RECENT)?;
        let recent = usize::try_from(recent).unwrap_or(usize::MAX);
        let summary = self.log.summary(Duration::from_millis(window), recent);
        Ok(summary_json(&summary).to_string())
    }
}

fn label(class_id: i64) -> Option<&'static str> {
    let index = usize::try_from(class_id).ok()?;
    coco::NAMES.get(index).copied()
}

/// The shape OmniAccelerANT's `detection_history` answers (`src/agent_tools.rs`).
fn summary_json(summary: &Summary) -> Value {
    let counts: Vec<Value> = summary
        .counts
        .iter()
        .map(|c| {
            json!({"class_id": c.class_id, "label": label(c.class_id),
                   "detections": c.detections, "peak": c.peak})
        })
        .collect();
    let recent: Vec<Value> = summary
        .recent
        .iter()
        .map(|r| {
            let d = &r.detection;
            json!({"class_id": d.class_id, "label": label(d.class_id), "score": d.score,
                   "box": [d.x1, d.y1, d.x2, d.y2], "unix_ms": r.unix_ms,
                   "frame_sequence": r.frame_sequence})
        })
        .collect();
    json!({"available": true,
           "window_ms": u64::try_from(summary.window.as_millis()).unwrap_or(u64::MAX),
           "frames": summary.frames, "counts": counts, "recent": recent,
           "backend": summary.ran_on.map(|r| r.backend),
           "execution_provider": summary.ran_on.map(|r| r.execution_provider)})
}

#[cfg(test)]
mod tests;
