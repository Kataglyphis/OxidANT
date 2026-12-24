//! `/ask`'s tools over the camera's state: reads run at once, an act waits for the user's approve; see
//! `docs/observant.md`.

use std::sync::Arc;

use jiff::civil::Date;
use jiff::tz::Offset;
use jiff::{ToSpan, Zoned};
use kataglyphis_text::agent::ToolRegistry;
use kataglyphis_text::tools::{call_arguments, no_parameters, whole_number};
use kataglyphis_text::{CancelToken, ToolCall, ToolSpec};
use serde_json::{json, Map, Value};

use crate::ask::{chosen_day, day_facts, local};
use crate::status::{Settings, Status};

pub(crate) const CAMERA_STATUS: &str = "camera_status";
pub(crate) const VISITS: &str = "visits";
pub(crate) const DAY_SUMMARY: &str = "day_summary";
pub(crate) const DETECTION_HISTORY: &str = "detection_history";
/// OmniAccelerANT's web agent offers the same act under this name with these arguments.
pub(crate) const SET_SETTINGS: &str = "set_observant_settings";
const SETTINGS_FIELDS: [&str; 4] = ["rotate", "score", "name", "classes"];

/// The visit log's own reach, so the schema tells the model what an answer can hold.
const MAX_DAYS: u64 = 30;
const DEFAULT_DAYS: u64 = 7;
const MAX_VISITS: u64 = 200;
const DEFAULT_VISITS: u64 = 50;
/// The status keeps the last 20 arrivals with their class.
const MAX_RECENT: u64 = 20;
const DEFAULT_RECENT: u64 = 10;

/// A tool that changes something; it runs only after `/ask/approve` said yes.
#[derive(Clone)]
pub(crate) struct Act {
    pub(crate) spec: ToolSpec,
    pub(crate) run: fn(&Status, Map<String, Value>) -> Result<String, String>,
}

/// The settings act: the fields given change, all or none, through the checks `POST /settings` runs.
pub(crate) fn settings_act() -> Act {
    let parameters = json!({"type": "object", "properties": {
        "rotate": {"type": "integer", "enum": [0, 90, 180, 270]},
        "score": {"type": "number", "minimum": 0.05, "maximum": 0.95},
        "name": {"type": "string", "minLength": 1},
        "classes": {"type": "array", "items": {"type": "string", "description": "a COCO class name"},
                    "minItems": 1}},
        "additionalProperties": false});
    Act {
        spec: ToolSpec::new(
            SET_SETTINGS,
            "Changes this camera's settings: its rotation, the score a detection needs, its name or the COCO classes it counts. Only the fields given change.",
            &parameters,
            true,
        ),
        run: set_settings,
    }
}

fn set_settings(status: &Status, args: Map<String, Value>) -> Result<String, String> {
    if let Some(unknown) = args.keys().find(|k| !SETTINGS_FIELDS.contains(&k.as_str())) {
        return Err(format!("no setting {unknown}"));
    }
    if args.values().all(Value::is_null) {
        return Err("name at least one of rotate, score, name or classes".into());
    }
    let update: Settings = serde_json::from_value(Value::Object(args))
        .map_err(|e| format!("a setting has the wrong type: {e}"))?;
    status.apply(update).map_err(|e| format!("{e:#}"))?;
    let settings: Value = serde_json::from_str(&status.settings_json()).unwrap_or_default();
    Ok(json!({ "settings": settings }).to_string())
}

/// The read tools, in the order the model sees them.
pub(crate) fn read_tools() -> Vec<ToolSpec> {
    let visits = json!({"type": "object", "properties": {
        "days": {"type": "integer", "minimum": 1, "maximum": MAX_DAYS,
                 "description": "How many local days, today included: 1 is today only, 2 adds yesterday; default 7."},
        "max": {"type": "integer", "minimum": 0, "maximum": MAX_VISITS,
                "description": "How many visits to list, newest first; default 50."}},
        "additionalProperties": false});
    let day = json!({"type": "object", "properties": {
        "day": {"type": "string", "description": "The local day as YYYY-MM-DD; default today."}},
        "additionalProperties": false});
    let recent = json!({"type": "object", "properties": {
        "max": {"type": "integer", "minimum": 0, "maximum": MAX_RECENT,
                "description": "How many of the latest arrivals to list, newest first; default 10."}},
        "additionalProperties": false});
    vec![
        ToolSpec::new(
            CAMERA_STATUS,
            "The camera now: whether it works, what it watches, whether something is in view, the detector's engine.",
            &no_parameters(),
            false,
        ),
        ToolSpec::new(
            VISITS,
            "Each visit of the last days, newest first: its local arrival time and its stay in seconds (null while it lasts). For one day, day_summary is shorter.",
            &visits,
            false,
        ),
        ToolSpec::new(
            DAY_SUMMARY,
            "One local day's figures: visits, first and last arrival, longest and total stay in seconds.",
            &day,
            false,
        ),
        ToolSpec::new(
            DETECTION_HISTORY,
            "The latest arrivals with the class each was detected as and its stay, and the detector's run count.",
            &recent,
            false,
        ),
    ]
}

