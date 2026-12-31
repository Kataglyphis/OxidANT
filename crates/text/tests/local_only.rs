//! Private text and the proxy of the environment. Alone in its program, because the variable counts for all of it.

mod common;

use common::{chat_stream, FakeServer};
use kataglyphis_text::endpoint::Endpoint;
use kataglyphis_text::{CancelToken, ChatMessage, GenerationOptions, TextBackend, TextError};

fn ask(base_url: &str, local_only: bool) -> Result<String, TextError> {
    let mut endpoint = Endpoint::new(base_url);
    endpoint.model = Some("tiny".into());
    endpoint.local_only = local_only;
    let messages = [ChatMessage::user("geheim")];
    let options = GenerationOptions::default();
    endpoint
        .generate(&messages, &options, &CancelToken::default(), &mut |_| {})
        .map(|result| result.text)
}

#[test]
fn a_proxy_in_the_environment_is_ignored() {
    let answers =
        |text: &str| FakeServer::answer(200, "text/event-stream", chat_stream(&[text], "stop", 1));
    let proxy = answers("from the proxy");
    for name in ["NO_PROXY", "no_proxy"] {
        std::env::remove_var(name);
    }
    for name in ["HTTP_PROXY", "http_proxy", "ALL_PROXY", "all_proxy"] {
        std::env::set_var(name, &proxy.base_url);
    }
    let model = answers("from the model");
    assert_eq!(ask(&model.base_url, true), Ok("from the model".into()));
    assert!(model.request().contains("geheim"));
    // Without the switch the proxy gets the text and answers, else this test would pass where no proxy is ever read.
    let other = answers("from the model");
    assert_eq!(ask(&other.base_url, false), Ok("from the proxy".into()));
    let forwarded = proxy.request();
    assert!(forwarded.starts_with(&format!("POST {}/", other.base_url)));
    assert!(forwarded.contains("geheim"));
}
