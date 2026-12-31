//! The container of the old Office files and of Outlook: a small file system of streams.

use std::io::{Cursor, Read};

use cfb::CompoundFile;

use super::Refusal;

pub struct Ole {
    file: CompoundFile<Cursor<Vec<u8>>>,
    /// Many names may lead to the same bytes; the streams of an honest file are together no longer than the file.
    left: u64,
}

impl Ole {
    pub fn open(bytes: Vec<u8>) -> Result<Self, Refusal> {
        Ok(Self {
            left: bytes.len() as u64,
            file: CompoundFile::open(Cursor::new(bytes)).map_err(Refusal::broken)?,
        })
    }

    /// A stream's bytes, `None` where nothing has that name.
    pub fn stream(&mut self, path: &str) -> Result<Option<Vec<u8>>, Refusal> {
        if !self.file.is_stream(path) {
            return Ok(None);
        }
        let mut bytes = Vec::new();
        self.file
            .open_stream(path)
            .map_err(Refusal::broken)?
            .take(self.left + 1)
            .read_to_end(&mut bytes)
            .map_err(Refusal::broken)?;
        self.left = self
            .left
            .checked_sub(bytes.len() as u64)
            .ok_or_else(|| Refusal::broken("its streams lie over each other"))?;
        Ok(Some(bytes))
    }

    /// A stream the format cannot do without.
    pub fn main_stream(&mut self, path: &str) -> Result<Vec<u8>, Refusal> {
        match self.stream(path)? {
            Some(bytes) => Ok(bytes),
            // A newer file with a password, under an old name.
            None if self.file.is_stream("EncryptedPackage") => Err(Refusal::Locked),
            None => Err(Refusal::broken(format!(
                "no {}",
                path.trim_start_matches('/')
            ))),
        }
    }

    /// The names of the folders at the top that begin with `prefix`.
    pub fn folders(&self, prefix: &str) -> Vec<String> {
        let Ok(entries) = self.file.read_storage("/") else {
            return Vec::new();
        };
        entries
            .filter(|entry| entry.is_storage() && entry.name().starts_with(prefix))
            .map(|entry| entry.name().to_string())
            .collect()
    }
}

/// `N` bytes at `at`, `None` past the end.
fn at<const N: usize>(bytes: &[u8], at: usize) -> Option<[u8; N]> {
    bytes.get(at..)?.first_chunk().copied()
}

pub fn u16_at(bytes: &[u8], place: usize) -> Option<u16> {
    at(bytes, place).map(u16::from_le_bytes)
}

pub fn u32_at(bytes: &[u8], place: usize) -> Option<u32> {
    at(bytes, place).map(u32::from_le_bytes)
}

pub fn u64_at(bytes: &[u8], place: usize) -> Option<u64> {
    at(bytes, place).map(u64::from_le_bytes)
}

/// The `length` bytes from `start` on, both as the file states them.
pub fn cut(bytes: &[u8], start: u32, length: u32) -> Option<&[u8]> {
    bytes.get(start as usize..)?.get(..length as usize)
}
