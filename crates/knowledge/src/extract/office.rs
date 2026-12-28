//! Word and PowerPoint: ZIP archives of XML, whose text elements share their local names.

use std::collections::HashMap;
use std::io::{Cursor, Read};

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use zip::ZipArchive;

use super::{plain, Found, Refusal, MAX_PART_BYTES};
use crate::store::Page;

/// All parts of one archive together: parts may lie over each other, so a small file can hold thousands of large ones.
const MAX_UNPACKED_BYTES: u64 = 1 << 30;
/// The old container; an office file with a password is wrapped in one.
const OLE_MARK: [u8; 8] = [0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1];

pub fn is_locked(bytes: &[u8]) -> bool {
    bytes.starts_with(&OLE_MARK)
}

pub struct Parts<'a> {
    archive: ZipArchive<Cursor<&'a [u8]>>,
    /// What may still be unpacked.
    pub left: u64,
}

impl Parts<'_> {
    pub fn names(&self) -> Result<Vec<String>, Refusal> {
        let names = self.archive.file_names();
        names
            .map(|name| name.map(String::from).map_err(Refusal::broken))
            .collect()
    }
}

pub fn open(bytes: &[u8]) -> Result<Parts<'_>, Refusal> {
    if is_locked(bytes) {
        return Err(Refusal::Locked);
    }
    Ok(Parts {
        archive: ZipArchive::new(Cursor::new(bytes)).map_err(Refusal::broken)?,
        left: MAX_UNPACKED_BYTES,
    })
}

/// One part as text, `None` when the archive has none of that name.
pub fn part(parts: &mut Parts<'_>, name: &str) -> Result<Option<String>, Refusal> {
    raw(parts, name)?.map(|raw| plain::decode(&raw)).transpose()
}

pub fn raw(parts: &mut Parts<'_>, name: &str) -> Result<Option<Vec<u8>>, Refusal> {
    let Some(index) = parts.archive.index_for_name(name) else {
        return Ok(None);
    };
    let (mut raw, limit) = (Vec::new(), MAX_PART_BYTES.min(parts.left));
    // The size an archive states can lie, so the reading itself is bounded.
    parts
        .archive
        .by_index(index)
        .map_err(Refusal::broken)?
        .take(limit + 1)
        .read_to_end(&mut raw)
        .map_err(Refusal::broken)?;
    if raw.len() as u64 > limit {
        return Err(Refusal::broken(format!(
            "{name} unpacks to more than {limit} bytes"
        )));
    }
    parts.left -= raw.len() as u64;
    Ok(Some(raw))
}

/// The text of one part: runs joined, a paragraph or a table row per line, cells apart by a tab.
fn text_of(xml: &str) -> Result<String, Refusal> {
    let mut reader = Reader::from_str(xml);
    let mut out = String::new();
    let (mut in_text, mut runs, mut cells, mut skipped) = (false, 0_u32, 0_u32, 0_u32);
    loop {
        let event = reader.read_event().map_err(Refusal::broken)?;
        match &event {
            Event::Eof => return Ok(out),
            Event::Start(e) if skipped > 0 || is_repeat(e) => skipped += 1,
            Event::End(_) if skipped > 0 => skipped -= 1,
            _ if skipped > 0 => {}
            Event::Start(e) => match e.local_name().as_ref() {
                "t" => in_text = true,
                "r" => runs += 1,
                "tc" => cells += 1,
                "br" | "cr" => out.push('\n'),
                _ => {}
            },
            Event::Empty(e) => match e.local_name().as_ref() {
                // Outside a run it is a tab stop, a mark on the ruler.
                "tab" if runs > 0 => out.push('\t'),
                "br" | "cr" => out.push('\n'),
                "noBreakHyphen" => out.push('-'),
                _ => {}
            },
            Event::End(e) => match e.local_name().as_ref() {
                "t" => in_text = false,
                "r" => runs = runs.saturating_sub(1),
                "p" => out.push(if cells > 0 { ' ' } else { '\n' }),
                "tc" => {
                    cells = cells.saturating_sub(1);
                    out.push('\t');
                }
                "tr" => out.push('\n'),
                _ => {}
            },
            event if in_text => add_letters(&mut out, event),
            _ => {}
        }
    }
}

/// Adds the letters an event stands for, if it stands for any.
pub fn add_letters(out: &mut String, event: &Event<'_>) {
    match event {
        Event::Text(e) => out.push_str(&e.xml_content(XmlVersion::Implicit1_0)),
        Event::CData(e) => out.push_str(&e.xml_content(XmlVersion::Implicit1_0)),
        // The reader hands `&amp;` and `&#228;` over by themselves; dropping them would cut words.
        Event::GeneralRef(e) => match e.resolve_char_ref() {
            Ok(Some(c)) => out.push(c),
            _ => out.push_str(
                quick_xml::escape::resolve_predefined_entity(
                    &e.xml_content(XmlVersion::Implicit1_0),
                )
                .unwrap_or(""),
            ),
        },
        _ => {}
    }
}

