//! The agent's read tools over app state, answered in Rust without a host round trip (owner, 2026-12-01). Every
//! target lists the same names; one without the data answers `{"available": false, ...}`, never a missing tool.
//! Acts stay with the host: [`clear_detection_history_tool`] is the definition it registers and answers.

#[cfg(not(target_arch = "wasm32"))]
use std::sync::Mutex;

use kataglyphis_text::{ToolCall, ToolSpec};
use serde_json::{json, Map, Value};

use crate::api::webcam::{DetectionHistory, WebcamStatus};

pub(crate) const DETECTION_HISTORY: &str = "detection_history";
pub(crate) const WEBCAM_STATUS: &str = "webcam_status";
pub(crate) const IMAGE_DETECTION_STATUS: &str = "image_detection_status";
pub(crate) const ESP32_STATUS: &str = "esp32_status";
pub(crate) const CLEAR_DETECTION_HISTORY: &str = "clear_detection_history";

/// The history's own caps, so the schema tells the model what an answer can hold.
const MAX_WINDOW_MS: u64 = 3_600_000;
const MAX_RECENT: u64 = 256;
const DEFAULT_WINDOW_MS: u64 = 60_000;
const DEFAULT_RECENT: u64 = 10;

fn spec(name: &str, description: &str, parameters: &Value, acts: bool) -> ToolSpec {
    ToolSpec {
        name: name.to_owned(),
        description: description.to_owned(),
        parameters: parameters.to_string(),
        acts,
    }
}

fn no_parameters() -> Value {
    json!({"type": "object", "properties": {}, "additionalProperties": false})
}

/// The read tools, in the order the model sees them; `acts` is false on each.
pub(crate) fn read_tools() -> Vec<ToolSpec> {
    let window = json!({"type": "object", "properties": {
        "window_ms": {"type": "integer", "minimum": 1, "maximum": MAX_WINDOW_MS,
                      "description": "How far back to count, in milliseconds; default 60000."},
        "max_recent": {"type": "integer", "minimum": 0, "maximum": MAX_RECENT,
                       "description": "How many of the latest boxes to list, newest first; default 10."}},
        "additionalProperties": false});
    vec![
        spec(
            DETECTION_HISTORY,
            "What the webcam detected over the last window_ms (up to one hour, across webcam sessions since the \
             app started): frames, per-class counts with the most in one frame, the latest boxes, and the engine \
             that ran them.",
            &window,
            false,
        ),
        spec(
            WEBCAM_STATUS,
            "Whether the webcam runs, its inference backend, execution provider, frames per second and latest frame.",
            &no_parameters(),
            false,
        ),
        spec(
            IMAGE_DETECTION_STATUS,
            "The latest still image the detector ran on: when, its size, per-class counts and the engine.",
            &no_parameters(),
            false,
        ),
        spec(
            ESP32_STATUS,
            "Whether the ESP32-S3 companion's serial link is open and the board answered its handshake.",
            &no_parameters(),
            false,
        ),
    ]
}

/// The act the host registers beside its own; it runs `clear_detection_history` once the user approved it.
pub(crate) fn clear_detection_history_tool() -> ToolSpec {
    spec(
        CLEAR_DETECTION_HISTORY,
        "Forgets everything the webcam detected so far. Asks the user first.",
        &no_parameters(),
        true,
    )
}

/// The latest still image `detect_rgba` ran on, for the agent's `image_detection_status`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ImageDetection {
    pub unix_ms: u64,
    pub width: u32,
    pub height: u32,
    /// One entry per detection.
    pub class_ids: Vec<i64>,
    pub backend: &'static str,
    pub execution_provider: &'static str,
}

#[cfg(not(target_arch = "wasm32"))]
static LAST_IMAGE: Mutex<Option<ImageDetection>> = Mutex::new(None);

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn record_image(image: ImageDetection) {
    *LAST_IMAGE.lock().unwrap_or_else(|e| e.into_inner()) = Some(image);
}

