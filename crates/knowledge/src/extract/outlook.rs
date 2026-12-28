//! Outlook's saved mails: every property is a stream of its own, named by its number and its type.

use std::collections::HashMap;

use encoding_rs::{Encoding, UTF_16LE};
use mail_parser::DateTime;

use super::letters::CodePage;
use super::mail::{self, person, Letter};
use super::ole::{u16_at, u32_at, u64_at, Ole};
use super::{plain, rtf, Found, Refusal, MAX_TEXT_BYTES};

// The numbers of the properties, by their names in Microsoft's description of the format.
const SUBJECT: u16 = 0x0037;
const CLIENT_SUBMIT_TIME: u16 = 0x0039;
const DELIVERY_TIME: u16 = 0x0e06;
const SENDER_NAME: u16 = 0x0c1a;
const SENDER_ADDRESS: u16 = 0x0c1f;
const SENDER_SMTP: u16 = 0x5d01;
const RECIPIENT_TYPE: u16 = 0x0c15;
const BODY: u16 = 0x1000;
const BODY_RTF: u16 = 0x1009;
const BODY_HTML: u16 = 0x1013;
const DISPLAY_NAME: u16 = 0x3001;
const EMAIL_ADDRESS: u16 = 0x3003;
const SMTP_ADDRESS: u16 = 0x39fe;
const ATTACH_SHORT_NAME: u16 = 0x3704;
const ATTACH_LONG_NAME: u16 = 0x3707;
const INTERNET_CODE_PAGE: u16 = 0x3fde;
const MESSAGE_CODE_PAGE: u16 = 0x3ffd;
/// Recipients of a copy, open or hidden from the others.
const COPIES: [u64; 2] = [2, 3];
/// Outlook counts tenths of microseconds from 1601.
const TICKS: u64 = 10_000_000;
const SECONDS_TO_1970: i64 = 11_644_473_600;

struct Mail {
    file: Ole,
    /// The code page of 8-bit text; `None` leaves it to a guess.
    page: Option<u16>,
}

impl Mail {
    fn stream(
        &mut self,
        folder: &str,
        property: u16,
        kind: &str,
    ) -> Result<Option<Vec<u8>>, Refusal> {
        self.file
            .stream(&format!("{folder}/__substg1.0_{property:04X}{kind}"))
    }

    /// A text property, empty where the mail has none.
    fn text(&mut self, folder: &str, property: u16) -> Result<String, Refusal> {
        let text = if let Some(units) = self.stream(folder, property, "001F")? {
            UTF_16LE.decode_without_bom_handling(&units).0.into_owned()
        } else {
            let bytes = self.stream(folder, property, "001E")?.unwrap_or_default();
            decode(&bytes, self.page)
        };
        Ok(text.trim_end_matches('\0').to_string())
    }

    /// The first of these text properties that says something.
    fn first(&mut self, folder: &str, properties: &[u16]) -> Result<String, Refusal> {
        for property in properties {
            let text = self.text(folder, *property)?;
            if !text.trim().is_empty() {
                return Ok(text);
            }
        }
        Ok(String::new())
    }

    /// The properties short enough to stand in a list; `head` is the length of what comes before it.
    fn numbers(&mut self, folder: &str, head: usize) -> Result<HashMap<u16, u64>, Refusal> {
        let list = self
            .file
            .stream(&format!("{folder}/__properties_version1.0"))?
            .unwrap_or_default();
        let (rows, _) = list.get(head..).unwrap_or_default().as_chunks::<16>();
        Ok(rows
            .iter()
            .filter_map(|row| Some((u16_at(row, 2)?, u64_at(row, 8)?)))
            .collect())
    }

    /// The plain text, else the web page, else the rich text: the mail holds the same body in one to three of them.
    fn body(&mut self, page: Option<u16>) -> Result<String, Refusal> {
        let plain = self.text("", BODY)?;
        if !plain.trim().is_empty() {
            return Ok(plain);
        }
        let html = match self.stream("", BODY_HTML, "0102")? {
            Some(bytes) => decode(&bytes, page),
            None => self.text("", BODY_HTML)?,
        };
        if !html.trim().is_empty() {
            return Ok(mail::text_of_html(&html));
        }
        let Some(packed) = self.stream("", BODY_RTF, "0102")? else {
            return Ok(String::new());
        };
        let pages = rtf::read(&unpack(&packed))?.pages;
        Ok(pages.into_iter().map(|page| page.text).collect())
    }
}

fn decode(bytes: &[u8], page: Option<u16>) -> String {
    // A Unicode mail names Unicode here, though its 8-bit text is not; a byte order mark knows better than both.
    let known = match Encoding::for_bom(bytes) {
        Some(_) => None,
        None => page.and_then(CodePage::of).map(|page| page.decode(bytes)),
    };
    match known {
        Some((text, false)) => text,
        // The page a mail names is not always the one it was written in.
        _ => plain::decode(bytes).unwrap_or_default(),
    }
}

