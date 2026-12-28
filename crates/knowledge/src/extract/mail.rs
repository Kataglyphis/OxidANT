//! Mail files, and the text of a web page.

use mail_parser::decoders::html::html_to_text;
use mail_parser::MessageParser;

use super::{Found, Refusal};

pub fn text_of_html(html: &str) -> String {
    html_to_text(html)
}

/// Subject, people, date and the text; attachments by name, since their files are read where they are saved.
pub fn read(bytes: &[u8]) -> Result<Found, Refusal> {
    let message = MessageParser::new()
        .parse(bytes)
        .ok_or_else(|| Refusal::broken("not a mail"))?;
    let mut lines = Vec::new();
    let mut line = |label: &str, value: Option<String>| {
        if let Some(value) = value.filter(|value| !value.trim().is_empty()) {
            lines.push(format!("{label}: {value}"));
        }
    };
    let people = |list: Option<mail_parser::AddressList<'_>>| {
        list.map(|list| {
            list.mailboxes()
                .map(|one| {
                    let (name, address) = (one.name().unwrap_or(""), one.address().unwrap_or(""));
                    format!("{name} {address}").trim().to_string()
                })
                .collect::<Vec<_>>()
                .join(", ")
        })
    };
    line("Subject", message.subject().map(str::to_string));
    line("From", people(message.from()));
    line("To", people(message.to()));
    line("Date", message.date().map(|date| date.to_rfc3339()));
    let names: Vec<&str> = message
        .attachments()
        .filter_map(|part| part.attachment_name())
        .collect();
    line("Attachments", Some(names.join(", ")));
    let body: Vec<String> = message
        .text_bodies()
        .map(|text| text.into_owned())
        .collect();
    Ok(Found::whole(format!(
        "{}\n\n{}",
        lines.join("\n"),
        body.join("\n\n")
    )))
}
