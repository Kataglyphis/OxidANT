//! ModelANT's text-generation-v1 contract, replayed on the released model llm.lock fetches: exact greedy token ids.
#![cfg(any(target_os = "linux", target_os = "windows"))]

mod common;

use common::{genai_required, llm_model, llm_models_dir, model_required};
use kataglyphis_text::download;
use kataglyphis_text::genai::{GenaiGenerator, Provider};
use kataglyphis_text::{CancelToken, ChatMessage, FinishReason, GenerationOptions, TextBackend};

/// ModelANT's contracts/text-generation-v1.json at the recorded gitlink; its ids are those of the release llm.lock pins.
const CONTRACT: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../third_party/ModelANT/contracts/text-generation-v1.json"
));

#[test]
fn every_contract_case_decodes_to_its_expected_ids() {
    if !GenaiGenerator::library_available() && !genai_required() {
        eprintln!("SKIP: no chain GenAI loads here; CI sets KATAGLYPHIS_REQUIRE_GENAI=1");
        return;
    }
    let contract: serde_json::Value = serde_json::from_str(CONTRACT).unwrap();
    let cases = contract["cases"].as_array().unwrap();
    assert!(!cases.is_empty(), "the contract has no case");
    // The models llm.lock pins for this target; a case for any other is left out, as text-web-contract.mjs does.
    let pinned: Vec<String> = download::catalog()
        .iter()
        .filter_map(|model| model.name().map(str::to_owned))
        .collect();
    for case in cases {
        let name = case["name"].as_str().unwrap();
        let model = case["model"].as_str().unwrap();
        if !pinned.iter().any(|pin| pin == model) {
            eprintln!(
                "SKIP: {name}: {model} is not in this repository's llm.lock or does not run here"
            );
            continue;
        }
        let dir = llm_models_dir().join(model);
        if !dir.join("genai_config.json").is_file() {
            // The lanes fetch llm.lock's -dml archive only with -IncludeDirectML (~310 MB), so its absence is no failure.
            assert!(
                !model_required() || model.ends_with("-dml"),
                "{} is missing: scripts/linux/fetch-models.sh --llm fetches it",
                dir.display()
            );
            eprintln!("SKIP: {name}: no {}", dir.display());
            continue;
        }
        let messages: Vec<ChatMessage> = case["messages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| ChatMessage::new(m["role"].as_str().unwrap(), m["content"].as_str().unwrap()))
            .collect();
        let expected: Vec<i32> = case["expected_ids"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_i64().unwrap() as i32)
            .collect();
        let options = GenerationOptions {
            max_new_tokens: case["max_new_tokens"].as_u64().unwrap() as u32,
            ..GenerationOptions::default()
        };
        let mut generator =
            GenaiGenerator::load(&dir, Provider::Cpu).unwrap_or_else(|e| panic!("{name}: {e}"));
        let result = generator
            .generate(&messages, &options, &CancelToken::default(), &mut |_| {})
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert_eq!(result.tokens, expected, "{name}: {:?}", result.text);
        let must_contain = case["must_contain"].as_str().unwrap();
        assert!(
            result.text.contains(must_contain),
            "{name}: {:?} lacks {must_contain:?}",
            result.text
        );
        eprintln!("{name}: {:?} {:?}", result.tokens, result.text);
        assert_ne!(result.finish_reason, FinishReason::Cancelled);
    }
}

/// Qwen3 thinks before it answers unless its template is told not to, which an agent turn does (owner 2026-12-02).
// riscv64 runs 4-bit models on scalar MLAS under QEMU only (BACKLOG RVV MatMulNBits), too slow for a 0.6B model.
#[cfg_attr(
    target_arch = "riscv64",
    ignore = "Qwen3-0.6B under QEMU on scalar MLAS"
)]
#[test]
fn qwen3_answers_at_once_with_thinking_off() {
    if !GenaiGenerator::library_available() && !genai_required() {
        eprintln!("SKIP: no chain GenAI loads here; CI sets KATAGLYPHIS_REQUIRE_GENAI=1");
        return;
    }
    let Some(dir) = llm_model("qwen3_0_6b-cpu") else {
        return;
    };
    let mut generator = GenaiGenerator::load(&dir, Provider::Cpu).unwrap();
    let messages = [ChatMessage::user(
        "What is 2 + 2? Answer with the number only.",
    )];
    let mut generate = |enable_thinking| {
        let options = GenerationOptions {
            max_new_tokens: 24,
            enable_thinking,
            ..GenerationOptions::default()
        };
        generator
            .generate(&messages, &options, &CancelToken::default(), &mut |_| {})
            .unwrap()
    };
    let off = generate(Some(false));
    assert_eq!(off.thinking_chars, 0, "{off:?}");
    assert!(off.text.contains('4'), "{off:?}");
    let default = generate(None);
    assert!(
        default.thinking_chars > 0,
        "Qwen3 thinks by default: {default:?}"
    );
}
