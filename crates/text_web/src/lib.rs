//! A GenAI model directory's tokenizer and chat template for the browser: the prompt ids and the decode.
//!
//! JS sees `ChatTokenizer`, built from the bytes of `tokenizer.json` and the text of the model's chat template.
//! `chatIds` renders the messages through the template and encodes the result as GenAI does, without special tokens
//! of its own; `decode` turns ids back into text. A refusal throws an `Error` whose `name` is its kind (`Tokenizer`,
//! `Template`, `Messages`) and whose `message` is the cause. It keeps no state but the tokenizer and needs no threads.

// The owner's hard gate on function size; clippy.toml holds the limit.
#![warn(clippy::too_many_lines)]
// Not forbid: wasm-bindgen's generated export glue is unsafe; this crate writes no unsafe code of its own.
#![deny(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented
    )
)]

use std::fmt;

use serde_json::Value;
use tokenizers::Tokenizer;
use wasm_bindgen::prelude::*;

/// Why a call was refused; the variant is the JS error's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextWebError {
    /// `tokenizer.json` did not load, or encoding or decoding failed.
    Tokenizer(String),
    /// The chat template did not parse or render.
    Template(String),
    /// The messages are not a JSON array of objects with a string `role` and `content`.
    Messages(String),
}

impl TextWebError {
    fn kind(&self) -> &'static str {
        match self {
            Self::Tokenizer(_) => "Tokenizer",
            Self::Template(_) => "Template",
            Self::Messages(_) => "Messages",
        }
    }
}

impl fmt::Display for TextWebError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (Self::Tokenizer(m) | Self::Template(m) | Self::Messages(m)) = self;
        write!(f, "{}: {m}", self.kind())
    }
}

impl std::error::Error for TextWebError {}

impl From<TextWebError> for JsValue {
    fn from(error: TextWebError) -> Self {
        let js = js_sys::Error::new(&error.to_string());
        js.set_name(error.kind());
        js.into()
    }
}

/// The messages as the template reads them, checked so a malformed list is refused before rendering.
pub fn parse_messages(messages_json: &str) -> Result<Value, TextWebError> {
    let value: Value =
        serde_json::from_str(messages_json).map_err(|e| TextWebError::Messages(e.to_string()))?;
    let list = value
        .as_array()
        .ok_or_else(|| TextWebError::Messages("not a JSON array".into()))?;
    for (i, message) in list.iter().enumerate() {
        let text = |key: &str| message.get(key).and_then(Value::as_str);
        if text("role").is_none() || text("content").is_none() {
            return Err(TextWebError::Messages(format!(
                "message {i} lacks a string role or content"
            )));
        }
    }
    Ok(value)
}

// No wasm_bindgen under rustdoc: its impls of the doc(hidden) describe traits link anchors no page has.
/// A model directory's tokenizer and its chat template.
#[cfg_attr(not(doc), wasm_bindgen)]
pub struct ChatTokenizer {
    tokenizer: Tokenizer,
    template: String,
}

#[cfg_attr(not(doc), wasm_bindgen)]
impl ChatTokenizer {
    /// From the bytes of `tokenizer.json` and the chat template's text (`chat_template.jinja`).
    #[cfg_attr(not(doc), wasm_bindgen(constructor))]
    pub fn new(tokenizer_json: &[u8], chat_template: &str) -> Result<ChatTokenizer, TextWebError> {
        let tokenizer = Tokenizer::from_bytes(tokenizer_json)
            .map_err(|e| TextWebError::Tokenizer(e.to_string()))?;
        // Parsed once here, so a broken template is refused at load and not at the first message.
        minijinja::Environment::new()
            .template_from_str(chat_template)
            .map_err(|e| TextWebError::Template(e.to_string()))?;
        Ok(Self {
            tokenizer,
            template: chat_template.to_owned(),
        })
    }

    /// The messages (a JSON array) through the chat template, as GenAI's `apply_chat_template` renders them.
    pub fn prompt(
        &self,
        messages_json: &str,
        add_generation_prompt: bool,
    ) -> Result<String, TextWebError> {
        let messages = parse_messages(messages_json)?;
        minijinja::Environment::new()
            .render_str(
                &self.template,
                minijinja::context! { messages => messages, add_generation_prompt => add_generation_prompt },
            )
            .map_err(|e| TextWebError::Template(e.to_string()))
    }