/// The registry one question runs with; times are local to the asker's offset.
pub(crate) struct AskTools {
    pub(crate) status: Arc<Status>,
    pub(crate) offset: Offset,
    pub(crate) acts: Vec<Act>,
}

fn clock(unix_s: u64, offset: Offset) -> Value {
    local(unix_s, offset).map_or(Value::Null, |at| {
        json!(at.strftime("%Y-%m-%d %H:%M").to_string())
    })
}

/// The first of the last `days` local days, today included.
fn first_day(now: &Zoned, days: u64) -> Date {
    let back = i64::try_from(days.saturating_sub(1)).unwrap_or(0);
    now.date().saturating_sub(back.days())
}

impl AskTools {
    fn now(&self) -> Zoned {
        jiff::Timestamp::now().to_zoned(jiff::tz::TimeZone::fixed(self.offset))
    }

    fn camera_status(&self) -> Value {
        let s: Value = serde_json::from_str(&self.status.to_json()).unwrap_or_default();
        let d = &s["detection"];
        json!({"ok": s["ok"], "problem": s["problem"], "name": s["name"], "camera": s["camera"],
               "watching": self.status.watching_text(), "now": self.now().strftime("%Y-%m-%d %H:%M %:z").to_string(),
               "in_view": d["in_view"], "something_seen": self.status.anything_seen(),
               "last_seen": d["last_seen"].as_u64().map_or(Value::Null, |t| clock(t, self.offset)),
               "visits_since_start": d["visits"], "dark": s["dark"], "inference": s["inference"],
               "backend": s["backend"], "execution_provider": s["execution_provider"]})
    }

    fn visits(&self, days: u64, max: u64) -> Value {
        let log = self.status.stays();
        let since = first_day(&self.now(), days);
        let stays: Vec<_> = log
            .iter()
            .filter(|(arrived, _)| {
                local(*arrived, self.offset).is_some_and(|at| at.date() >= since)
            })
            .collect();
        let listed: Vec<Value> = stays
            .iter()
            .take(usize::try_from(max).unwrap_or(usize::MAX))
            .map(|(arrived, stayed)| json!({"arrived": clock(*arrived, self.offset), "stayed_s": stayed}))
            .collect();
        let left_out = log.len() - listed.len();
        let mut answer = json!({"days": days, "since": since.to_string(), "count": stays.len(), "visits": listed});
        // A model reads a day that is missing here as a day without visits, unless the answer says otherwise.
        if left_out > 0 {
            answer["note"] = json!(format!(
                "The log holds {left_out} more visits that are not listed here, so a day missing here may have visits. Call day_summary for one day, or visits with more days or a larger max."
            ));
        }
        answer
    }

    fn detection_history(&self, max: u64) -> Value {
        let s: Value = serde_json::from_str(&self.status.to_json()).unwrap_or_default();
        let d = &s["detection"];
        let recent: Vec<Value> = d["recent"]
            .as_array()
            .into_iter()
            .flatten()
            .take(usize::try_from(max).unwrap_or(usize::MAX))
            .map(|v| {
                json!({"arrived": v["arrived"].as_u64().map_or(Value::Null, |t| clock(t, self.offset)),
                       "class": v["class"], "stayed_s": v["stayed_s"],
                       "boxes": v["boxes"].as_array().map_or(0, Vec::len)})
            })
            .collect();
        json!({"recent": recent, "in_view": d["in_view"], "last_score": d["last_score"],
               "model_runs": s["model_runs"], "classes": s["classes"]})
    }

