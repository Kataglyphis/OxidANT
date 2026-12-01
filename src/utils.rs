// src/utils.rs
use std::path::Path;

use anyhow::{Context, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileStats {
    pub lines: usize,
    pub words: usize,
    pub bytes: u64,
}

/// Compatibility shim delegating to `crate::platform::read_file`, which new code should call.
pub async fn read_file(path: impl AsRef<Path>) -> Result<String> {
    crate::platform::read_file(path).await
}

/// Milliseconds since the Unix epoch; wasm32-unknown-unknown has no clock to ask.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn unix_ms_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| {
            u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
        })
}

fn count_lines_and_words(path: &Path) -> Result<(usize, usize)> {
    use std::io::{BufRead, BufReader};
    let file = std::fs::File::open(path)
        .with_context(|| format!("Failed to open file '{}'", path.display()))?;
    let reader = BufReader::new(file);
    let mut lines = 0usize;
    let mut words = 0usize;
    for line in reader.lines() {
        let line =
            line.with_context(|| format!("Failed to read line from '{}'", path.display()))?;
        lines += 1;
        words += line.split_whitespace().count();
    }
    Ok((lines, words))
}

pub async fn file_stats(path: impl AsRef<Path>) -> Result<FileStats> {
    let path = path.as_ref();

    #[cfg(not(target_arch = "wasm32"))]
    let bytes = tokio::fs::metadata(path)
        .await
        .with_context(|| format!("Failed to read metadata for '{}'", path.display()))?
        .len();

    #[cfg(target_arch = "wasm32")]
    let bytes = std::fs::metadata(path)
        .with_context(|| format!("Failed to read metadata for '{}'", path.display()))?
        .len();

    let path_owned = path.to_path_buf();

    #[cfg(not(target_arch = "wasm32"))]
    let (lines, words) = tokio::task::spawn_blocking(move || count_lines_and_words(&path_owned))
        .await
        .context("Blocking task panicked")??;

    #[cfg(target_arch = "wasm32")]
    let (lines, words) = count_lines_and_words(&path_owned)?;

    Ok(FileStats {
        lines,
        words,
        bytes,
    })
}