/// `None` before the first still image, and always in the web build, which detects in its worker.
pub(crate) fn last_image_detection() -> Option<ImageDetection> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        LAST_IMAGE.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
    #[cfg(target_arch = "wasm32")]
    {
        None
    }
}

/// The ESP32 link as `esp32_status` reads it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Esp32Link {
    pub open: bool,
    pub connected: bool,
}

/// Where the read tools' answers come from; `None` is a target without that data.
pub(crate) trait AppState {
    fn detection_history(&self, window_ms: u64, max_recent: u32) -> Option<DetectionHistory>;
    fn webcam_status(&self) -> Option<WebcamStatus>;
    fn image_detection(&self) -> Option<Option<ImageDetection>>;
    fn esp32(&self) -> Option<Esp32Link>;
}

/// The running app's state.
pub(crate) struct Live;

impl AppState for Live {
    fn detection_history(&self, window_ms: u64, max_recent: u32) -> Option<DetectionHistory> {
        cfg!(desktop).then(|| crate::api::webcam::detection_history(window_ms, max_recent))
    }

    fn webcam_status(&self) -> Option<WebcamStatus> {
        cfg!(desktop).then(crate::api::webcam::webcam_status)
    }

    fn image_detection(&self) -> Option<Option<ImageDetection>> {
        cfg!(not(target_arch = "wasm32")).then(last_image_detection)
    }

    fn esp32(&self) -> Option<Esp32Link> {
        cfg!(desktop).then(|| Esp32Link {
            open: crate::api::esp32::esp32_link_open(),
            connected: crate::api::esp32::esp32_connected(),
        })
    }
}

fn unavailable(what: &str) -> String {
    json!({"available": false,
           "reason": format!("not available on this target: {what}")})
    .to_string()
}

fn label(class_id: i64) -> Value {
    usize::try_from(class_id)
        .ok()
        .and_then(|i| kataglyphis_core::coco::NAMES.get(i))
        .map_or(Value::Null, |name| json!(name))
}

/// A whole number argument in `0..=max`, or its default when absent.
fn integer(args: &Map<String, Value>, key: &str, default: u64, max: u64) -> Result<u64, String> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(value) => value
            .as_u64()
            .filter(|n| *n <= max)
            .ok_or_else(|| format!("{key} is not a whole number from 0 to {max}: {value}")),
    }
}

fn arguments(call: &ToolCall) -> Result<Map<String, Value>, String> {
    if call.arguments.trim().is_empty() {
        return Ok(Map::new());
    }
    match serde_json::from_str(&call.arguments) {
        Ok(Value::Object(args)) => Ok(args),
        _ => Err(format!(
            "{} takes a JSON object of arguments, not {}",
            call.name, call.arguments
        )),
    }
}

fn history_json(history: &DetectionHistory) -> Value {
    let counts: Vec<Value> = history
        .counts
        .iter()
        .map(|c| {
            json!({"class_id": c.class_id, "label": label(c.class_id),
                        "detections": c.detections, "peak": c.peak})
        })
        .collect();
    let recent: Vec<Value> = history
        .recent
        .iter()
        .map(|r| {
            let d = &r.detection;
            json!({"class_id": d.class_id, "label": label(d.class_id), "score": d.score,
                   "box": [d.x1, d.y1, d.x2, d.y2], "unix_ms": r.unix_ms,
                   "frame_sequence": r.frame_sequence})
        })
        .collect();
    json!({"available": true, "window_ms": history.window_ms, "frames": history.frames,
           "counts": counts, "recent": recent, "backend": history.backend,
           "execution_provider": history.execution_provider})
}

fn status_json(status: &WebcamStatus) -> Value {
    json!({"available": true, "state": status.state, "backend": status.backend,
           "execution_provider": status.execution_provider, "fps": status.fps,
           "frame_sequence": status.frame_sequence, "last_frame_unix_ms": status.last_frame_unix_ms})
}

