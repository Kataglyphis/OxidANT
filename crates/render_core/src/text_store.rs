//! Small texts a program keeps from one run to the next, each under a name: files in a folder, or a page's storage.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Where a program keeps its texts.
pub trait TextStore {
    /// The text kept under `stem`, `None` before the first.
    fn read(&self, stem: &str) -> Result<Option<String>, String>;
    fn write(&self, stem: &str, text: &str) -> Result<(), String>;
    /// Removes the text under `stem`; there may be none.
    fn remove(&self, stem: &str) -> Result<(), String>;
    /// What a message calls the text's place.
    fn place(&self, stem: &str) -> String;
}

/// `<folder>/<stem>.json`; the folder is made with the first text.
impl TextStore for PathBuf {
    fn read(&self, stem: &str) -> Result<Option<String>, String> {
        match std::fs::read_to_string(self.place(stem)) {
            Ok(text) => Ok(Some(text)),
            Err(err) if err.kind() == ErrorKind::NotFound => Ok(None),
            Err(err) => Err(err.to_string()),
        }
    }

    fn write(&self, stem: &str, text: &str) -> Result<(), String> {
        // Beside the file and then over it, so a full disk leaves the text there was.
        let new = self.join(format!("{stem}.json.new"));
        std::fs::create_dir_all(Path::new(self))
            .and_then(|()| std::fs::write(&new, text))
            .and_then(|()| std::fs::rename(&new, self.place(stem)))
            .map_err(|err| err.to_string())
    }

    fn remove(&self, stem: &str) -> Result<(), String> {
        match std::fs::remove_file(self.place(stem)) {
            Err(err) if err.kind() != ErrorKind::NotFound => Err(err.to_string()),
            _ => Ok(()),
        }
    }

    fn place(&self, stem: &str) -> String {
        self.join(format!("{stem}.json")).display().to_string()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// An empty folder of one test's own, gone with it.
    pub(crate) struct Folder(pub(crate) PathBuf);

    impl Folder {
        pub(crate) fn new(test: &str) -> Self {
            let name = format!("kataglyphis-{test}-{}", std::process::id());
            let dir = std::env::temp_dir().join(name);
            let _ = std::fs::remove_dir_all(&dir);
            Self(dir)
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_folder_keeps_a_text_until_it_is_removed() {
        let folder = Folder::new("text-store");
        let store = &folder.0;
        assert_eq!(store.read("a"), Ok(None));
        assert_eq!(store.remove("a"), Ok(()), "nothing there");
        store.write("a", "one").unwrap();
        store.write("a", "two").unwrap();
        assert_eq!(store.read("a"), Ok(Some("two".to_owned())));
        assert!(store.place("a").ends_with("a.json"));
        store.remove("a").unwrap();
        assert_eq!(store.read("a"), Ok(None));
        let left = std::fs::read_dir(store).unwrap().count();
        assert_eq!(left, 0, "no half-written file stays");
    }

    #[test]
    fn a_folder_in_the_texts_place_is_an_error_and_not_an_empty_store() {
        let folder = Folder::new("blocked-text-store");
        std::fs::create_dir_all(folder.0.join("a.json")).unwrap();
        assert!(folder.0.read("a").is_err());
        assert!(folder.0.write("a", "text").is_err());
        assert!(folder.0.remove("a").is_err());
    }
}