/// A drawing for old programs, which repeats the text of the one before it.
fn is_repeat(e: &BytesStart<'_>) -> bool {
    e.local_name().as_ref() == "Fallback"
}

/// Heads, feet and notes stand in parts of their own beside the body.
fn is_side_text(name: &str) -> bool {
    name.strip_suffix(".xml")
        .and_then(|name| name.strip_prefix("word/"))
        .is_some_and(|name| {
            ["header", "footer", "footnotes", "endnotes"]
                .iter()
                .any(|kind| name.starts_with(kind))
        })
}

pub fn word(bytes: &[u8]) -> Result<Found, Refusal> {
    let mut parts = open(bytes)?;
    let body = part(&mut parts, "word/document.xml")?
        .ok_or_else(|| Refusal::broken("no word/document.xml"))?;
    let mut texts = vec![text_of(&body)?];
    let mut others: Vec<String> = parts
        .archive
        .file_names()
        .filter_map(|name| Some(name.ok()?.into_owned()))
        .filter(|name| is_side_text(name))
        .collect();
    others.sort();
    for name in others {
        let text = text_of(&part(&mut parts, &name)?.unwrap_or_default())?;
        // First page, even and odd pages often carry the same head.
        if !text.trim().is_empty() && !texts.contains(&text) {
            texts.push(text);
        }
    }
    Ok(Found::whole(texts.join("\n")))
}

/// The targets of a part's relations by their ids, as paths from the archive's root.
fn relations(parts: &mut Parts<'_>, of: &str) -> Result<HashMap<String, String>, Refusal> {
    let (folder, name) = of.rsplit_once('/').unwrap_or(("", of));
    let xml = part(parts, &format!("{folder}/_rels/{name}.rels"))?.unwrap_or_default();
    let mut found = HashMap::new();
    for_each(&xml, "Relationship", |e| {
        if let (Some(id), Some(target)) = (value(e, "Id"), value(e, "Target")) {
            found.insert(id, resolve(folder, &target));
        }
    })?;
    Ok(found)
}

pub fn resolve(folder: &str, target: &str) -> String {
    let mut path: Vec<&str> = match target.starts_with('/') || folder.is_empty() {
        true => Vec::new(),
        false => folder.split('/').collect(),
    };
    for step in target
        .split('/')
        .filter(|step| !step.is_empty() && *step != ".")
    {
        if step == ".." {
            path.pop();
        } else {
            path.push(step);
        }
    }
    path.join("/")
}

pub fn for_each(
    xml: &str,
    name: &str,
    mut seen: impl FnMut(&BytesStart<'_>),
) -> Result<(), Refusal> {
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event().map_err(Refusal::broken)? {
            Event::Eof => return Ok(()),
            Event::Start(e) | Event::Empty(e) if e.local_name().as_ref() == name => seen(&e),
            _ => {}
        }
    }
}

/// An attribute by its full name.
pub fn value(e: &BytesStart<'_>, name: &str) -> Option<String> {
    e.attributes()
        .flatten()
        .find(|a| a.key.as_ref() == name)
        .and_then(|a| {
            Some(
                a.normalized_value(XmlVersion::Implicit1_0)
                    .ok()?
                    .into_owned(),
            )
        })
}

/// Slides in the order they are shown, which is not the order of their file names, each with its notes.
pub fn slides(bytes: &[u8]) -> Result<Found, Refusal> {
    const SHOW: &str = "ppt/presentation.xml";
    let mut parts = open(bytes)?;
    let show = part(&mut parts, SHOW)?.ok_or_else(|| Refusal::broken(format!("no {SHOW}")))?;
    let targets = relations(&mut parts, SHOW)?;
    let mut order = Vec::new();
    for_each(&show, "sldId", |e| {
        order.extend(value(e, "r:id").and_then(|id| targets.get(&id).cloned()));
    })?;
    let mut found = Found {
        page_count: order.len(),
        ..Found::default()
    };
    for (index, slide) in order.iter().enumerate() {
        let mut text = text_of(&part(&mut parts, slide)?.unwrap_or_default())?;
        let notes = relations(&mut parts, slide)?
            .into_values()
            .find(|target| target.contains("/notesSlides/"));
        if let Some(notes) = notes {
            text.push('\n');
            text.push_str(&text_of(&part(&mut parts, &notes)?.unwrap_or_default())?);
        }
        found.pages.push(Page {
            number: u32::try_from(index + 1).ok(),
            text,
        });
    }
    Ok(found)
}
