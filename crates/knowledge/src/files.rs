//! The only way this crate reaches a source: list a folder, open a file for reading. There is no call that writes.

use std::ffi::OsString;
use std::fs;
use std::io::{self, Read};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryKind {
    Folder,
    File,
    /// A link, a junction, a pipe or a device: never followed and never opened.
    Special,
}

/// One name in a folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: OsString,
    pub kind: EntryKind,
    pub size: u64,
    /// Nanoseconds since 1970; negative before it.
    pub mtime_ns: i64,
}

pub trait Files: Send + Sync {
    /// Every name in `folder`; one that cannot be read fails the whole folder, so no file looks deleted.
    fn list(&self, folder: &Path) -> io::Result<Vec<Entry>>;
    fn open(&self, file: &Path) -> io::Result<Box<dyn Read + Send>>;
}

/// The real folders.
pub struct Disk;

impl Files for Disk {
    fn list(&self, folder: &Path) -> io::Result<Vec<Entry>> {
        fs::read_dir(folder)?
            .map(|entry| {
                let entry = entry?;
                let meta = entry.metadata()?;
                let kind = match meta.file_type() {
                    t if t.is_dir() => EntryKind::Folder,
                    t if t.is_file() => EntryKind::File,
                    _ => EntryKind::Special,
                };
                Ok(Entry {
                    name: entry.file_name(),
                    kind,
                    size: meta.len(),
                    mtime_ns: meta.modified().map(nanoseconds).unwrap_or(0),
                })
            })
            .collect()
    }

    fn open(&self, file: &Path) -> io::Result<Box<dyn Read + Send>> {
        Ok(Box::new(fs::File::open(file)?))
    }
}

/// `time` as a signed count from 1970; a date SQLite cannot hold becomes the nearest one it can.
pub fn nanoseconds(time: SystemTime) -> i64 {
    match time.duration_since(UNIX_EPOCH) {
        Ok(after) => i64::try_from(after.as_nanos()).unwrap_or(i64::MAX),
        Err(before) => i64::try_from(before.duration().as_nanos()).map_or(i64::MIN, |n| -n),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn a_date_before_1970_stays_a_date() {
        // Windows counts in steps of 100 ns.
        assert_eq!(nanoseconds(UNIX_EPOCH + Duration::from_nanos(700)), 700);
        assert_eq!(nanoseconds(UNIX_EPOCH - Duration::from_nanos(700)), -700);
    }

    #[test]
    fn a_folder_is_listed_with_sizes_and_kinds() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("sub")).unwrap();
        fs::write(dir.path().join("a.txt"), "four").unwrap();
        let mut found = Disk.list(dir.path()).unwrap();
        found.sort_by(|a, b| a.name.cmp(&b.name));
        assert_eq!((found[0].kind, found[0].size), (EntryKind::File, 4));
        assert!(found[0].mtime_ns > 0);
        assert_eq!(found[1].kind, EntryKind::Folder);
        assert!(Disk.list(&dir.path().join("none")).is_err());
    }
}
