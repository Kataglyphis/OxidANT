//! What a file is by its name, what became of it, and which names a walk leaves out.

/// The name each variant has in the index; changing one orphans the rows that hold it.
macro_rules! named {
    ($(#[$doc:meta])* $type:ident { $($(#[$variant_doc:meta])* $variant:ident = $name:literal,)+ }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum $type { $($(#[$variant_doc])* $variant,)+ }

        impl $type {
            pub fn name(self) -> &'static str {
                match self { $(Self::$variant => $name,)+ }
            }

            pub fn from_name(name: &str) -> Option<Self> {
                match name { $($name => Some(Self::$variant),)+ _ => None }
            }
        }

        impl rusqlite::ToSql for $type {
            fn to_sql(&self, to: rusqlite::types::Assign) -> rusqlite::Result<()> {
                self.name().to_sql(to)
            }
        }

        impl rusqlite::types::FromSql for $type {
            fn column_result(value: rusqlite::types::ValueRef<'_>) -> rusqlite::types::FromSqlResult<Self> {
                Self::from_name(value.as_str()?).ok_or(rusqlite::types::FromSqlError::InvalidType)
            }
        }
    };
}

named! {
    /// What a file is, by its extension alone.
    Kind {
        Pdf = "pdf",
        Office = "office",
        Text = "text",
        Mail = "mail",
        Book = "book",
        /// Tables and logs as plain text: read, but never among the papers.
        Data = "data",
        Photo = "photo",
        Sound = "sound",
        Film = "film",
        Other = "other",
    }
}

named! {
    /// What became of a file, or of the text it holds.
    State {
        Waiting = "waiting",
        Read = "read",
        /// Opened, and there is no text in it.
        Empty = "empty",
        /// Pages without text: for the reader that reads pictures.
        Scan = "scan",
        /// Photos, sound and film: found by name until a later step reads them.
        Later = "later",
        Unsupported = "unsupported",
        TooLarge = "too_large",
        /// It asks for a password.
        Locked = "locked",
        Error = "error",
        /// Not seen by the last walk; its text stays until every new file was read, in case it only moved.
        Missing = "missing",
        /// Taken out by the user: never found again, and erased by the next `settle`.
        Gone = "gone",
    }
}

named! {
    /// Why nothing, or not everything, of a file can be found by its text.
    Unread {
        Waiting = "waiting",
        Empty = "empty",
        Scan = "scan",
        /// Read, but some of its pages are only pictures.
        SomePages = "some_pages",
        Later = "later",
        Unsupported = "unsupported",
        TooLarge = "too_large",
        Locked = "locked",
        /// The reader found no end in it.
        TooSlow = "too_slow",
        /// The operating system refuses it; the next reading tries again.
        Denied = "denied",
        /// The program ended over it three times.
        Crashed = "crashed",
        /// Damaged, or a kind of its format no reader knows.
        Broken = "error",
    }
}

impl Kind {
    /// Counts as a document: it has, or could have, text.
    pub fn is_document(self) -> bool {
        matches!(
            self,
            Self::Pdf | Self::Office | Self::Text | Self::Mail | Self::Book | Self::Data
        )
    }
}

/// The extension in small letters, empty without one.
pub fn extension(name: &str) -> String {
    match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => ext.to_lowercase(),
        _ => String::new(),
    }
}

/// What a file of this name is, and whether a reader exists for it.
pub fn kind_of(name: &str) -> (Kind, bool) {
    match extension(name).as_str() {
        "pdf" => (Kind::Pdf, true),
        "docx" | "docm" | "dotx" | "xlsx" | "xlsm" | "xls" | "ods" | "pptx" | "pptm" | "ppsx"
        | "doc" | "dot" | "ppt" | "pps" | "xlsb" | "odt" | "odp" | "rtf" => (Kind::Office, true),
        "epub" => (Kind::Book, true),
        "txt" | "md" | "rst" | "tex" | "html" | "htm" => (Kind::Text, true),
        "csv" | "tsv" | "log" | "json" | "xml" => (Kind::Data, true),
        "eml" | "msg" | "mbox" => (Kind::Mail, true),
        "pst" => (Kind::Mail, false),
        "jpg" | "jpeg" | "png" | "heic" | "heif" | "tif" | "tiff" | "gif" | "bmp" | "webp"
        | "dng" | "cr2" | "cr3" | "nef" | "arw" | "orf" | "rw2" | "raf" => (Kind::Photo, false),
        "mp3" | "m4a" | "wav" | "flac" | "ogg" | "opus" | "aac" | "wma" | "aif" | "aiff" => {
            (Kind::Sound, false)
        }
        "mp4" | "mov" | "avi" | "mkv" | "m4v" | "mpg" | "mpeg" | "wmv" | "webm" | "mts"
        | "m2ts" | "3gp" | "vob" => (Kind::Film, false),
        _ => (Kind::Other, false),
    }
}

/// The state a file has before anybody opened it: its name and size decide.
pub fn state_before_reading(name: &str, size: u64, max_file_bytes: u64) -> State {
    match kind_of(name) {
        (Kind::Photo | Kind::Sound | Kind::Film, _) => State::Later,
        (_, false) => State::Unsupported,
        _ if size == 0 => State::Empty,
        _ if size > max_file_bytes => State::TooLarge,
        _ => State::Waiting,
    }
}

