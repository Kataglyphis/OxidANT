//! The native half of the browser tokenizer's contract check: each `text-generation-v1` case whose model directory
//! is present, its chat prompt's ids and the decode of its expected ids, printed as JSON for
//! `scripts/linux/text-web-contract.mjs` to compare with wasm and with GenAI. Absent models are listed as skipped.
//!
//! `cargo run -p kataglyphis_text_web --example contract_report -- <text-generation-v1.json> <models dir>`

use std::path::Path;

use kataglyphis_text_web::ChatTokenizer;
use serde_json::{json, Value};

fn main() {
    let mut args = std::env::args().skip(1);
    let (contract, models) = match (args.next(), args.next()) {
        (Some(c), Some(m)) => (c, m),
        _ => {
            eprintln!("usage: contract_report <text-generation-v1.json> <models dir>");
            std::process::exit(2);
        }
    };
    let contract: Value =
        serde_json::from_str(&std::fs::read_to_string(&contract).expect("the contract file"))
            .expect("the contract's JSON");
    let (mut cases, mut skipped) = (Vec::new(), Vec::new());
    for case in contract["cases"].as_array().expect("the contract's cases") {
        let model = case["model"].as_str().expect("a case's model");
        let dir = Path::new(&models).join(model);
        // A consumer checks only the models its own llm.lock pins, and says which cases it left out.
        if !dir.join("tokenizer.json").is_file() {
            skipped.push(json!({ "name": case["name"], "model": model }));
            continue;
        }
        let read = |file: &str| {
            std::fs::read(dir.join(file))
                .unwrap_or_else(|e| panic!("{}: {e}", dir.join(file).display()))
        };
        let template = String::from_utf8(read("chat_template.jinja")).expect("a UTF-8 template");
        let tokenizer =
            ChatTokenizer::new(&read("tokenizer.json"), &template).expect("the model's tokenizer");
        let ids = tokenizer
            .chat_ids(&case["messages"].to_string(), true, None)
            .expect("the case's prompt ids");
        let expected: Vec<u32> =
            serde_json::from_value(case["expected_ids"].clone()).expect("the expected ids");
        let decoded = tokenizer
            .decode(&expected, true)
            .expect("the expected ids' text");
        cases.push(
            json!({ "name": case["name"], "model": model, "prompt_ids": ids, "decoded": decoded }),
        );
    }
    println!("{}", json!({ "cases": cases, "skipped": skipped }));
}
