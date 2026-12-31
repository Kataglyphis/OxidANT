//! The read tools a family app offers its agent, defined once: OmniAccelerANT's Rust core and OrchestrANT's Python answer
//! the same names (`src/agent_tools.rs`, `crates/py_bridge`). A target without the data answers
//! `{"available": false, ...}`, never a missing tool.

use serde_json::json;

use crate::tools::no_parameters;
use crate::ToolSpec;

pub const DETECTION_HISTORY: &str = "detection_history";
pub const WEBCAM_STATUS: &str = "webcam_status";
pub const IMAGE_DETECTION_STATUS: &str = "image_detection_status";
pub const ESP32_STATUS: &str = "esp32_status";
pub const CLEAR_DETECTION_HISTORY: &str = "clear_detection_history";

/// The history's own caps, so the schema tells the model what an answer can hold.
pub const MAX_WINDOW_MS: u64 = 3_600_000;
pub const MAX_RECENT: u64 = 256;
pub const DEFAULT_WINDOW_MS: u64 = 60_000;
pub const DEFAULT_RECENT: u64 = 10;

/// The read tools, in the order the model sees them; `acts` is false on each.
pub fn read_tools() -> Vec<ToolSpec> {
    let window = json!({"type": "object", "properties": {
        "window_ms": {"type": "integer", "minimum": 1, "maximum": MAX_WINDOW_MS,
                      "description": "How far back to count, in milliseconds; default 60000."},
        "max_recent": {"type": "integer", "minimum": 0, "maximum": MAX_RECENT,
                       "description": "How many of the latest boxes to list, newest first; default 10."}},
        "additionalProperties": false});
    vec![
        ToolSpec::new(
            DETECTION_HISTORY,
            "What the webcam detected over the last window_ms (up to one hour, across webcam sessions since the \
             app started): frames, per-class counts with the most in one frame, the latest boxes, and the engine \
             that ran them.",
            &window,
            false,
        ),
        ToolSpec::new(
            WEBCAM_STATUS,
            "Whether the webcam runs, its inference backend, execution provider, frames per second and latest frame.",
            &no_parameters(),
            false,
        ),
        ToolSpec::new(
            IMAGE_DETECTION_STATUS,
            "The latest still image the detector ran on: when, its size, per-class counts and the engine.",
            &no_parameters(),
            false,
        ),
        ToolSpec::new(
            ESP32_STATUS,
            "Whether the ESP32-S3 companion's serial link is open and the board answered its handshake.",
            &no_parameters(),
            false,
        ),
    ]
}

/// The act the host registers beside its own; it forgets the history once the user approved it.
pub fn clear_detection_history_tool() -> ToolSpec {
    ToolSpec::new(
        CLEAR_DETECTION_HISTORY,
        "Forgets everything the webcam detected so far. Asks the user first.",
        &no_parameters(),
        true,
    )
}
