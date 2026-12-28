//! Mail files, single and in boxes, and the text of a web page.

use mail_parser::decoders::html::html_to_text;
use mail_parser::{AddressList, DateTime, Message, MessageParser};

use super::{Found, Refusal};

pub fn text_of_html(html: &str) -> String {
    html_to_text(html)
}

/// A mail as a search needs it, whatever format it came in.
#[derive(Default)]
pub struct Letter {
    pub subject: String,
    pub from: String,
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub date: Option<DateTime>,
    /// By name only: their files are read where they are saved.
    pub attachments: Vec<String>,
    pub body: String,
}

impl Letter {
    pub fn text(self) -> String {
        let date = self.date.map(|date| date.to_rfc3339());
        let head = [
            ("Subject", self.subject),
            ("From", self.from),
            ("To", self.to.join(", ")),
            ("Cc", self.cc.join(", ")),
            ("Date", date.unwrap_or_default()),
            ("Attachments", self.attachments.join(", ")),
        ];
        let lines: Vec<String> = head
            .into_iter()
            .filter(|(_, value)| !value.trim().is_empty())
            .map(|(label, value)| format!("{label}: {value}"))
            .collect();
        format!("{}\n\n{}", lines.join("\n"), self.body)
    }
}

/// A person as "name address", either of which may be missing.
pub fn person(name: &str, address: &str) -> String {
    let address = if name == address { "" } else { address };
    format!("{name} {address}").trim().to_string()
}

fn people(list: Option<AddressList<'_>>) -> Vec<String> {
    let Some(list) = list else {
        return Vec::new();
    };
    list.mailboxes()
        .map(|one| person(one.name().unwrap_or(""), one.address().unwrap_or("")))
        .collect()
}

fn letter_of(message: &Message<'_>) -> Letter {
    let bodies: Vec<String> = message
        .text_bodies()
        .map(|text| text.into_owned())
        .collect();
    Letter {
        subject: message.subject().unwrap_or("").to_string(),
        from: people(message.from()).join(", "),
        to: people(message.to()),
        cc: people(message.cc()),
        date: message.date(),
        attachments: message
            .attachments()
            .filter_map(|part| part.attachment_name().map(str::to_string))
            .collect(),
        body: bodies.join("\n\n"),
    }
}

pub fn read(bytes: &[u8]) -> Result<Found, Refusal> {
    let message = MessageParser::new()
        .parse(bytes)
        .ok_or_else(|| Refusal::broken("not a mail"))?;
    Ok(Found::whole(letter_of(&message).text()))
}

/// Whether this line begins the next mail; many programs write a line like "From here on ..." into a mail as it is.
fn is_separator(line: &[u8], before: &[u8], after: &[u8]) -> bool {
    line.starts_with(b"From ")
        && (has_date(line) || (is_blank_at_end(before) && begins_with_head(after)))
}

/// "Tue Mar  5 10:00:00 2024" behind the sender, and perhaps a time zone in it.
fn has_date(line: &[u8]) -> bool {
    const DAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let line = String::from_utf8_lossy(line);
    let words: Vec<&str> = line.split_whitespace().collect();
    words.windows(4).any(|four| {
        DAYS.contains(&four[0])
            && MONTHS.contains(&four[1])
            && four[2].parse::<u8>().is_ok()
            && four[3].contains(':')
    })
}

fn is_blank_at_end(before: &[u8]) -> bool {
    before.is_empty() || before.ends_with(b"\n\n") || before.ends_with(b"\n\r\n")
}

/// Whether a mail's first line stands here. Any word may stand before a colon, so only names a mail begins with count.
fn begins_with_head(after: &[u8]) -> bool {
    const NAMES: [&str; 14] = [
        "bcc",
        "cc",
        "content-type",
        "date",
        "delivered-to",
        "from",
        "message-id",
        "mime-version",
        "received",
        "reply-to",
        "return-path",
        "status",
        "subject",
        "to",
    ];
    let line = after.split(|byte| *byte == b'\n').next().unwrap_or(after);
    let Some(end) = line.iter().position(|byte| *byte == b':') else {
        return false;
    };
    let name = String::from_utf8_lossy(&line[..end]).to_ascii_lowercase();
    NAMES.contains(&name.as_str()) || (name.starts_with("x-") && !name.contains(' '))
}

/// The mails of a box, without the lines between them. The library's own reader takes every "From " for such a line
/// and drops it.
fn mails_of(bytes: &[u8]) -> impl Iterator<Item = Vec<u8>> + '_ {
    let mut at = 0;
    std::iter::from_fn(move || {
        let (mut mail, mut is_first) = (Vec::new(), true);
        while at < bytes.len() {
            let rest = &bytes[at..];
            let end = rest.iter().position(|byte| *byte == b'\n');
            let (line, after) = rest.split_at(end.map_or(rest.len(), |end| end + 1));
            if !is_first && is_separator(line, &bytes[..at], after) {
                return Some(mail);
            }
            at += line.len();
            if std::mem::take(&mut is_first) {
                continue;
            }
            // Such a line got one more sign when it was written.
            let quotes = line.iter().take_while(|byte| **byte == b'>').count();
            let is_quoted = quotes > 0 && line[quotes..].starts_with(b"From ");
            mail.extend(&line[usize::from(is_quoted)..]);
        }
        (!is_first).then_some(mail)
    })
}

/// A box of mails, one page for each.
pub fn read_all(bytes: &[u8], page_done: &dyn Fn()) -> Result<Found, Refusal> {
    let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
    let bytes = bytes.trim_ascii_start();
    // Without its first line every other file would pass for an empty box.
    if !bytes.starts_with(b"From ") {
        return Err(Refusal::broken("not a box of mails"));
    }
    let (mut found, parser) = (Found::default(), MessageParser::new());
    for mail in mails_of(bytes) {
        // One damaged mail costs that mail, not the box.
        if let Some(message) = parser.parse(&mail) {
            if !found.add(None, letter_of(&message).text()) {
                break;
            }
        }
        page_done();
    }
    Ok(found)
}
