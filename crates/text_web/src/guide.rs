//! llguidance in the browser (TP-W6.7, hub CON316): a JSON schema compiled to a per-step token mask over the model's
//! own vocabulary, built as GenAI builds its guidance: the token bytes from `tokenizer.json`, the vocabulary size and
//! the first end token from `genai_config.json`, the model's tokenizer for the grammar's forced text, and llguidance's
//! default slices without fast-forward tokens or backtracking.

use std::sync::Arc;

use llguidance::api::TopLevelGrammar;
use llguidance::earley::SlicedBiasComputer;
use llguidance::toktrie::{
    InferenceCapabilities, TokEnv, TokRxInfo, TokTrie, TokenId, TokenizerEnv,
};
use llguidance::{Matcher, ParserFactory};
use tokenizers::Tokenizer;

use crate::TextWebError;

/// The trie llguidance walks and the tokenizer that encodes a grammar's literal text.
struct ModelTokens {
    trie: TokTrie,
    tokenizer: Tokenizer,
}

impl TokenizerEnv for ModelTokens {
    fn tok_trie(&self) -> &TokTrie {
        &self.trie
    }

    fn tokenize_bytes(&self, s: &[u8]) -> Vec<TokenId> {
        // GenAI hands llguidance its own encoder; bytes that are no UTF-8 take the trie's greedy split.
        match std::str::from_utf8(s).map(|text| self.tokenizer.encode(text, false)) {
            Ok(Ok(encoding)) => encoding.get_ids().to_vec(),
            _ => self.trie.greedy_tokenize(s),
        }
    }
}

/// A model's guidance: the factory every schema of a run compiles against.
pub struct Guidance {
    factory: Arc<ParserFactory>,
}

impl Guidance {
    /// From `tokenizer.json`'s bytes and `genai_config.json`'s text, whose `vocab_size` sizes the mask.
    pub fn new(tokenizer_json: &[u8], genai_config: &str) -> Result<Self, TextWebError> {
        let grammar = |e: &dyn std::fmt::Display| TextWebError::Grammar(e.to_string());
        let config: serde_json::Value =
            serde_json::from_str(genai_config).map_err(|e| grammar(&e))?;
        let model = &config["model"];
        let eos = model["eos_token_id"]
            .as_u64()
            .or_else(|| model["eos_token_id"][0].as_u64())
            .and_then(|id| TokenId::try_from(id).ok())
            .ok_or_else(|| {
                TextWebError::Grammar("genai_config.json names no eos_token_id".into())
            })?;
        let json: serde_json::Value =
            serde_json::from_slice(tokenizer_json).map_err(|e| grammar(&e))?;
        let mut tokens =
            llguidance::token_bytes_from_tokenizer_json(&json).map_err(|e| grammar(&e))?;
        let vocab = model["vocab_size"]
            .as_u64()
            .and_then(|v| usize::try_from(v).ok())
            .unwrap_or(0);
        if tokens.len() < vocab {
            tokens.resize(vocab, Vec::new());
        }
        let size = u32::try_from(tokens.len()).map_err(|e| grammar(&e))?;
        let tokenizer = Tokenizer::from_bytes(tokenizer_json)
            .map_err(|e| TextWebError::Tokenizer(e.to_string()))?;
        let env: TokEnv = Arc::new(ModelTokens {
            trie: TokTrie::from(&TokRxInfo::new(size, eos), &tokens),
            tokenizer,
        });
        let mut factory = ParserFactory::new(
            &env,
            InferenceCapabilities::default(),
            &SlicedBiasComputer::general_slices(),
        )
        .map_err(|e| grammar(&e))?;
        // The browser has no stderr to read; a refusal reaches the caller as its error.
        factory.quiet();
        Ok(Self {
            factory: Arc::new(factory),
        })
    }

    /// The vocabulary the mask covers, `genai_config.json`'s `vocab_size` or the tokenizer's, whichever is larger.
    pub fn vocab_size(&self) -> usize {
        self.factory.tok_env().tok_trie().vocab_size()
    }

    /// A schema's constraint; one llguidance cannot compile is refused as `Grammar`.
    pub fn constraint(&self, json_schema: &str) -> Result<Constraint, TextWebError> {
        let grammar = TopLevelGrammar::from_tagged_str("json_schema", json_schema)
            .map_err(|e| TextWebError::Grammar(e.to_string()))?;
        let matcher = Matcher::new(self.factory.create_parser(grammar));
        match matcher.get_error() {
            Some(e) => Err(TextWebError::Grammar(e)),
            None => Ok(Constraint { matcher }),
        }
    }
}

/// One generation's grammar state: the mask before each draw, then the drawn token.
pub struct Constraint {
    matcher: Matcher,
}

