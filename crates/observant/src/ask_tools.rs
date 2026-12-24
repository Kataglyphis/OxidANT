//! `/ask`'s tools over the camera's state: reads run at once, an act waits for the user's approve; see
//! `docs/observant.md`.

use std::sync::Arc;

use jiff::tz::Offset;
use jiff::{ToSpan as _, Zoned};
use kataglyphis_text::agent::ToolRegistry;
use kataglyphis_text::tools::{call_arguments, no_parameters, whole_number};
use kataglyphis_text::{CancelToken, ToolCall, ToolSpec};
use serde_json::{json, Map, Value};

use crate::ask::{chosen_day, day_facts, local};
use crate::status::{Settings, Status, Stay};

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
                 "description": "How many days back, today included; default 7."},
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
            "Each visit of the last days, newest first: its local arrival time and its stay in seconds (null while it lasts). The list is whole from first_day on; older_visits more are in the log, not listed. For an earlier day call day_summary.",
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

/// The visits of the last `days` local days, at most `max`, and what the list leaves out; `stays` is newest first.
fn visits_answer(stays: &[Stay], now: &Zoned, days: u64, max: u64) -> Value {
    let (today, offset) = (now.date(), now.offset());
    let back = i64::try_from(days.saturating_sub(1)).unwrap_or(0);
    let from = today.checked_sub(back.days()).unwrap_or(today);
    let day_of = |arrived: u64| local(arrived, offset).map(|at| at.date());
    let inside: Vec<&Stay> = stays
        .iter()
        .filter(|(arrived, _)| day_of(*arrived).is_some_and(|day| day >= from))
        .collect();
    let listed = inside.len().min(usize::try_from(max).unwrap_or(usize::MAX));
    // The day of the newest visit `max` cut is not whole in the list; without a day after it there is no first day.
    let first_day = match inside.get(listed) {
        None => Some(from),
        Some((cut, _)) => day_of(*cut)
            .and_then(|day| day.tomorrow().ok())
            .filter(|day| *day <= today),
    };
    let visits: Vec<Value> = inside[..listed]
        .iter()
        .map(|(arrived, stayed)| json!({"arrived": clock(*arrived, offset), "stayed_s": stayed}))
        .collect();
    json!({"days": days, "count": inside.len(), "first_day": first_day.map(|day| day.to_string()),
           "older_visits": stays.len() - listed, "visits": visits})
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
                Ok(visits_answer(&self.status.stays(), &self.now(), days, max))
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

    /// 2026-12-22 01:30 in UTC+1.
    fn night() -> (Zoned, u64) {
        let offset = Offset::from_hours(1).unwrap();
        let now = jiff::civil::date(2026, 12, 22)
            .at(1, 30, 0, 0)
            .to_zoned(jiff::tz::TimeZone::fixed(offset))
            .unwrap();
        let seconds = u64::try_from(now.timestamp().as_second()).unwrap();
        (now, seconds)
    }

    const HOUR: u64 = 3600;
    const DAY: u64 = 24 * HOUR;

    /// What an answer says beside the visits it lists: their number, `count`, `first_day` and `older_visits`.
    fn bounds(answer: &Value) -> (usize, u64, Option<&str>, u64) {
        (
            answer["visits"].as_array().unwrap().len(),
            answer["count"].as_u64().unwrap(),
            answer["first_day"].as_str(),
            answer["older_visits"].as_u64().unwrap(),
        )
    }

    #[test]
    fn a_window_without_visits_says_that_the_log_holds_older_ones() {
        let (now, at) = night();
        let stays = [(at - 2 * DAY, Some(5)), (at - 10 * DAY, Some(5))];
        let today = visits_answer(&stays, &now, 1, 50);
        assert_eq!(bounds(&today), (0, 0, Some("2026-12-22"), 2), "{today}");
        let three = visits_answer(&stays, &now, 3, 50);
        assert_eq!(bounds(&three), (1, 1, Some("2026-12-20"), 1), "{three}");
        let month = visits_answer(&stays, &now, 30, 50);
        assert_eq!(bounds(&month), (2, 2, Some("2026-11-23"), 0), "{month}");
    }

    #[test]
    fn the_day_max_cuts_through_is_not_called_whole() {
        let (now, at) = night();
        // Today 00:30; 21 December 22:30, 18:30 and 14:30; 20 December 22:30.
        let stays: Vec<Stay> = [1, 3, 7, 11, 27].map(|h| (at - h * HOUR, Some(9))).into();
        let cut = |max| visits_answer(&stays, &now, 30, max);
        assert_eq!(bounds(&cut(2)), (2, 5, Some("2026-12-22"), 3));
        assert_eq!(bounds(&cut(4)), (4, 5, Some("2026-12-21"), 1));
        assert_eq!(bounds(&cut(5)), (5, 5, Some("2026-11-23"), 0));
        // Today itself is cut: no day is whole.
        assert_eq!(bounds(&cut(0)), (0, 5, None, 5));
    }

    #[test]
    fn a_day_back_is_a_whole_local_day_and_not_24_hours() {
        let (now, at) = night();
        // 21 December 00:10 local, 25 hours and 20 minutes ago, and still 20 December in UTC.
        let stays = [(at - 25 * HOUR - 20 * 60, Some(9))];
        assert_eq!(visits_answer(&stays, &now, 2, 50)["count"], 1);
        assert_eq!(visits_answer(&stays, &now, 1, 50)["count"], 0);
    }

    #[test]
    fn the_visits_tool_names_what_a_kept_log_holds_beyond_its_window() {
        let dir = tempfile::tempdir().unwrap();
        let now = u64::try_from(jiff::Timestamp::now().as_second()).unwrap();
        let (recent, old) = (now - 2 * DAY, now - 10 * DAY);
        let kept = json!({"last_seen": recent, "visits": 2, "history": [[recent, 5], [old, 5]]});
        std::fs::write(dir.path().join("visits.json"), kept.to_string()).unwrap();
        let mut tools = tools();
        tools.status =
            Arc::new(Status::new("Cam", false, 4, 4).remember_in(dir.path().to_path_buf()));
        let answer = call(&mut tools, VISITS, r#"{"days":3}"#).unwrap();
        let first = local(recent, Offset::UTC).unwrap().date().to_string();
        assert_eq!(bounds(&answer), (1, 1, Some(first.as_str()), 1), "{answer}");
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
        // Today's visit is cut, so no day is whole.
        assert_eq!(
            (&visits["first_day"], visits["older_visits"].as_u64()),
            (&Value::Null, Some(1)),
            "{visits}"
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
