//! A GenAI model directory's tokenizer and chat template for the browser: the prompt ids and the decode.
//!
//! JS sees `ChatTokenizer`, built from the bytes of `tokenizer.json` and the text of the model's chat template.
//! `chatIds` renders the messages, and the OpenAI-style tools when given, through the template and encodes the
//! result as GenAI does, without special tokens of its own; `decode` turns ids back into text. A refusal throws an
//! `Error` whose `name` is its kind (`Tokenizer`, `Template`, `Messages`, `Tools`, `Grammar`) and whose `message` is the cause. It keeps no state but the tokenizer and needs no threads.
//!
//! On wasm32 `WebChat` adds llguidance's token mask and one chat turn over the hub's `ort-web-generate.mjs`, and
//! `WebAgent` runs the family's agent loop with that turn as its model (TP-W6.7); a refusal of the text contract
//! throws a `TextGenerationError` whose `code` is the contract's error name. See docs/text.md#the-browser.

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
use std::io;

use serde::Serialize;
use serde_json::Value;
use tokenizers::{DecodeOptions, EncodeOptions, Tokenizer};
use wasm_bindgen::prelude::*;

pub mod chat;
#[cfg(target_arch = "wasm32")]
mod guide;
#[cfg(target_arch = "wasm32")]
mod web;

/// Why a call was refused; the variant is the JS error's name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextWebError {
    /// `tokenizer.json` did not load, or encoding or decoding failed.
    Tokenizer(String),
    /// The chat template did not parse or render.
    Template(String),
    /// The messages are not a JSON array of objects with a string `role` and `content`.
    Messages(String),
    /// The tools are not a JSON array of objects.
    Tools(String),
    /// llguidance refused the schema or the model's vocabulary.
    Grammar(String),
    /// The text contract refused the request or the generation.
    Text(kataglyphis_text::TextError),
}

impl TextWebError {
    fn kind(&self) -> &'static str {
        match self {
            Self::Tokenizer(_) => "Tokenizer",
            Self::Template(_) => "Template",
            Self::Messages(_) => "Messages",
            Self::Tools(_) => "Tools",
            Self::Grammar(_) => "Grammar",
            Self::Text(_) => "TextGenerationError",
        }
    }
}

impl fmt::Display for TextWebError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tokenizer(m)
            | Self::Template(m)
            | Self::Messages(m)
            | Self::Tools(m)
            | Self::Grammar(m) => {
                write!(f, "{}: {m}", self.kind())
            }
            Self::Text(e) => write!(f, "{}: {e}", e.kind()),
        }
    }
}

impl std::error::Error for TextWebError {}

impl From<TextWebError> for JsValue {
    fn from(error: TextWebError) -> Self {
        let js = js_sys::Error::new(&error.to_string());
        js.set_name(error.kind());
        if let TextWebError::Text(e) = &error {
            // As the hub's TextGenerationError: `code` is the contract's error name.
            let _ = js_sys::Reflect::set(&js, &"code".into(), &e.kind().into());
        }
        js.into()
    }
}

/// Python's `json.dumps` spacing, `", "` and `": "`, which the Python-rendered templates GenAI matches print.
struct PythonJson;

impl serde_json::ser::Formatter for PythonJson {
    fn begin_array_value<W: ?Sized + io::Write>(
        &mut self,
        w: &mut W,
        first: bool,
    ) -> io::Result<()> {
        if first {
            Ok(())
        } else {
            w.write_all(b", ")
        }
    }

    fn begin_object_key<W: ?Sized + io::Write>(
        &mut self,
        w: &mut W,
        first: bool,
    ) -> io::Result<()> {
        if first {
            Ok(())
        } else {
            w.write_all(b", ")
        }
    }

    fn begin_object_value<W: ?Sized + io::Write>(&mut self, w: &mut W) -> io::Result<()> {
        w.write_all(b": ")
    }
}