impl Constraint {
    /// The allowed ids, bit `id & 31` of word `id >> 5`; only the end token once the grammar is complete.
    pub fn mask(&mut self) -> Result<Vec<u32>, TextWebError> {
        self.matcher
            .compute_mask_or_eos()
            .map(|mask| mask.as_slice().to_vec())
            .map_err(|e| TextWebError::Grammar(e.to_string()))
    }

    /// Takes the drawn token; the end token after a complete answer stops the grammar.
    pub fn commit(&mut self, token: u32) -> Result<(), TextWebError> {
        if self.matcher.is_stopped() {
            return Ok(());
        }
        self.matcher
            .consume_token(token)
            .map_err(|e| TextWebError::Grammar(e.to_string()))
    }
}

// wasm32 only, like llguidance here: text-web.sh runs them in node through wasm-bindgen-test-runner.
#[cfg(test)]
mod tests {
    use super::*;
    use wasm_bindgen_test::wasm_bindgen_test as test;

    // A byte-level vocabulary like the hub's tiny model: one token per byte, then the end token.
    fn tiny() -> (String, String) {
        let unicode = byte_unicode();
        let vocab: serde_json::Map<String, serde_json::Value> = (0..256u32)
            .map(|b| (unicode[b as usize].to_string(), b.into()))
            .chain([("<|end|>".to_string(), 256.into())])
            .collect();
        let tok = serde_json::json!({"version": "1.0", "truncation": null, "padding": null,
            "added_tokens": [{"id": 256, "content": "<|end|>", "single_word": false, "lstrip": false, "rstrip": false,
                              "normalized": false, "special": true}],
            "normalizer": null, "pre_tokenizer": {"type": "ByteLevel", "add_prefix_space": false, "trim_offsets": true, "use_regex": true},
            "post_processor": null, "decoder": {"type": "ByteLevel", "add_prefix_space": false, "trim_offsets": true, "use_regex": true},
            "model": {"type": "BPE", "dropout": null, "unk_token": null, "continuing_subword_prefix": null,
                      "end_of_word_suffix": null, "fuse_unk": false, "byte_fallback": false, "vocab": vocab, "merges": []}});
        let config = serde_json::json!({"model": {"eos_token_id": 256, "vocab_size": 257}});
        (tok.to_string(), config.to_string())
    }

    /// GPT-2's byte-to-character table, which a ByteLevel vocabulary spells its bytes with.
    fn byte_unicode() -> Vec<char> {
        let printable = |b: u32| {
            (33..=126).contains(&b) || (161..=172).contains(&b) || (174..=255).contains(&b)
        };
        let mut extra = 0;
        (0..256u32)
            .map(|b| {
                if printable(b) {
                    char::from_u32(b).unwrap()
                } else {
                    extra += 1;
                    char::from_u32(255 + extra).unwrap()
                }
            })
            .collect()
    }

    fn allowed(mask: &[u32]) -> Vec<u32> {
        (0..u32::try_from(mask.len() * 32).unwrap())
            .filter(|id| mask[(id >> 5) as usize] >> (id & 31) & 1 == 1)
            .collect()
    }

    #[test]
    fn a_one_value_enum_allows_its_text_then_only_the_end_token() {
        let (tok, config) = tiny();
        let guidance = Guidance::new(tok.as_bytes(), &config).unwrap();
        assert_eq!(guidance.vocab_size(), 257);
        let mut c = guidance.constraint(r#"{"enum":[7]}"#).unwrap();
        assert_eq!(allowed(&c.mask().unwrap()), vec![u32::from(b'7')]);
        c.commit(u32::from(b'7')).unwrap();
        assert_eq!(
            allowed(&c.mask().unwrap()),
            vec![256],
            "complete: only the end token"
        );
        c.commit(256).unwrap();
        assert_eq!(
            allowed(&c.mask().unwrap()),
            vec![256],
            "stopped: still only the end token"
        );
    }

    #[test]
    fn whitespace_inflexible_json_allows_no_space_and_a_refused_schema_is_a_grammar_error() {
        let (tok, config) = tiny();
        let guidance = Guidance::new(tok.as_bytes(), &config).unwrap();
        let schema = r#"{"type":"object","properties":{"n":{"enum":[7]}},"required":["n"],"additionalProperties":false,"x-guidance":{"whitespace_flexible":false}}"#;
        let mut c = guidance.constraint(schema).unwrap();
        assert_eq!(allowed(&c.mask().unwrap()), vec![u32::from(b'{')]);
        c.commit(u32::from(b'{')).unwrap();
        assert_eq!(
            allowed(&c.mask().unwrap()),
            vec![u32::from(b'"')],
            "no white space after the brace"
        );
        let refused = r##"{"type":"object","properties":{"a":{"$ref":"#/definitions/nowhere"}},"required":["a"]}"##;
        assert!(matches!(
            guidance.constraint(refused),
            Err(TextWebError::Grammar(_))
        ));
        assert!(matches!(
            Guidance::new(tok.as_bytes(), "{}"),
            Err(TextWebError::Grammar(_))
        ));
    }
}
