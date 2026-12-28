//! Electronic books: a ZIP archive of web pages, and a list of the order they are read in.

use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use percent_encoding::percent_decode_str;
use regex::Regex;

use super::office::{for_each, open, part, resolve, value};
use super::{mail, Found, Refusal};

/// Closed at once, which only XML knows: a reader of HTML waits for the end and takes the whole chapter for a script.
static EMPTY_SCRIPT: LazyLock<Regex> = LazyLock::new(|| {
    // A `>` may stand inside the quotes of an attribute.
    Regex::new(r#"(?i)<(script|style|template)\b([^<>"']|"[^<"]*"|'[^<']*')*/>"#)
        .expect("a fixed pattern compiles")
});

fn path(folder: &str, link: &str) -> String {
    resolve(folder, &percent_decode_str(link).decode_utf8_lossy())
}

pub fn read(bytes: &[u8], page_done: &dyn Fn()) -> Result<Found, Refusal> {
    const CONTAINER: &str = "META-INF/container.xml";
    let mut parts = open(bytes)?;
    let missing = |name: &str| Refusal::broken(format!("no {name}"));
    let container = part(&mut parts, CONTAINER)?.ok_or_else(|| missing(CONTAINER))?;
    let mut package = None;
    for_each(&container, "rootfile", |e| {
        package = package.take().or_else(|| value(e, "full-path"));
    })?;
    let package = package.ok_or_else(|| missing("package"))?;
    let list = part(&mut parts, &package)?.ok_or_else(|| missing(&package))?;
    let folder = package.rsplit_once('/').map_or("", |(folder, _)| folder);
    let mut files = HashMap::new();
    for_each(&list, "item", |e| {
        // A page may be nothing but a photo; a drawing is XML and may hold words.
        let kind = value(e, "media-type").unwrap_or_default();
        if kind.starts_with("image/") && kind != "image/svg+xml" {
            return;
        }
        if let (Some(id), Some(link)) = (value(e, "id"), value(e, "href")) {
            files.insert(id, path(folder, &link));
        }
    })?;
    let mut chapters = Vec::new();
    // Taken out of the map: a chapter is read once, however often the order names it.
    for_each(&list, "itemref", |e| {
        chapters.extend(value(e, "idref").and_then(|id| files.remove(&id)));
    })?;
    let locks = part(&mut parts, "META-INF/encryption.xml")?.unwrap_or_default();
    let mut locked = HashSet::new();
    for_each(&locks, "CipherReference", |e| {
        locked.extend(value(e, "URI").map(|link| path("", &link)));
    })?;
    // Many books hide only their fonts.
    if chapters.iter().any(|chapter| locked.contains(chapter)) {
        return Err(Refusal::Locked);
    }
    let mut found = Found::default();
    for chapter in chapters {
        let page = part(&mut parts, &chapter)?.unwrap_or_default();
        let page = mail::text_of_html(&EMPTY_SCRIPT.replace_all(&page, ""));
        if !found.add(None, page) {
            break;
        }
        page_done();
    }
    Ok(found)
}