/// Formats that can carry macros or scripts, in every file of that name: only the newer ones of Microsoft have a name of
/// their own for them. Word runs those of an old document called `.rtf` too.
const CAN_CARRY_CODE: [&str; 19] = [
    "html", "htm", "xml", "docm", "xlsm", "xlsb", "pptm", "doc", "dot", "xls", "ppt", "pps", "rtf",
    "odt", "ods", "odp", "epub", "msg", "pst",
];

/// Whether the app may hand the file to its program: nothing that runs code, and nothing that can carry some.
pub fn may_open(name: &str) -> bool {
    let extension = extension(name);
    // A box of mails has no program of its own.
    kind_of(name).0 != Kind::Other
        && extension != "mbox"
        && !CAN_CARRY_CODE.contains(&extension.as_str())
}

/// Recycle bins, snapshots and thumbnails repeat or resurrect files; the rest is a system's or a tool's own.
const LEFT_OUT_FOLDERS: [&str; 17] = [
    "@recycle",
    "@recently-snapshot",
    ".@__thumb",
    "@eadir",
    "#recycle",
    "#snapshot",
    ".snapshot",
    ".snapshots",
    ".recycle",
    "$recycle.bin",
    "recycler",
    "system volume information",
    "lost+found",
    ".git",
    "node_modules",
    "__macosx",
    ".cache",
];
const LEFT_OUT_FILES: [&str; 3] = ["thumbs.db", "desktop.ini", ".ds_store"];

/// Whether a walk goes past a folder of this name; a NAS writes `@Recycle` and `@recycle`.
pub fn is_left_out_folder(name: &str) -> bool {
    let name = name.to_lowercase();
    LEFT_OUT_FOLDERS.contains(&name.as_str()) || name.starts_with(".trash")
}

/// Whether a walk goes past a file of this name: `~$` is an open office file's lock, `._` macOS's side file.
pub fn is_left_out_file(name: &str) -> bool {
    name.starts_with("~$")
        || name.starts_with("._")
        || LEFT_OUT_FILES.contains(&name.to_lowercase().as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_gives_kind_and_first_state() {
        for (name, kind, state) in [
            ("Vertrag.PDF", Kind::Pdf, State::Waiting),
            ("a.b.docx", Kind::Office, State::Waiting),
            ("alt.doc", Kind::Office, State::Waiting),
            ("buch.epub", Kind::Book, State::Waiting),
            ("post.pst", Kind::Mail, State::Unsupported),
            ("umsatz.csv", Kind::Data, State::Waiting),
            ("post.eml", Kind::Mail, State::Waiting),
            ("bild.HEIC", Kind::Photo, State::Later),
            ("lied.mp3", Kind::Sound, State::Later),
            ("film.mov", Kind::Film, State::Later),
            ("setup.exe", Kind::Other, State::Unsupported),
            (".pdf", Kind::Other, State::Unsupported),
            ("ohne", Kind::Other, State::Unsupported),
        ] {
            assert_eq!(kind_of(name).0, kind, "{name}");
            assert_eq!(state_before_reading(name, 10, 10), state, "{name}");
        }
        assert_eq!(state_before_reading("a.pdf", 11, 10), State::TooLarge);
        assert_eq!(state_before_reading("a.pdf", 0, 10), State::Empty);
    }

    #[test]
    fn every_name_in_the_index_reads_back() {
        for kind in [Kind::Pdf, Kind::Data, Kind::Other] {
            assert_eq!(Kind::from_name(kind.name()), Some(kind));
        }
        for state in [State::Waiting, State::TooLarge, State::Gone] {
            assert_eq!(State::from_name(state.name()), Some(state));
        }
        assert_eq!(State::from_name("reading"), None);
    }

    #[test]
    fn the_recycle_bin_is_left_out_in_any_case() {
        for name in [
            "@Recycle",
            "@recycle",
            "#RECYCLE",
            "$RECYCLE.BIN",
            ".Trash-1000",
            ".@__thumb",
        ] {
            assert!(is_left_out_folder(name), "{name}");
        }
        assert!(!is_left_out_folder("Recycling"));
        assert!(is_left_out_file("~$Brief.docx") && is_left_out_file("Thumbs.db"));
        assert!(!is_left_out_file("Brief.docx"));
    }

    #[test]
    fn nothing_that_runs_code_may_be_opened() {
        for name in ["a.exe", "a.lnk", "a.html", "a.docm", "a.bat", "a.svg", "a"] {
            assert!(!may_open(name), "{name}");
        }
        // Old and free formats have no name of their own for a file with macros.
        for name in [
            "a.doc", "a.DOT", "a.xls", "a.ppt", "a.pps", "a.xlsb", "a.rtf", "a.odt", "a.ods",
            "a.odp", "a.epub", "a.msg", "a.mbox",
        ] {
            assert!(!may_open(name), "{name}");
        }
        for name in ["a.pdf", "a.docx", "a.jpg", "a.mp4", "a.txt"] {
            assert!(may_open(name), "{name}");
        }
    }
}
