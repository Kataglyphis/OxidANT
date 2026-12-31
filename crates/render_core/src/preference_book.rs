//! Where the user's own defaults are kept, and how: saved only when they ask, taken up at the next start.

use std::ffi::OsString;
use std::path::PathBuf;

use crate::preferences::Preferences;
use crate::text_store::TextStore;

/// The file's name in its store, which adds the extension.
const STEM: &str = "preferences";

/// This user's folder for the renderers' settings, `None` where the environment names no place for one.
pub fn user_folder() -> Option<PathBuf> {
    folder(cfg!(windows), |name| std::env::var_os(name))
}

/// `kataglyphis` below %APPDATA% on Windows, elsewhere below $XDG_CONFIG_HOME, else ~/.config.
fn folder(windows: bool, variable: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    let set = |name: &str| {
        variable(name)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
    };
    let base = if windows {
        set("APPDATA")
    } else {
        // The XDG specification has a relative path ignored.
        let xdg = set("XDG_CONFIG_HOME").filter(|dir| dir.has_root());
        xdg.or_else(|| set("HOME").map(|home| home.join(".config")))
    };
    base.map(|dir| dir.join("kataglyphis"))
}

/// The user's defaults in a store; without one nothing is kept. What it answers, good or bad, is a status bar's line.
#[derive(Default)]
pub struct PreferenceBook {
    store: Option<Box<dyn TextStore>>,
    /// The file is there but does not read, so nothing replaces it before the user has asked twice.
    unreadable: bool,
    kept: Preferences,
}

impl PreferenceBook {
    /// Keeps the defaults in `store` from the next [`Self::open`] on.
    pub fn keep_in(&mut self, store: Box<dyn TextStore>) {
        self.store = Some(store);
    }

    /// The user's defaults, `None` before they saved any; an error says why their file does not read.
    pub fn open(&mut self) -> Result<Option<Preferences>, String> {
        self.unreadable = false;
        self.kept = Preferences::default();
        let Some(store) = &self.store else {
            return Ok(None);
        };
        let text = store.read(STEM);
        let read = text.and_then(|text| text.map(|text| Preferences::parse(&text)).transpose());
        let found = read.map_err(|problem| {
            self.unreadable = true;
            format!("{}: {problem}", store.place(STEM))
        })?;
        self.kept = found.unwrap_or_default();
        Ok(found)
    }

    /// What the file held when it was last read or written, else the program's own. A renderer saves its settings over
    /// these, so what only the other one has is not lost.
    pub fn kept(&self) -> &Preferences {
        &self.kept
    }

    /// Keeps `preferences` as the user's defaults.
    pub fn save(&mut self, preferences: &Preferences) -> Result<String, String> {
        let store = self.replaceable()?;
        let place = store.place(STEM);
        preferences
            .to_json()
            .and_then(|text| store.write(STEM, &text))
            .map_err(|problem| format!("Your defaults are not saved in {place}: {problem}"))?;
        self.kept = *preferences;
        Ok(format!("Saved as your defaults in {place}"))
    }

    /// Removes the user's defaults; the settings on screen stay as they are.
    pub fn forget(&mut self) -> Result<String, String> {
        let store = self.replaceable()?;
        store
            .remove(STEM)
            .map_err(|problem| format!("{} is not removed: {problem}", store.place(STEM)))?;
        self.kept = Preferences::default();
        Ok("Your defaults are forgotten; the next start takes the program's own".to_owned())
    }