pub fn read(bytes: Vec<u8>) -> Result<Found, Refusal> {
    let mut mail = Mail {
        file: Ole::open(bytes)?,
        page: None,
    };
    let numbers = mail.numbers("", 32)?;
    if numbers.is_empty() {
        return Err(Refusal::broken("not a mail of Outlook"));
    }
    let page = |property| {
        let number = numbers.get(&property)?;
        // Its value takes four of the eight bytes.
        u16::try_from(*number & 0xffff_ffff).ok()
    };
    mail.page = page(MESSAGE_CODE_PAGE).or(page(INTERNET_CODE_PAGE));
    let sent = numbers
        .get(&CLIENT_SUBMIT_TIME)
        .or(numbers.get(&DELIVERY_TIME));
    let mut letter = Letter {
        subject: mail.text("", SUBJECT)?,
        from: sender(&mut mail)?,
        date: sent.map(|ticks| {
            let seconds = i64::try_from(ticks / TICKS).unwrap_or(0);
            DateTime::from_timestamp(seconds - SECONDS_TO_1970)
        }),
        ..Letter::default()
    };
    for folder in mail.file.folders("__recip_version1.0_") {
        let kind = mail.numbers(&folder, 8)?.remove(&RECIPIENT_TYPE);
        let name = mail.text(&folder, DISPLAY_NAME)?;
        let person = person(
            &name,
            &address(&mut mail, &folder, &[SMTP_ADDRESS, EMAIL_ADDRESS])?,
        );
        match kind.map(|kind| kind & 0xffff_ffff) {
            Some(kind) if COPIES.contains(&kind) => letter.cc.push(person),
            _ => letter.to.push(person),
        }
    }
    for folder in mail.file.folders("__attach_version1.0_") {
        let names = [ATTACH_LONG_NAME, ATTACH_SHORT_NAME, DISPLAY_NAME];
        letter.attachments.push(mail.first(&folder, &names)?);
    }
    letter.body = mail.body(page(INTERNET_CODE_PAGE))?;
    let mut found = Found::default();
    found.add(None, letter.text());
    Ok(found)
}

fn sender(mail: &mut Mail) -> Result<String, Refusal> {
    let name = mail.text("", SENDER_NAME)?;
    let address = address(mail, "", &[SENDER_SMTP, SENDER_ADDRESS])?;
    Ok(person(&name, &address))
}

/// Inside a company Outlook keeps a path in the directory instead of an address, which tells a reader nothing.
fn address(mail: &mut Mail, folder: &str, properties: &[u16]) -> Result<String, Refusal> {
    let address = mail.first(folder, properties)?;
    Ok(if address.contains('@') {
        address
    } else {
        String::new()
    })
}

/// The words every packed text may refer back to before it has any of its own.
const DICTIONARY: &[u8] = b"{\\rtf1\\ansi\\mac\\deff0\\deftab720{\\fonttbl;}{\\f0\\fnil \\froman \\fswiss \\fmodern \
\\fscript \\fdecor MS Sans SerifSymbolArialTimes New RomanCourier{\\colortbl\\red0\\green0\\blue0\r\n\\par \
\\pard\\plain\\f0\\fs20\\b\\i\\u\\tab\\tx";
const WINDOW: usize = 4096;

/// Outlook's packing of rich text: letters, and references to what stood up to 4096 bytes before.
fn unpack(packed: &[u8]) -> Vec<u8> {
    let Some(data) = packed.get(16..) else {
        return Vec::new();
    };
    if u32_at(packed, 8) == Some(u32::from_le_bytes(*b"MELA")) {
        return data.to_vec();
    }
    let (mut out, mut data) = (DICTIONARY.to_vec(), data.iter().copied());
    'all: while let Some(kinds) = data.next() {
        for bit in 0..8 {
            let Some(byte) = data.next() else { break 'all };
            if kinds >> bit & 1 == 0 {
                out.push(byte);
                continue;
            }
            let Some(low) = data.next() else { break 'all };
            let reference = usize::from(u16::from_be_bytes([byte, low]));
            let back = (out.len() % WINDOW + WINDOW - (reference >> 4)) % WINDOW;
            // A reference to the place that comes next is the end.
            let Some(start) = out.len().checked_sub(back).filter(|_| back > 0) else {
                break 'all;
            };
            for place in start..start + (reference & 0xf) + 2 {
                out.push(out[place]);
            }
            if out.len() > MAX_TEXT_BYTES {
                break 'all;
            }
        }
    }
    out.split_off(DICTIONARY.len())
}
