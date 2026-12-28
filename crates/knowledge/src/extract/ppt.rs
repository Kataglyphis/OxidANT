//! PowerPoint 97 to 2003: records in records, and a chain of saves that says which of them still count.

use std::collections::HashMap;

use encoding_rs::{UTF_16LE, WINDOWS_1252};

use super::ole::{u16_at, u32_at, Ole};
use super::{Found, Refusal};

// The kinds of records, by their names in Microsoft's description of the format.
const DOCUMENT: u16 = 1000;
const SLIDE: u16 = 1006;
const NOTES: u16 = 1008;
const NOTES_ATOM: u16 = 1009;
const SLIDE_PERSIST_ATOM: u16 = 1011;
const HEADERS_FOOTERS: u16 = 4057;
const HEADERS_FOOTERS_ATOM: u16 = 4058;
const CSTRING: u16 = 4026;
const OUTLINE_TEXT_REF_ATOM: u16 = 3998;
const TEXT_HEADER_ATOM: u16 = 3999;
const TEXT_CHARS_ATOM: u16 = 4000;
const TEXT_BYTES_ATOM: u16 = 4008;
const SLIDE_LIST_WITH_TEXT: u16 = 4080;
const USER_EDIT_ATOM: u16 = 4085;
const PERSIST_DIRECTORY_ATOM: u16 = 6002;
/// Which list of a document names its slides, and which its notes; a third one names the templates.
const SLIDES: u16 = 0;
const NOTES_PAGES: u16 = 2;
/// The foot of all slides stands in the document under this number, the foot of one slide in it under none.
const ALL_SLIDES: u16 = 3;
const ONE_SLIDE: u16 = 0;
const FOOT: u16 = 2;
const SHOWS_FOOT: u16 = 0x20;
/// A file saved for PowerPoint 95 as well holds the newer format in this folder.
const TWIN: &str = "PP97_DUALSTORAGE";
/// What the stream "Current User" says of a file with a password.
const ENCRYPTED: u32 = 0xf3d1_c4df;
/// The last save is longer than this only when it names a key.
const EDIT_WITHOUT_KEY: usize = 28;

struct Record<'a> {
    instance: u16,
    kind: u16,
    body: &'a [u8],
}

impl Record<'_> {
    fn text(&self) -> Option<String> {
        let encoding = match self.kind {
            TEXT_CHARS_ATOM | CSTRING => UTF_16LE,
            TEXT_BYTES_ATOM => WINDOWS_1252,
            _ => return None,
        };
        let text = encoding.decode_without_bom_handling(self.body).0;
        Some(text.replace('\r', "\n"))
    }
}

/// The records one after another; `deep` also those inside them, without a call for each level.
struct Records<'a> {
    bytes: &'a [u8],
    deep: bool,
}

impl<'a> Iterator for Records<'a> {
    type Item = Record<'a>;

    fn next(&mut self) -> Option<Record<'a>> {
        let (head, kind) = (u16_at(self.bytes, 0)?, u16_at(self.bytes, 2)?);
        let length = u32_at(self.bytes, 4)? as usize;
        let rest = &self.bytes[8..];
        let (body, after) = rest.split_at(length.min(rest.len()));
        let is_container = head & 0xf == 0xf;
        self.bytes = if self.deep && is_container {
            rest
        } else {
            after
        };
        Some(Record {
            instance: head >> 4,
            kind,
            body,
        })
    }
}

/// The records right inside `bytes`.
fn records(bytes: &[u8]) -> Records<'_> {
    Records { bytes, deep: false }
}

struct Show<'a> {
    stream: &'a [u8],
    /// Where each part stands in the stream, by its number.
    places: HashMap<u32, u32>,
    /// The number of the part that names all others.
    document: u32,
    /// The parts of an honest file do not lie over each other, so together they are no longer than the stream.
    left: usize,
}

impl<'a> Show<'a> {
    fn open(stream: &'a [u8], newest: u32) -> Result<Self, Refusal> {
        let mut show = Self {
            stream,
            places: HashMap::new(),
            document: 0,
            left: stream.len(),
        };
        let mut edit = Some(newest);
        while let Some(at) = edit {
            edit = show.take_edit(at, at == newest)?;
        }
        Ok(show)
    }

    /// Takes one save in and returns the one before it; what a later save placed stays.
    fn take_edit(&mut self, at: u32, is_newest: bool) -> Result<Option<u32>, Refusal> {
        let damaged = || Refusal::broken("its list of saves is damaged");
        let edit = self.record(at, USER_EDIT_ATOM).ok_or_else(damaged)?;
        if edit.len() > EDIT_WITHOUT_KEY {
            return Err(Refusal::Locked);
        }
        let number = |place| u32_at(edit, place).ok_or_else(damaged);
        let (earlier, list) = (number(8)?, number(12)?);
        if is_newest {
            self.document = number(16)?;
        }
        let list = self
            .record(list, PERSIST_DIRECTORY_ATOM)
            .ok_or_else(damaged)?;
        let mut numbers = (0..list.len() / 4).filter_map(|i| u32_at(list, i * 4));
        while let Some(run) = numbers.next() {
            // The first number of the run in 20 bits, and its length in 12.
            for (place, part) in numbers
                .by_ref()
                .take((run >> 20) as usize)
                .zip(run & 0xf_ffff..)
            {
                self.places.entry(part).or_insert(place);
            }
        }
        // A save is added behind the ones before it; a chain that turns back is a circle.
        Ok((earlier > 0 && earlier < at).then_some(earlier))
    }