/// `tojson` as a Python template prints it: Python's spacing, the keys in their order and no HTML escapes.
fn python_tojson(value: &minijinja::Value) -> Result<minijinja::Value, minijinja::Error> {
    let mut out = Vec::new();
    value
        .serialize(&mut serde_json::Serializer::with_formatter(
            &mut out, PythonJson,
        ))
        .map_err(|e| {
            minijinja::Error::new(minijinja::ErrorKind::InvalidOperation, e.to_string())
        })?;
    String::from_utf8(out)
        .map(minijinja::Value::from_safe_string)
        .map_err(|e| minijinja::Error::new(minijinja::ErrorKind::InvalidOperation, e.to_string()))
}

/// The template's environment: Python's string methods and Python's `tojson`, as model templates assume.
fn environment() -> minijinja::Environment<'static> {
    let mut env = minijinja::Environment::new();
    env.set_unknown_method_callback(minijinja_contrib::pycompat::unknown_method_callback);
    env.add_filter("tojson", python_tojson);
    env
}

/// JSON text as a template value whose objects keep their key order.
fn ordered(
    json: &str,
    refuse: fn(String) -> TextWebError,
) -> Result<minijinja::Value, TextWebError> {
    serde_json::from_str(json).map_err(|e| refuse(e.to_string()))
}