    /// The prompt's token ids; GenAI encodes the rendered text without adding special tokens of its own.
    #[cfg_attr(not(doc), wasm_bindgen(js_name = chatIds))]
    pub fn chat_ids(
        &self,
        messages_json: &str,
        add_generation_prompt: bool,
    ) -> Result<Vec<u32>, TextWebError> {
        let text = self.prompt(messages_json, add_generation_prompt)?;
        self.encode(&text)
    }

    /// One text's token ids, without special tokens.
    pub fn encode(&self, text: &str) -> Result<Vec<u32>, TextWebError> {
        self.tokenizer
            .encode(text, false)
            .map(|encoding| encoding.get_ids().to_vec())
            .map_err(|e| TextWebError::Tokenizer(e.to_string()))
    }

    /// The ids as text; `skip_special` drops special tokens such as the end token, as GenAI's decode does.
    pub fn decode(&self, ids: &[u32], skip_special: bool) -> Result<String, TextWebError> {
        self.tokenizer
            .decode(ids, skip_special)
            .map_err(|e| TextWebError::Tokenizer(e.to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A word-level vocabulary small enough to read: each word is one id, and <s> is special.
    const TOKENIZER: &str = r#"{"version":"1.0","truncation":null,"padding":null,
      "added_tokens":[{"id":0,"content":"<s>","single_word":false,"lstrip":false,"rstrip":false,"normalized":false,"special":true}],
      "normalizer":null,"pre_tokenizer":{"type":"Whitespace"},"post_processor":null,"decoder":null,
      "model":{"type":"WordLevel","vocab":{"<s>":0,"hello":1,"world":2,"user":3,"[unk]":4},"unk_token":"[unk]"}}"#;
    const TEMPLATE: &str = "{% for m in messages %}<s> {{ m['role'] }} {{ m['content'] }} {% endfor %}{% if add_generation_prompt %}<s>{% endif %}";

    fn chat() -> ChatTokenizer {
        ChatTokenizer::new(TOKENIZER.as_bytes(), TEMPLATE).unwrap()
    }

    #[test]
    fn the_prompt_is_the_template_rendered_and_encoded_without_extra_specials() {
        let messages = r#"[{"role":"user","content":"hello world"}]"#;
        assert_eq!(
            chat().prompt(messages, true).unwrap(),
            "<s> user hello world <s>"
        );
        assert_eq!(
            chat().chat_ids(messages, true).unwrap(),
            vec![0, 3, 1, 2, 0]
        );
        assert_eq!(
            chat().chat_ids(messages, false).unwrap(),
            vec![0, 3, 1, 2],
            "no generation prompt, no trailing <s>"
        );
    }

    #[test]
    fn decode_keeps_or_drops_special_tokens() {
        assert_eq!(chat().decode(&[0, 1, 2], true).unwrap(), "hello world");
        assert_eq!(chat().decode(&[0, 1, 2], false).unwrap(), "<s> hello world");
    }

    #[test]
    fn malformed_inputs_are_refused_by_kind() {
        let kind = |r: Result<Vec<u32>, TextWebError>| r.unwrap_err().kind();
        assert_eq!(kind(chat().chat_ids("{}", true)), "Messages");
        assert_eq!(
            kind(chat().chat_ids("[{\"role\":\"user\"}]", true)),
            "Messages"
        );
        assert_eq!(kind(chat().chat_ids("not json", true)), "Messages");
        assert!(matches!(
            ChatTokenizer::new(b"{}", TEMPLATE),
            Err(TextWebError::Tokenizer(_))
        ));
        assert!(matches!(
            ChatTokenizer::new(TOKENIZER.as_bytes(), "{% for %}"),
            Err(TextWebError::Template(_))
        ));
        let unknown =
            ChatTokenizer::new(TOKENIZER.as_bytes(), "{{ messages | nosuchfilter }}").unwrap();
        assert!(
            matches!(unknown.prompt("[]", true), Err(TextWebError::Template(_))),
            "an unknown filter fails at render"
        );
        assert_eq!(
            TextWebError::Messages("x".into()).to_string(),
            "Messages: x"
        );
    }
}
