//! The only kind of model a question about files goes to: one on this computer.

use std::net::IpAddr;
use std::time::{Duration, Instant};

use kataglyphis_text::endpoint::Endpoint;
use kataglyphis_text::genai::GenaiGenerator;
use kataglyphis_text::{
    CancelToken, ChatMessage, GenerationOptions, GenerationResult, TextBackend, TextError,
};

use serde_json::json;

use crate::meaning::MeaningModel;
use crate::patience::unless;
use crate::KnowledgeError;

/// What a model for meaning asks for, by its name up to the colon.
struct Habits {
    name: &'static str,
    /// The words its documentation wants before a question and before a passage.
    question: &'static str,
    passage: &'static str,
    /// A stretch less near than this to the question is about something else. Each model has its own scale.
    near_enough: f32,
}

const fn habits(
    name: &'static str,
    question: &'static str,
    passage: &'static str,
    near_enough: f32,
) -> Habits {
    Habits {
        name,
        question,
        passage,
        near_enough,
    }
}

/// Measured are `bge-m3`, `embeddinggemma-2` and `qwen3-embedding`; the others keep the value for a model nobody knows.
const KNOWN: [Habits; 7] = [
    habits("bge-m3", "", "", 0.48),
    habits(
        "embeddinggemma-2",
        "task: search result | query: ",
        "title: none | text: ",
        0.69,
    ),
    habits(
        "embeddinggemma",
        "task: search result | query: ",
        "title: none | text: ",
        NEAR_ENOUGH,
    ),
    habits(
        "mxbai-embed-large",
        "Represent this sentence for searching relevant passages: ",
        "",
        NEAR_ENOUGH,
    ),
    habits(
        "nomic-embed-text",
        "search_query: ",
        "search_document: ",
        NEAR_ENOUGH,
    ),
    habits(
        "qwen3-embedding",
        "Instruct: Given a web search query, retrieve relevant passages that answer the query\nQuery:",
        "",
        0.35,
    ),
    habits("snowflake-arctic-embed2", "query: ", "", NEAR_ENOUGH),
];
const UNKNOWN: Habits = habits("", "", "", NEAR_ENOUGH);
const NEAR_ENOUGH: f32 = 0.5;
/// A stretch fits into an excerpt, so the one that is near is shown whole.
const STRETCH_CHARS: usize = 1_200;
const _: () = assert!(STRETCH_CHARS <= crate::query::EXCERPT_CHARS);

/// Asks a server for an answer without thinking first: Ollama and vLLM read the first key, llama-server the second.
fn answers_at_once(endpoint: &mut Endpoint) {
    let extra = &mut endpoint.request_extra;
    let keys = [
        ("reasoning_effort", json!("none")),
        ("chat_template_kwargs", json!({ "enable_thinking": false })),
    ];
    for (key, value) in keys {
        extra.entry(key).or_insert(value);
    }
}

/// A model that was checked when it was named: there is no way to ask about files without one.
pub struct LocalModel<'a>(Model<'a>);

enum Model<'a> {
    Server(Box<Endpoint>),
    InProcess(&'a mut GenaiGenerator),
}

impl<'a> LocalModel<'a> {
    /// A server on this computer. A private network is not enough: a rented machine in the VPN has such an address too.
    pub fn server(mut endpoint: Endpoint) -> Result<Self, KnowledgeError> {
        answers_at_once(&mut endpoint);
        Ok(Self(Model::Server(Box::new(on_this_computer(endpoint)?))))
    }

    /// The model this program runs itself.
    pub fn in_process(model: &'a mut GenaiGenerator) -> Self {
        Self(Model::InProcess(model))
    }

    /// The name a server knows it by.
    pub fn name(&self) -> Option<&str> {
        match &self.0 {
            Model::Server(endpoint) => endpoint.model.as_deref(),
            Model::InProcess(_) => None,
        }
    }

    /// Refuses a server that would hand the question on; only the model's name is sent to find out.
    pub fn check(&self) -> Result<(), KnowledgeError> {
        match &self.0 {
            Model::Server(endpoint) => stays_here(endpoint),
            Model::InProcess(_) => Ok(()),
        }
    }

    /// [`Self::check`], but `false` as soon as `cancel` says that nobody waits, and an error at `until`: a server that is
    /// busy with somebody else may keep a request for minutes, and a request cannot be interrupted.
    pub(crate) fn check_until(
        &self,
        cancel: &CancelToken,
        until: Instant,
    ) -> Result<bool, KnowledgeError> {
        let Model::Server(endpoint) = &self.0 else {
            return Ok(!cancel.is_cancelled());
        };
        let endpoint = endpoint.clone();
        let is_over = || cancel.is_cancelled() || Instant::now() >= until;
        let checked = unless(is_over, move || stays_here(&endpoint))?;
        match checked.transpose()? {
            None if !cancel.is_cancelled() => {
                let why = "the server does not say whether it runs the model itself".into();
                Err(TextError::EndpointTimedOut(why).into())
            }
            _ => Ok(!cancel.is_cancelled()),
        }
    }

