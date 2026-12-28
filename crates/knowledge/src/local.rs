//! The only kind of model a question about files goes to: one on this computer.

use std::net::IpAddr;

use kataglyphis_text::endpoint::Endpoint;
use kataglyphis_text::genai::GenaiGenerator;
use kataglyphis_text::{
    CancelToken, ChatMessage, GenerationOptions, GenerationResult, TextBackend, TextError,
};

use crate::KnowledgeError;

/// A model that was checked when it was named: there is no way to ask about files without one.
pub struct LocalModel<'a>(Model<'a>);

enum Model<'a> {
    Server(Box<Endpoint>),
    InProcess(&'a mut GenaiGenerator),
}

impl<'a> LocalModel<'a> {
    /// A server on this computer. A private network is not enough: a rented machine in the VPN has such an address too.
    pub fn server(mut endpoint: Endpoint) -> Result<Self, KnowledgeError> {
        if !is_this_computer(&endpoint.base_url) {
            return Err(KnowledgeError::NotThisComputer(endpoint.base_url));
        }
        endpoint.local_only = true;
        Ok(Self(Model::Server(Box::new(endpoint))))
    }

    /// The model this program runs itself.
    pub fn in_process(model: &'a mut GenaiGenerator) -> Self {
        Self(Model::InProcess(model))
    }

    /// Refuses a server that would hand the question on; only the model's name is sent to find out.
    pub(crate) fn check(&self) -> Result<(), KnowledgeError> {
        let Model::Server(endpoint) = &self.0 else {
            return Ok(());
        };
        match endpoint.passes_on_to()? {
            Some(host) => Err(KnowledgeError::NotThisComputer(host)),
            None => Ok(()),
        }
    }

    pub(crate) fn generate(
        &mut self,
        messages: &[ChatMessage],
        max_new_tokens: u32,
        cancel: &CancelToken,
        on_text: &mut dyn FnMut(&str),
    ) -> Result<GenerationResult, TextError> {
        let options = GenerationOptions {
            max_new_tokens,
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
