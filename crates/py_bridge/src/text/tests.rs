use super::*;

#[path = "../../../text/tests/common/mod.rs"]
mod common;

#[test]
fn a_provider_without_a_route_is_refused_before_the_library_loads() {
    let error = Generator::load(Path::new("no-such-model"), "migraphx")
        .err()
        .unwrap();
    assert_eq!(error_kind(&error), "provider_unavailable");
    assert!(error.to_string().contains("migraphx"), "{error}");
}

#[test]
fn every_named_provider_parses() {
    for name in PROVIDERS {
        name.parse::<Provider>().unwrap();
    }
}

#[test]
fn the_finish_reasons_keep_the_apps_names() {
    let names = [
        FinishReason::Stop,
        FinishReason::Length,
        FinishReason::Cancelled,
        FinishReason::ToolCalls,
    ]
    .map(finish_name);
    assert_eq!(names, ["stop", "length", "cancelled", "tool_calls"]);
}

fn generator() -> Option<Generator> {
    if !available() && !common::genai_required() {
        eprintln!("SKIP: no chain GenAI loads here; CI sets KATAGLYPHIS_REQUIRE_GENAI=1");
        return None;
    }
    Some(Generator::load(common::tiny_model_dir(), "cpu").unwrap())
}

fn greedy(tokens: u32) -> GenerationOptions {
    GenerationOptions {
        max_new_tokens: tokens,
        temperature: 0.0,
        ..GenerationOptions::default()
    }
}

#[test]
fn the_pulls_give_the_tiny_models_oracle() {
    let Some(mut generator) = generator() else {
        return;
    };
    let (prompt, continuation, ids) = common::tiny_fixture();
    let turns = [("user".to_owned(), prompt)];
    generator.start(&turns, &greedy(ids.len() as u32)).unwrap();
    let mut text = String::new();
    let result = loop {
        let pulled = generator.pull().unwrap();
        text.push_str(&pulled.text);
        if let Some(result) = pulled.done {
            break result;
        }
    };
    assert_eq!(result.tokens, ids);
    assert_eq!(text, continuation);
    assert_eq!(finish_name(result.finish_reason), "length");
}

#[test]
fn a_cancel_from_the_token_ends_the_generation_as_cancelled() {
    let Some(mut generator) = generator() else {
        return;
    };
    let (prompt, _, _) = common::tiny_fixture();
    generator
        .start(&[("user".to_owned(), prompt)], &greedy(64))
        .unwrap();
    let first = generator.pull().unwrap();
    assert!(first.done.is_none(), "one token is not the whole budget");
    generator.cancel_token().cancel();
    let result = loop {
        if let Some(result) = generator.pull().unwrap().done {
            break result;
        }
    };
    assert_eq!(finish_name(result.finish_reason), "cancelled");
}

#[test]
fn a_missing_model_directory_is_a_load_failure_or_no_library() {
    let error = Generator::load(Path::new("no-such-model"), " CPU ")
        .err()
        .unwrap();
    let kind = error_kind(&error);
    assert!(
        ["model_load_failed", "library_unavailable"].contains(&kind),
        "{kind}: {error}"
    );
    assert_eq!(kind == "library_unavailable", !available());
    // The failure's own words are taken once, so a second take is empty.
    let _ = take_genai_failure();
    assert_eq!(take_genai_failure(), None);
}

#[test]
fn an_endpoint_answers_a_whole_turn_and_a_dead_one_names_its_kind() {
    let mut server = endpoint("http://127.0.0.1:9/", Some("tiny".into()), None);
    assert_eq!(server.base_url, "http://127.0.0.1:9");
    let error = generate(
        &mut server,
        &[("user".to_owned(), "hello".to_owned())],
        &greedy(4),
        &CancelToken::default(),
        &mut |_| {},
    )
    .unwrap_err();
    assert_eq!(error_kind(&error), "endpoint_unreachable", "{error}");
}

#[test]
fn an_agents_backend_gives_the_tiny_models_oracle() {
    let Some(mut generator) = generator() else {
        return;
    };
    let (prompt, continuation, ids) = common::tiny_fixture();
    let mut text = String::new();
    let result = generate(
        generator.backend(),
        &[("user".to_owned(), prompt)],
        &greedy(ids.len() as u32),
        &CancelToken::default(),
        &mut |piece| text.push_str(piece),
    )
    .unwrap();
    assert_eq!((result.tokens, text), (ids, continuation));
}
