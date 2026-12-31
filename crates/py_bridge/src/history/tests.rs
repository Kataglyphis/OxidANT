use super::*;

fn cat() -> Detection {
    Detection {
        x1: 1.0,
        y1: 2.0,
        x2: 3.0,
        y2: 4.0,
        score: 0.5,
        class_id: 15,
    }
}

fn answered(history: &History, arguments: &str) -> Value {
    serde_json::from_str(&history.answer(arguments).unwrap()).unwrap()
}

#[test]
fn the_answer_counts_the_frames_names_the_class_and_lists_the_newest_box_first() {
    let history = History::new("ort", "cuda");
    history.record(1, &[cat(), cat()]);
    history.record(2, &[]);
    history.record(3, &[cat()]);
    let answer = answered(&history, r#"{"window_ms": 5000, "max_recent": 1}"#);
    assert_eq!(answer["available"], true);
    assert_eq!(
        (&answer["window_ms"], &answer["frames"]),
        (&json!(5000), &json!(3))
    );
    assert_eq!(
        answer["counts"],
        json!([{"class_id": 15, "label": "cat", "detections": 3, "peak": 2}])
    );
    let recent = answer["recent"].as_array().unwrap();
    assert_eq!(recent.len(), 1);
    assert_eq!(recent[0]["frame_sequence"], 3);
    assert_eq!(recent[0]["box"], json!([1.0, 2.0, 3.0, 4.0]));
    assert_eq!(
        (&answer["backend"], &answer["execution_provider"]),
        (&json!("ort"), &json!("cuda"))
    );
}

#[test]
fn a_cleared_history_answers_its_default_window_empty() {
    let history = History::new("tract", "cpu");
    history.record(1, &[cat()]);
    history.clear();
    let answer = answered(&history, "");
    assert_eq!(answer["window_ms"], DEFAULT_WINDOW_MS);
    assert_eq!(
        (&answer["frames"], &answer["counts"]),
        (&json!(0), &json!([]))
    );
    assert_eq!(answer["backend"], Value::Null);
}

#[test]
fn bad_arguments_are_errors_the_model_reads() {
    let history = History::new("ort", "cpu");
    for arguments in [
        r#"{"window_ms": -1}"#,
        r#"{"max_recent": 999}"#,
        "[1]",
        "no",
    ] {
        assert!(
            !history.answer(arguments).unwrap_err().is_empty(),
            "{arguments}"
        );
    }
}

#[test]
fn an_engines_name_is_kept_once() {
    let first = kept("a-new-engine");
    assert!(std::ptr::eq(first, kept(&String::from("a-new-engine"))));
}
