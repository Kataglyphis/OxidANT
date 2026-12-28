//! LibreOffice's texts and presentations: one part of XML with the whole body, its text right inside the paragraphs.

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;

use super::office::{add_letters, for_each, open, part, Parts};
use super::{Found, Refusal};

/// No one shows more; an empty one costs a hostile file twelve bytes, and packed next to none.
const MAX_SLIDES: usize = 100_000;

/// A paragraph's text beside what stands elsewhere on paper.
#[derive(Default)]
struct Page {
    body: String,
    /// Footnotes stand in the middle of the sentence they belong to.
    notes: String,
}

impl Page {
    fn whole(self) -> String {
        format!("{}\n{}", self.body, self.notes)
    }
}

/// Deleted words, comments, the numbers of footnotes and the descriptions of pictures.
fn is_unseen(e: &BytesStart<'_>) -> bool {
    matches!(
        e.name().as_ref(),
        "text:tracked-changes"
            | "office:annotation"
            | "text:note-citation"
            | "svg:title"
            | "svg:desc"
    )
}

/// The text before the first slide, then one text per slide; a letter has no slides.
fn pages_of(xml: &str) -> Result<Vec<String>, Refusal> {
    let mut reader = Reader::from_str(xml);
    let (mut pages, mut page) = (Vec::new(), Page::default());
    let (mut paragraphs, mut cells, mut notes, mut skipped) = (0_u32, 0_u32, 0_u32, 0_u32);
    loop {
        if pages.len() > MAX_SLIDES {
            return Err(Refusal::broken("more slides than anyone shows"));
        }
        let event = reader.read_event().map_err(Refusal::broken)?;
        let out = match notes {
            0 => &mut page.body,
            _ => &mut page.notes,
        };
        match &event {
            Event::Eof => {
                pages.push(page.whole());
                return Ok(pages);
            }
            Event::Start(e) if skipped > 0 || is_unseen(e) => skipped += 1,
            Event::End(_) if skipped > 0 => skipped -= 1,
            _ if skipped > 0 => {}
            Event::Start(e) | Event::Empty(e) => {
                let opens = u32::from(matches!(event, Event::Start(_)));
                match e.name().as_ref() {
                    "text:p" | "text:h" => {
                        // A text box stands inside the paragraph it is tied to.
                        if paragraphs > 0 {
                            out.push('\n');
                        }
                        paragraphs += opens;
                    }
                    "table:table-cell" => cells += opens,
                    "text:note" => notes += opens,
                    "text:s" => out.push(' '),
                    "text:tab" => out.push('\t'),
                    "text:line-break" => out.push('\n'),
                    "draw:page" => pages.push(std::mem::take(&mut page).whole()),
                    _ => {}
                }
            }
            Event::End(e) => match e.name().as_ref() {
                "text:p" | "text:h" => {
                    paragraphs = paragraphs.saturating_sub(1);
                    out.push(if cells > 0 { ' ' } else { '\n' });
                }
                "table:table-cell" => {
                    cells = cells.saturating_sub(1);
                    out.push('\t');
                }
                "table:table-row" => out.push('\n'),
                "text:note" => notes = notes.saturating_sub(1),
                _ => {}
            },
            event if paragraphs > 0 => add_letters(out, event),
            _ => {}
        }
    }
}

fn content(parts: &mut Parts<'_>) -> Result<Vec<String>, Refusal> {
    let list = part(parts, "META-INF/manifest.xml")?.unwrap_or_default();
    let mut locked = false;
    for_each(&list, "encryption-data", |_| locked = true)?;
    if locked {
        return Err(Refusal::Locked);
    }
    let body = part(parts, "content.xml")?.ok_or_else(|| Refusal::broken("no content.xml"))?;
    pages_of(&body)
}

/// A letter; its heads and feet are the only paragraphs among the styles.
pub fn text(bytes: &[u8]) -> Result<Found, Refusal> {
    let mut parts = open(bytes)?;
    let mut texts = content(&mut parts)?;
    let styles = part(&mut parts, "styles.xml")?.unwrap_or_default();
    texts.extend(pages_of(&styles)?);
    Ok(Found::whole(texts.join("\n")))
}

/// Slides in the order they are shown, each with its notes.
pub fn slides(bytes: &[u8]) -> Result<Found, Refusal> {
    let slides = content(&mut open(bytes)?)?;
    let mut found = Found {
        page_count: slides.len() - 1,
        ..Found::default()
    };
    // What stands before the first slide is no slide.
    for (number, slide) in slides.into_iter().enumerate().skip(1) {
        if !found.add(u32::try_from(number).ok(), slide) {
            break;
        }
    }
    Ok(found)
}