/// The tools a template reads: a JSON array of OpenAI-style tool objects.
pub fn parse_tools(tools_json: &str) -> Result<minijinja::Value, TextWebError> {
    let checked: Value =
        serde_json::from_str(tools_json).map_err(|e| TextWebError::Tools(e.to_string()))?;
    let list = checked
        .as_array()
        .ok_or_else(|| TextWebError::Tools("not a JSON array".into()))?;
    if let Some(i) = list.iter().position(|tool| !tool.is_object()) {
        return Err(TextWebError::Tools(format!("tool {i} is not an object")));
    }
    ordered(tools_json, TextWebError::Tools)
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
/// `text`'s ids without the post-processor's special tokens.
fn ids_of(tokenizer: &Tokenizer, text: &str) -> tokenizers::Result<Vec<u32>> {
    let encodings = tokenizer
        .encode(text, &EncodeOptions::no_specials())
        .wait()?;
    Ok(encodings.iter().flat_map(|e| e.ids()).copied().collect())
}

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
        let tokenizer = tokenizers::from_bytes(tokenizer_json)
            .map_err(|e| TextWebError::Tokenizer(e.to_string()))?;
        // Parsed once here, so a broken template is refused at load and not at the first message.
        environment()
            .template_from_str(chat_template)
            .map_err(|e| TextWebError::Template(e.to_string()))?;
        Ok(Self {
            tokenizer,
            template: chat_template.to_owned(),
        })
    }

    /// The messages (a JSON array) and the tools (a JSON array, or none) through the chat template, as GenAI's
    /// `apply_chat_template` renders them.
    pub fn prompt(
        &self,
        messages_json: &str,
        add_generation_prompt: bool,
        tools_json: Option<String>,
    ) -> Result<String, TextWebError> {
        parse_messages(messages_json)?;
        self.render(
            messages_json,
            add_generation_prompt,
            tools_json.as_deref(),
            None,
        )
    }

    /// The messages as OpenAI's JSON, an assistant's `content` null beside its calls, through the template.
    pub(crate) fn render(
        &self,
        messages_json: &str,
        add_generation_prompt: bool,
        tools_json: Option<&str>,
        enable_thinking: Option<bool>,
    ) -> Result<String, TextWebError> {
        let messages = ordered(messages_json, TextWebError::Messages)?;
        // Without tools the template's `tools` stays undefined, as in GenAI's render; so does an unset enable_thinking.
        let context = match tools_json.map(parse_tools).transpose()? {
            Some(tools) => minijinja::context! { messages, tools, add_generation_prompt },
            None => minijinja::context! { messages, add_generation_prompt },
        };
        let context = match enable_thinking {
            Some(enable_thinking) => minijinja::context! { enable_thinking, ..context },
            None => context,
        };
        environment()
            .render_str(&self.template, context)
            .map_err(|e| TextWebError::Template(e.to_string()))
    }

    /// The prompt's token ids; GenAI encodes the rendered text without adding special tokens of its own.
    #[cfg_attr(not(doc), wasm_bindgen(js_name = chatIds))]
    pub fn chat_ids(
        &self,
        messages_json: &str,
        add_generation_prompt: bool,
        tools_json: Option<String>,
    ) -> Result<Vec<u32>, TextWebError> {
        let text = self.prompt(messages_json, add_generation_prompt, tools_json)?;
        self.encode(&text)
    }

    /// One text's token ids, without special tokens.
    pub fn encode(&self, text: &str) -> Result<Vec<u32>, TextWebError> {
        ids_of(&self.tokenizer, text).map_err(|e| TextWebError::Tokenizer(e.to_string()))
    }

    /// The ids as text; `skip_special` drops special tokens such as the end token, as GenAI's decode does.
    pub fn decode(&self, ids: &[u32], skip_special: bool) -> Result<String, TextWebError> {
        self.tokenizer
            .decode(
                ids,
                &DecodeOptions::default().with_skip_special_tokens(skip_special),
            )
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
            chat().prompt(messages, true, None).unwrap(),
            "<s> user hello world <s>"
        );
        assert_eq!(
            chat().chat_ids(messages, true, None).unwrap(),
            vec![0, 3, 1, 2, 0]
        );
        assert_eq!(
            chat().chat_ids(messages, false, None).unwrap(),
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
        assert_eq!(kind(chat().chat_ids("{}", true, None)), "Messages");
        assert_eq!(
            kind(chat().chat_ids("[{\"role\":\"user\"}]", true, None)),
            "Messages"
        );
        assert_eq!(kind(chat().chat_ids("not json", true, None)), "Messages");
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
            matches!(
                unknown.prompt("[]", true, None),
                Err(TextWebError::Template(_))
            ),
            "an unknown filter fails at render"
        );
        assert_eq!(
            TextWebError::Messages("x".into()).to_string(),
            "Messages: x"
        );
        let tools = |json: &str| {
            chat()
                .chat_ids("[]", true, Some(json.into()))
                .unwrap_err()
                .kind()
        };
        assert_eq!(tools("{}"), "Tools");
        assert_eq!(tools("[1]"), "Tools");
        assert_eq!(tools("not json"), "Tools");
    }

    // Qwen3's template in small: Python's string methods, and the tools as Python's json.dumps prints them.
    const TOOL_TEMPLATE: &str = "{% if tools %}{% for t in tools %}{{ t | tojson }}\n{% endfor %}{% endif %}\
        {% for m in messages %}{% if m.content.startswith('<r>') %}R{% endif %}{{ m.content.split('|')[-1].strip() }}{% endfor %}";

    #[test]
    fn tools_render_as_python_prints_them_and_python_string_methods_work() {
        let tok = ChatTokenizer::new(TOKENIZER.as_bytes(), TOOL_TEMPLATE).unwrap();
        let tools = r#"[{"type":"function","function":{"name":"f","parameters":{"z":1,"a":[true,null,"<&>"]}}}]"#;
        let messages = r#"[{"role":"user","content":"<r> x | hello "}]"#;
        assert_eq!(
            tok.prompt(messages, true, Some(tools.into())).unwrap(),
            r#"{"type": "function", "function": {"name": "f", "parameters": {"z": 1, "a": [true, null, "<&>"]}}}"#
                .to_owned()
                + "\nRhello",
            "Python's spacing, the given key order, no HTML escapes"
        );
        assert_eq!(
            tok.prompt(messages, true, None).unwrap(),
            "Rhello",
            "no tools, no tool block"
        );
    }
}