    fn record(&mut self, at: u32, kind: u16) -> Option<&'a [u8]> {
        let record = records(self.stream.get(at as usize..)?).next()?;
        self.left = self.left.checked_sub(record.body.len())?;
        (record.kind == kind).then_some(record.body)
    }

    fn part(&mut self, number: u32, kind: u16) -> Option<&'a [u8]> {
        let at = *self.places.get(&number)?;
        self.record(at, kind)
    }
}

/// One entry of a document's list.
struct Listed {
    part: u32,
    id: u32,
    /// The texts the outline shows; the slide only points at them.
    outline: Vec<String>,
}

fn list_of(document: &[u8], which: u16) -> Vec<Listed> {
    let mut listed: Vec<Listed> = Vec::new();
    let lists = records(document)
        .filter(|record| record.kind == SLIDE_LIST_WITH_TEXT && record.instance == which);
    for record in lists.flat_map(|list| records(list.body)) {
        if record.kind == SLIDE_PERSIST_ATOM {
            listed.push(Listed {
                part: u32_at(record.body, 0).unwrap_or(0),
                id: u32_at(record.body, 12).unwrap_or(0),
                outline: Vec::new(),
            });
        } else if let Some(Listed { outline, .. }) = listed.last_mut() {
            if record.kind == TEXT_HEADER_ATOM {
                outline.push(String::new());
            } else if let (Some(place), Some(text)) = (outline.last_mut(), record.text()) {
                place.push_str(&text);
            }
        }
    }
    listed
}

/// The foot that a slide, or the document for `ALL_SLIDES`, shows on paper.
fn foot_of(container: &[u8], which: u16) -> Option<String> {
    let line = records(container)
        .find(|record| record.kind == HEADERS_FOOTERS && record.instance == which)?;
    let shows = records(line.body).find(|record| record.kind == HEADERS_FOOTERS_ATOM)?;
    if u16_at(shows.body, 2)? & SHOWS_FOOT == 0 {
        return None;
    }
    records(line.body)
        .find(|record| record.kind == CSTRING && record.instance == FOOT)?
        .text()
}

/// The texts of one slide's boxes, a line each, and those only the outline has.
fn text_of(slide: &[u8], mut outline: Vec<String>) -> String {
    let deep = Records {
        bytes: slide,
        deep: true,
    };
    let mut lines: Vec<String> = deep
        .filter_map(|record| match record.kind {
            OUTLINE_TEXT_REF_ATOM => {
                let index = u32_at(record.body, 0)? as usize;
                // Taken, not copied: a text stands on its slide once.
                outline.get_mut(index).map(std::mem::take)
            }
            // The names of things, not their texts.
            CSTRING => None,
            _ => record.text(),
        })
        .collect();
    lines.extend(outline);
    lines.extend(foot_of(slide, ONE_SLIDE));
    // The place where the number of the slide will stand.
    lines.retain(|line| !line.is_empty() && line != "*");
    lines.join("\n")
}

/// Slides in the order they are shown, each with its notes.
pub fn read(bytes: Vec<u8>, page_done: &dyn Fn()) -> Result<Found, Refusal> {
    let mut file = Ole::open(bytes)?;
    let folder = file.folders(TWIN).pop().unwrap_or_default();
    let user = file.stream(&format!("{folder}/Current User"))?;
    let user = user.unwrap_or_default();
    if u32_at(&user, 12) == Some(ENCRYPTED) {
        return Err(Refusal::Locked);
    }
    let stream = file.main_stream(&format!("{folder}/PowerPoint Document"))?;
    let newest = u32_at(&user, 16).ok_or_else(|| Refusal::broken("no Current User"))?;
    let mut show = Show::open(&stream, newest)?;
    let document = show
        .part(show.document, DOCUMENT)
        .ok_or_else(|| Refusal::broken("no document"))?;
    let mut notes = HashMap::new();
    for Listed { part, .. } in list_of(document, NOTES_PAGES) {
        let Some(page) = show.part(part, NOTES) else {
            continue;
        };
        let atom = records(page).find(|record| record.kind == NOTES_ATOM);
        if let Some(slide) = atom.and_then(|atom| u32_at(atom.body, 0)) {
            notes.insert(slide, text_of(page, Vec::new()));
        }
    }
    let slides = list_of(document, SLIDES);
    let mut found = Found {
        page_count: slides.len(),
        ..Found::default()
    };
    // Once: it is the same on every slide.
    let mut foot = foot_of(document, ALL_SLIDES);
    for (index, Listed { part, id, outline }) in slides.into_iter().enumerate() {
        let mut text = text_of(show.part(part, SLIDE).unwrap_or_default(), outline);
        for more in foot.take().into_iter().chain(notes.remove(&id)) {
            text.push('\n');
            text.push_str(&more);
        }
        if !found.add(u32::try_from(index + 1).ok(), text) {
            break;
        }
        page_done();
    }
    Ok(found)
}