    /// The store, unless its file holds something unread: that is said once, and the next request goes through.
    fn replaceable(&mut self) -> Result<&dyn TextStore, String> {
        let store = self.store.as_deref();
        let store = store.ok_or("This program has no place to keep your defaults")?;
        if std::mem::take(&mut self.unreadable) {
            let place = store.place(STEM);
            return Err(format!(
                "{place} holds something else; ask again to replace it"
            ));
        }
        Ok(store)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preferences::tests::changed;
    use crate::text_store::tests::Folder;

    fn kept_in(folder: &Folder) -> PreferenceBook {
        let mut book = PreferenceBook::default();
        book.keep_in(Box::new(folder.0.clone()));
        book
    }

    #[test]
    fn the_defaults_a_user_saves_are_the_next_runs_until_they_forget_them() {
        let folder = Folder::new("preferences");
        let mut book = kept_in(&folder);
        assert_eq!(book.open(), Ok(None));
        assert!(!folder.0.exists(), "reading makes nothing");
        assert_eq!(*book.kept(), Preferences::default());
        let said = book.save(&changed()).unwrap();
        assert!(said.contains("preferences.json"), "{said}");
        assert_eq!(*book.kept(), changed());
        let mut next = kept_in(&folder);
        assert_eq!(next.open(), Ok(Some(changed())));
        assert_eq!(*next.kept(), changed(), "what only one renderer has");
        next.save(&Preferences::default()).unwrap();
        assert_eq!(book.open(), Ok(Some(Preferences::default())));
        assert!(next.save(&changed()).is_ok() && next.forget().is_ok());
        assert_eq!(*next.kept(), Preferences::default(), "forgotten");
        assert_eq!(next.open(), Ok(None));
        assert!(next.forget().is_ok(), "there may be none");
    }

    #[test]
    fn a_file_that_does_not_read_is_replaced_only_when_asked_twice() {
        type Request = fn(&mut PreferenceBook) -> Result<String, String>;
        let requests: [Request; 2] = [|book| book.save(&changed()), PreferenceBook::forget];
        for request in requests {
            let folder = Folder::new("unread-preferences");
            folder.0.write(STEM, "my notes").unwrap();
            let mut book = kept_in(&folder);
            let problem = book.open().unwrap_err();
            assert!(problem.contains("preferences.json: "), "{problem}");
            let problem = request(&mut book).unwrap_err();
            assert!(problem.contains("ask again"), "{problem}");
            assert_eq!(folder.0.read(STEM), Ok(Some("my notes".to_owned())));
            assert!(request(&mut book).is_ok());
            assert_ne!(folder.0.read(STEM), Ok(Some("my notes".to_owned())));
        }
    }

    #[test]
    fn a_place_that_takes_nothing_says_so() {
        let folder = Folder::new("full-preferences");
        std::fs::create_dir_all(folder.0.join("preferences.json")).unwrap();
        let mut book = kept_in(&folder);
        assert!(book.save(&changed()).unwrap_err().contains("not saved"));
        assert!(book.forget().unwrap_err().contains("not removed"));
        let mut nowhere = PreferenceBook::default();
        assert_eq!(nowhere.open(), Ok(None));
        assert!(nowhere.save(&changed()).unwrap_err().contains("no place"));
        assert!(nowhere.forget().is_err());
    }

    #[test]
    fn the_folder_is_the_users_own_on_every_system() {
        let of = |windows: bool, set: &[(&str, &str)]| {
            folder(windows, |name| {
                let found = set.iter().find(|(set, _)| *set == name);
                found.map(|(_, value)| OsString::from(value))
            })
        };
        let below = |dir: &str| Some(PathBuf::from(dir).join("kataglyphis"));
        let home = ("HOME", "/home/a");
        assert_eq!(of(false, &[home]), below("/home/a/.config"));
        assert_eq!(
            of(false, &[home, ("XDG_CONFIG_HOME", "/etc/a")]),
            below("/etc/a")
        );
        for ignored in ["", "relative"] {
            let set = [home, ("XDG_CONFIG_HOME", ignored)];
            assert_eq!(of(false, &set), below("/home/a/.config"), "{ignored:?}");
        }
        let roaming = r"C:\Users\a\AppData\Roaming";
        assert_eq!(of(true, &[home, ("APPDATA", roaming)]), below(roaming));
        assert_eq!(of(true, &[home]), None, "never a folder of another kind");
        assert_eq!(of(false, &[]), None);
        assert_eq!(
            user_folder(),
            folder(cfg!(windows), |name| std::env::var_os(name))
        );
    }
}
