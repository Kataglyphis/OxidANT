//! The language models of OxidANT's `llm.lock` for Python: what this target runs, what is unpacked, and one download.

use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Mutex;

use kataglyphis_text::download;

pub use kataglyphis_text::download::{catalog, installed, remote_size, DownloadError, LockedModel};

/// One download at a time: two would write the same part file.
static RUNNING: Mutex<()> = Mutex::new(());

/// The catalog's model with this directory name.
pub fn find(name: &str) -> Result<LockedModel, DownloadError> {
    catalog()
        .into_iter()
        .find(|model| model.name() == Some(name))
        .ok_or_else(|| DownloadError::Lock(format!("{name:?} is no language model of this target")))
}

/// The model's directory under `root`, reused or fetched and checked; `cancel` ends it before its next chunk and leaves
/// nothing behind, `progress` gets the bytes so far and the whole size where the server names it.
pub fn fetch(
    model: &LockedModel,
    root: &Path,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<PathBuf, DownloadError> {
    let _running = RUNNING
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    download::ensure(model, root, cancel, progress)
}

#[cfg(test)]
mod tests;