    fn answer_read(&self, call: &ToolCall) -> Option<Result<String, String>> {
        let answered = match call.name.as_str() {
            CAMERA_STATUS => Ok(self.camera_status()),
            VISITS => call_arguments(call).and_then(|args| {
                let days = whole_number(&args, "days", DEFAULT_DAYS, MAX_DAYS)?.max(1);
                let max = whole_number(&args, "max", DEFAULT_VISITS, MAX_VISITS)?;
                Ok(self.visits(days, max))
            }),
            DAY_SUMMARY => call_arguments(call).and_then(|args| {
                let day = match args.get("day") {
                    None | Some(Value::Null) => None,
                    Some(Value::String(day)) => Some(day.clone()),
                    Some(other) => return Err(format!("day is not a YYYY-MM-DD string: {other}")),
                };
                let day = chosen_day(day.as_deref(), &self.now()).map_err(|e| format!("{e:#}"))?;
                Ok(day_facts(&self.status.stays(), day, self.offset).json())
            }),
            DETECTION_HISTORY => call_arguments(call).and_then(|args| {
                Ok(self.detection_history(whole_number(&args, "max", DEFAULT_RECENT, MAX_RECENT)?))
            }),
            _ => return None,
        };
        Some(answered.map(|v| v.to_string()))
    }
}

impl ToolRegistry for AskTools {
    fn tools(&self) -> Vec<ToolSpec> {
        let mut tools = read_tools();
        tools.extend(self.acts.iter().map(|a| a.spec.clone()));
        tools
    }