fn image_json(image: Option<&ImageDetection>) -> Value {
    let Some(image) = image else {
        return json!({"available": true, "last": null});
    };
    let mut counts: Vec<(i64, u64)> = Vec::new();
    for &class_id in &image.class_ids {
        match counts.binary_search_by_key(&class_id, |&(c, _)| c) {
            Ok(i) => counts[i].1 += 1,
            Err(i) => counts.insert(i, (class_id, 1)),
        }
    }
    let counts: Vec<Value> = counts
        .into_iter()
        .map(|(class_id, n)| json!({"class_id": class_id, "label": label(class_id), "detections": n}))
        .collect();
    json!({"available": true, "last": {"unix_ms": image.unix_ms, "width": image.width,
           "height": image.height, "counts": counts, "backend": image.backend,
           "execution_provider": image.execution_provider}})
}

/// Answers `call` when it names a read tool: its JSON, or the error the model reads; `None` for any other name.
pub(crate) fn answer(state: &dyn AppState, call: &ToolCall) -> Option<Result<String, String>> {
    let answered = match call.name.as_str() {
        DETECTION_HISTORY => arguments(call).and_then(|args| {
            let window_ms = integer(&args, "window_ms", DEFAULT_WINDOW_MS, MAX_WINDOW_MS)?;
            let recent = integer(&args, "max_recent", DEFAULT_RECENT, MAX_RECENT)?;
            let recent = u32::try_from(recent).unwrap_or(u32::MAX);
            Ok(state.detection_history(window_ms, recent).map_or_else(
                || unavailable("this build has no webcam pipeline"),
                |h| history_json(&h).to_string(),
            ))
        }),
        WEBCAM_STATUS => Ok(state.webcam_status().map_or_else(
            || unavailable("this build has no webcam pipeline"),
            |s| status_json(&s).to_string(),
        )),
        IMAGE_DETECTION_STATUS => Ok(state.image_detection().map_or_else(
            || unavailable("the web build detects still images in its worker"),
            |image| image_json(image.as_ref()).to_string(),
        )),
        ESP32_STATUS => Ok(state.esp32().map_or_else(
            || unavailable("the ESP32 bridge needs a desktop build"),
            |link| {
                json!({"available": true, "link_open": link.open, "connected": link.connected})
                    .to_string()
            },
        )),
        _ => return None,
    };
    Some(answered)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::api::webcam::{ClassCount, DetectionBox, TimedDetection};

    /// A target with none of the data.
    struct Bare;

    impl AppState for Bare {
        fn detection_history(&self, _: u64, _: u32) -> Option<DetectionHistory> {
            None
        }
        fn webcam_status(&self) -> Option<WebcamStatus> {
            None
        }
        fn image_detection(&self) -> Option<Option<ImageDetection>> {
            None
        }
        fn esp32(&self) -> Option<Esp32Link> {
            None
        }
    }

    /// Fixed answers, the history echoing the window and count it was asked for.
    struct Fixed;

    impl AppState for Fixed {
        fn detection_history(&self, window_ms: u64, max_recent: u32) -> Option<DetectionHistory> {
            let cat = DetectionBox {
                x1: 1.0,
                y1: 2.0,
                x2: 3.0,
                y2: 4.0,
                score: 0.9,
                class_id: 15,
            };
            Some(DetectionHistory {
                window_ms,
                frames: u64::from(max_recent),
                counts: vec![ClassCount {
                    class_id: 15,
                    detections: 3,
                    peak: 2,
                }],
                recent: vec![TimedDetection {
                    detection: cat,
                    unix_ms: 7,
                    frame_sequence: 9,
                    backend: "ort".into(),
                    execution_provider: "cpu".into(),
                }],
                backend: Some("ort".into()),
                execution_provider: Some("cpu".into()),
            })
        }
        fn webcam_status(&self) -> Option<WebcamStatus> {
            None
        }
        fn image_detection(&self) -> Option<Option<ImageDetection>> {
            Some(Some(ImageDetection {
                unix_ms: 5,
                width: 640,
                height: 480,
                class_ids: vec![15, 0, 15],
                backend: "tract",
                execution_provider: "cpu",
            }))
        }
        fn esp32(&self) -> Option<Esp32Link> {
            Some(Esp32Link {
                open: true,
                connected: false,
            })
        }
    }

    fn call(name: &str, arguments: &str) -> ToolCall {
        ToolCall {
            id: "c".into(),
            name: name.into(),
            arguments: arguments.into(),
        }
    }

    fn json_of(state: &dyn AppState, name: &str, arguments: &str) -> Value {
        let text = answer(state, &call(name, arguments)).unwrap().unwrap();
        serde_json::from_str(&text).unwrap()
    }

    #[test]
    fn every_read_tool_reads_and_takes_an_object_schema() {
        let tools = read_tools();
        let names: Vec<&str> = tools.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(
            names,
            [
                DETECTION_HISTORY,
                WEBCAM_STATUS,
                IMAGE_DETECTION_STATUS,
                ESP32_STATUS
            ]
        );
        for tool in tools.iter().chain([&clear_detection_history_tool()]) {
            let schema: Value = serde_json::from_str(&tool.parameters).unwrap();
            assert_eq!(schema["type"], "object", "{}", tool.name);
            assert!(!tool.description.is_empty());
        }
        assert!(tools.iter().all(|t| !t.acts));
        assert!(clear_detection_history_tool().acts);
    }

    #[test]
    fn a_target_without_the_data_answers_each_tool_as_unavailable() {
        for tool in read_tools() {
            let answer = json_of(&Bare, &tool.name, "{}");
            assert_eq!(answer["available"], false, "{}", tool.name);
            let reason = answer["reason"].as_str().unwrap();
            assert!(
                reason.starts_with("not available on this target"),
                "{reason}"
            );
        }
    }

    #[test]
    fn the_history_takes_its_arguments_and_defaults_and_names_the_class() {
        let history = json_of(
            &Fixed,
            DETECTION_HISTORY,
            r#"{"window_ms": 5000, "max_recent": 3}"#,
        );
        assert_eq!(
            (history["window_ms"].as_u64(), history["frames"].as_u64()),
            (Some(5000), Some(3))
        );
        assert_eq!(history["counts"][0]["label"], "cat");
        assert_eq!(history["recent"][0]["box"], json!([1.0, 2.0, 3.0, 4.0]));
        assert_eq!(history["execution_provider"], "cpu");
        let defaults = json_of(&Fixed, DETECTION_HISTORY, "");
        assert_eq!(
            (defaults["window_ms"].as_u64(), defaults["frames"].as_u64()),
            (Some(DEFAULT_WINDOW_MS), Some(DEFAULT_RECENT))
        );
    }

    #[test]
    fn bad_arguments_are_errors_the_model_reads() {
        for arguments in [
            r#"{"window_ms": -1}"#,
            r#"{"max_recent": 999}"#,
            "[1]",
            "not json",
        ] {
            let error = answer(&Fixed, &call(DETECTION_HISTORY, arguments))
                .unwrap()
                .unwrap_err();
            assert!(!error.is_empty(), "{arguments}");
        }
        assert_eq!(answer(&Fixed, &call("move", "{}")), None, "not a read tool");
    }

    #[test]
    fn the_image_status_counts_classes_and_the_esp32_names_its_link() {
        let image = json_of(&Fixed, IMAGE_DETECTION_STATUS, "{}");
        assert_eq!(
            image["last"]["counts"][0],
            json!({"class_id": 0, "label": "person", "detections": 1})
        );
        assert_eq!(image["last"]["counts"][1]["detections"], 2);
        assert_eq!(image["last"]["backend"], "tract");
        assert_eq!(json_of(&Fixed, ESP32_STATUS, "{}")["link_open"], true);
        assert_eq!(image_json(None)["last"], Value::Null);
        assert_eq!(label(-1), Value::Null);
    }

    #[test]
    fn a_recorded_still_image_is_the_one_the_tool_reads() {
        record_image(ImageDetection {
            unix_ms: 1,
            width: 2,
            height: 3,
            class_ids: vec![15],
            backend: "tract",
            execution_provider: "cpu",
        });
        // Another test's detect_rgba may record after this one, so only a frame is asked for.
        let image = json_of(&Live, IMAGE_DETECTION_STATUS, "{}");
        assert!(image["last"]["width"].as_u64().is_some(), "{image}");
    }

    #[test]
    fn the_live_state_answers_every_tool_on_this_target() {
        for tool in read_tools() {
            let answer = json_of(&Live, &tool.name, "{}");
            let image = tool.name == IMAGE_DETECTION_STATUS && cfg!(not(target_arch = "wasm32"));
            let expected = image || cfg!(desktop);
            assert_eq!(answer["available"], expected, "{}: {answer}", tool.name);
        }
    }

    /// The registry over a live test-pattern session: a stand-in model sees a cat in every frame.
    #[cfg(desktop)]
    struct Stream {
        log: std::sync::Arc<crate::detection_history::DetectionLog>,
        engine: crate::webcam_engine::WebcamEngine,
    }

    #[cfg(desktop)]
    impl AppState for Stream {
        fn detection_history(&self, window_ms: u64, max_recent: u32) -> Option<DetectionHistory> {
            Some(crate::api::webcam::history_of(
                &self.log, window_ms, max_recent,
            ))
        }
        fn webcam_status(&self) -> Option<WebcamStatus> {
            Some(crate::api::webcam::status_of(
                Some(self.engine.status()),
                "running",
            ))
        }
        fn image_detection(&self) -> Option<Option<ImageDetection>> {
            None
        }
        fn esp32(&self) -> Option<Esp32Link> {
            None
        }
    }

    #[cfg(desktop)]
    #[test]
    fn the_read_tools_report_a_test_pattern_stream() {
        use std::time::{Duration, Instant};
        let log = std::sync::Arc::new(crate::detection_history::DetectionLog::default());
        let cat = crate::Detection {
            class_id: 15,
            score: 0.8,
            ..crate::Detection::default()
        };
        let (engine, events) = crate::webcam_engine::tests::fake_session_with(
            "videotestsrc is-live=true",
            Box::new(move |_, _, _, _, _| Ok(vec![cat])),
            kataglyphis_media::capture::STALL_AFTER,
            Some(log.clone()),
        );
        let deadline = Instant::now() + Duration::from_secs(30);
        let mut seen = 0;
        while seen < 5 {
            let left = deadline.saturating_duration_since(Instant::now());
            match events.recv_timeout(left) {
                Ok(Ok(_)) => seen += 1,
                other => panic!(
                    "five frames did not come in 30 s: {:?}",
                    other.map(|e| e.err())
                ),
            }
        }
        let state = Stream { log, engine };
        let history = json_of(
            &state,
            DETECTION_HISTORY,
            r#"{"window_ms": 60000, "max_recent": 2}"#,
        );
        let frames = history["frames"].as_u64().unwrap();
        assert!(frames >= 5, "{history}");
        assert_eq!(history["counts"][0]["label"], "cat");
        assert_eq!(history["counts"][0]["peak"], 1);
        assert_eq!(history["recent"].as_array().unwrap().len(), 2);
        assert_eq!(history["backend"], "fake");
        let status = json_of(&state, WEBCAM_STATUS, "{}");
        assert_eq!(
            (
                status["state"].as_str(),
                status["execution_provider"].as_str()
            ),
            (Some("running"), Some("none"))
        );
        assert!(status["frame_sequence"].as_u64().is_some(), "{status}");
        assert!(status["fps"].as_f64().unwrap() > 0.0, "{status}");
        let mut engine = state.engine;
        engine.stop();
    }
}