    pub(crate) fn generate(
        &mut self,
        messages: &[ChatMessage],
        max_new_tokens: u32,
        until: Option<Instant>,
        cancel: &CancelToken,
        on_text: &mut dyn FnMut(&str),
    ) -> Result<GenerationResult, TextError> {
        let left = until.map(|until| until.saturating_duration_since(Instant::now()));
        let options = GenerationOptions {
            max_new_tokens,
            max_millis: left.and_then(|left| u64::try_from(left.as_millis()).ok()),
            enable_thinking: Some(false),
            ..GenerationOptions::default()
        };
        match &mut self.0 {
            Model::InProcess(model) => model.generate(messages, &options, cancel, on_text),
            Model::Server(endpoint) => {
                // The endpoint names top_k only above temperature 0, and 1 is what makes an answer repeatable.
                let options = GenerationOptions {
                    temperature: 0.01,
                    top_k: 1,
                    ..options
                };
                endpoint.generate(messages, &options, cancel, on_text)
            }
        }
    }
}

/// A model that turns text into points, on this computer like the one that answers: it reads every file.
#[derive(Clone)]
pub struct LocalEmbedder(Endpoint);

impl LocalEmbedder {
    pub fn server(endpoint: Endpoint) -> Result<Self, KnowledgeError> {
        Ok(Self(on_this_computer(endpoint)?))
    }

    /// The same model, given up when one request takes longer than `limit`.
    pub(crate) fn within(&self, limit: Duration) -> Self {
        let mut endpoint = self.0.clone();
        endpoint.timeout = limit.min(endpoint.timeout);
        Self(endpoint)
    }

    /// Its name as the index keeps it.
    pub(crate) fn name(&self) -> &str {
        let name = self.0.model.as_deref().unwrap_or_default();
        // Ollama reads a name without a tag this way.
        name.strip_suffix(":latest").unwrap_or(name)
    }

    /// The model as it is now. Refuses one that hands texts on, so ask for it before the first text.
    pub(crate) fn model(&self) -> Result<MeaningModel, KnowledgeError> {
        stays_here(&self.0)?;
        let name = self.name();
        let family = name.split(':').next().unwrap_or_default();
        let known = KNOWN.iter().find(|known| known.name == family);
        let habits = known.unwrap_or(&UNKNOWN);
        Ok(MeaningModel {
            name: name.into(),
            digest: self.0.digest()?.unwrap_or_default(),
            question_prefix: habits.question.into(),
            passage_prefix: habits.passage.into(),
            near_enough: habits.near_enough,
            stretch: STRETCH_CHARS,
        })
    }

    pub(crate) fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, TextError> {
        self.0.embed(texts)
    }
}

fn on_this_computer(mut endpoint: Endpoint) -> Result<Endpoint, KnowledgeError> {
    if !is_this_computer(&endpoint.base_url) {
        return Err(KnowledgeError::NotThisComputer(endpoint.base_url));
    }
    endpoint.local_only = true;
    Ok(endpoint)
}

fn stays_here(endpoint: &Endpoint) -> Result<(), KnowledgeError> {
    match endpoint.passes_on_to()? {
        Some(host) => Err(KnowledgeError::NotThisComputer(host)),
        None => Ok(()),
    }
}

/// Whether a URL names this computer by its loopback address, however the rest of it is dressed up.
fn is_this_computer(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("http://").or(url.strip_prefix("https://")) else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    // "127.0.0.1@elsewhere" names a user, and a backslash is a slash to some readers.
    if authority.contains(['@', '\\', '%']) {
        return false;
    }
    let host = match authority.strip_prefix('[') {
        Some(rest) => match rest.split_once(']') {
            Some((host, port)) if port.is_empty() || port.starts_with(':') => host,
            _ => return false,
        },
        None => authority.split(':').next().unwrap_or_default(),
    };
    host.eq_ignore_ascii_case("localhost")
        || host.parse::<IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_loopback_address_is_this_computer() {
        for url in [
            "http://127.0.0.1:18181",
            "http://127.8.9.1",
            "http://localhost:11434/base",
            "https://LOCALHOST",
            "http://[::1]:8080",
        ] {
            assert!(is_this_computer(url), "{url}");
        }
        for url in [
            "http://192.168.1.5:11434",
            "http://10.8.0.1",
            "http://0.0.0.0:11434",
            "https://api.example",
            "http://127.0.0.1@api.example",
            "http://127.0.0.1:80@api.example/",
            "http://localhost.api.example",
            "http://127.0.0.1.api.example",
            "http://api.example/127.0.0.1",
            "http://api.example#@127.0.0.1",
            "http://api.example\\@127.0.0.1",
            "http://[::1]api.example",
            "http://2130706433",
            "ftp://127.0.0.1",
            "127.0.0.1:8080",
            "",
        ] {
            assert!(!is_this_computer(url), "{url}");
        }
    }
}