    fn call(&mut self, call: &ToolCall, _: u64, _: &CancelToken) -> Result<String, String> {
        if let Some(answered) = self.answer_read(call) {
            return answered;
        }
        // The loop runs an act only once it was approved.
        match self.acts.iter().find(|a| a.spec.name == call.name) {
            Some(act) => call_arguments(call).and_then(|args| (act.run)(&self.status, args)),
            None => Err(format!("no tool is named {:?}", call.name)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tools() -> AskTools {
        let status = Status::new("Cam", false, 4, 4);
        AskTools {
            status: Arc::new(status),
            offset: Offset::UTC,
            acts: Vec::new(),
        }
    }

    fn call(tools: &mut AskTools, name: &str, arguments: &str) -> Result<Value, String> {
        let call = ToolCall {
            id: "c".into(),
            name: name.into(),
            arguments: arguments.into(),
        };
        tools
            .call(&call, 1000, &CancelToken::default())
            .map(|text| serde_json::from_str(&text).unwrap())
    }

    #[test]
    fn every_read_tool_answers_json_and_none_acts() {
        let mut tools = tools();
        let specs = tools.tools();
        assert_eq!(
            specs.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(),
            [CAMERA_STATUS, VISITS, DAY_SUMMARY, DETECTION_HISTORY]
        );
        assert!(specs.iter().all(|s| !s.acts));
        let status = call(&mut tools, CAMERA_STATUS, "").unwrap();
        assert_eq!(status["name"], "Cam");
        assert_eq!(status["watching"], "cat");
        let visits = call(&mut tools, VISITS, r#"{"days":3}"#).unwrap();
        assert_eq!(
            (visits["days"].as_u64(), visits["count"].as_u64()),
            (Some(3), Some(0))
        );
        let day = call(&mut tools, DAY_SUMMARY, r#"{"day":"2026-11-04"}"#).unwrap();
        assert_eq!(
            (day["day"].as_str(), day["visits"].as_u64()),
            (Some("2026-11-04"), Some(0))
        );
        let recent = call(&mut tools, DETECTION_HISTORY, "{}").unwrap();
        assert_eq!(recent["recent"], json!([]));
    }

    #[test]
    fn a_bad_argument_or_an_unknown_name_is_the_error_the_model_reads() {
        let mut tools = tools();
        let too_far = call(&mut tools, VISITS, r#"{"days":31}"#).unwrap_err();
        assert!(
            too_far.contains("days is not a whole number from 0 to 30"),
            "{too_far}"
        );
        let not_a_day = call(&mut tools, DAY_SUMMARY, r#"{"day":"yesterday"}"#).unwrap_err();
        assert!(not_a_day.contains("YYYY-MM-DD"), "{not_a_day}");
        let no_object = call(&mut tools, DETECTION_HISTORY, "[1]").unwrap_err();
        assert!(no_object.contains("takes a JSON object"), "{no_object}");
        let unknown = call(&mut tools, "open_door", "{}").unwrap_err();
        assert!(unknown.contains("no tool is named"), "{unknown}");
    }

    #[test]
    fn the_settings_act_changes_only_what_it_names_and_refuses_a_bad_value_whole() {
        let mut tools = tools();
        tools.acts = vec![settings_act()];
        let spec = tools.tools().pop().unwrap();
        assert_eq!((spec.name.as_str(), spec.acts), (SET_SETTINGS, true));
        let changed = call(
            &mut tools,
            SET_SETTINGS,
            r#"{"rotate":90,"classes":["cat","dog"]}"#,
        )
        .unwrap();
        assert_eq!(changed["settings"]["rotate"], 90, "{changed}");
        assert_eq!(changed["settings"]["classes"], json!(["cat", "dog"]));
        assert_eq!(changed["settings"]["name"], "Cam");
        let before = tools.status.settings_json();
        let refused = call(&mut tools, SET_SETTINGS, r#"{"score":0.5,"rotate":45}"#).unwrap_err();
        assert!(
            refused.contains("rotate must be 0, 90, 180 or 270"),
            "{refused}"
        );
        assert_eq!(
            tools.status.settings_json(),
            before,
            "a refused change changes nothing"
        );
        let unknown = call(&mut tools, SET_SETTINGS, r#"{"ignore":[]}"#).unwrap_err();
        assert!(unknown.contains("no setting ignore"), "{unknown}");
        let none = call(&mut tools, SET_SETTINGS, "{}").unwrap_err();
        assert!(none.contains("at least one"), "{none}");
        let typed = call(&mut tools, SET_SETTINGS, r#"{"name":7}"#).unwrap_err();
        assert!(typed.contains("wrong type"), "{typed}");
        let bird = call(&mut tools, SET_SETTINGS, r#"{"classes":["dragon"]}"#).unwrap_err();
        assert!(bird.contains("no COCO class"), "{bird}");
    }

    #[test]
    fn the_days_of_a_list_are_whole_local_days_with_today() {
        let now = local(1_793_752_200, Offset::from_hours(1).unwrap()).unwrap();
        let day = |days| first_day(&now, days).to_string();
        assert_eq!((day(1), day(2)), ("2026-11-04".into(), "2026-11-03".into()));
        assert_eq!(day(30), "2026-10-06");
    }

    #[test]
    fn a_list_names_the_visits_it_leaves_out_and_the_tool_that_has_them() {
        let mut tools = tools();
        let arrived = crate::presence::Change::Arrived {
            count: 1,
            best: 0.9,
            class: 15,
        };
        tools.status.set_detection(true, Some(0.9), Some(&arrived));
        let all = call(&mut tools, VISITS, "{}").unwrap();
        assert!(all["note"].is_null(), "nothing is left out: {all}");
        let cut = call(&mut tools, VISITS, r#"{"max":0}"#).unwrap();
        let note = cut["note"].as_str().unwrap();
        assert!(
            note.contains("holds 1 more visits") && note.contains(DAY_SUMMARY),
            "{note}"
        );
    }

    #[test]
    fn the_visits_are_newest_first_local_and_capped() {
        let mut tools = tools();
        tools.offset = Offset::from_hours(1).unwrap();
        let now = u64::try_from(jiff::Timestamp::now().as_second()).unwrap();
        let arrived = crate::presence::Change::Arrived {
            count: 1,
            best: 0.9,
            class: 15,
        };
        tools.status.set_detection(true, Some(0.9), Some(&arrived));
        let visits = call(&mut tools, VISITS, r#"{"max":0}"#).unwrap();
        assert_eq!(
            (
                visits["count"].as_u64(),
                visits["visits"].as_array().map(Vec::len)
            ),
            (Some(1), Some(0))
        );
        let visits = call(&mut tools, VISITS, "{}").unwrap();
        let first = visits["visits"][0]["arrived"].as_str().unwrap();
        let expect = local(now, tools.offset)
            .unwrap()
            .strftime("%Y-%m-%d")
            .to_string();
        assert!(first.starts_with(&expect), "{first}");
        let recent = call(&mut tools, DETECTION_HISTORY, "{}").unwrap();
        assert_eq!(recent["recent"][0]["class"], "cat", "{recent}");
    }
}
