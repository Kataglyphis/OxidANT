//! flutter_rust_bridge surface for the in-app model download (`kataglyphis_text::download`), see docs/text.md.

use crate::frb_generated::StreamSink;

/// One model of the compiled `llm.lock` or `meaning.lock`; `name` is the directory its archive unpacks to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextModelEntry {
    pub name: String,
    pub file: String,
    pub sha256: String,
    pub url: String,
}

/// `progress` sets the bytes; the last event, `done` or `failed`, sets the directory or the failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextModelEventKind {
    Progress,
    Done,
    Failed,
}

/// `DownloadError`'s kinds, plus `Unsupported` for a build without downloads; the app words each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextModelFailureKind {
    Unsupported,
    Lock,
    Unreachable,
    HttpStatus,
    Truncated,
    HashMismatch,
    Archive,
    Storage,
    Cancelled,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextModelFailure {
    pub kind: TextModelFailureKind,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextModelEvent {
    pub kind: TextModelEventKind,
    pub bytes: u64,
    pub total: Option<u64>,
    pub model_dir: Option<String>,
    pub failure: Option<TextModelFailure>,
}

/// The models that talk which this build can download: the archive rows of OxidANT's `llm.lock`.
#[flutter_rust_bridge::frb(sync)]
pub fn text_model_catalog() -> Vec<TextModelEntry> {
    enabled::catalog()
}

/// The model's directory under `root` when a download there was checked and unpacked; nothing is fetched.
#[flutter_rust_bridge::frb(sync)]
pub fn text_model_installed(entry: TextModelEntry, root: String) -> Option<String> {
    enabled::installed(&entry, &root)
}

/// The archive's size as the server announces it, without fetching it.
pub fn text_model_size(entry: TextModelEntry) -> Result<Option<u64>, String> {
    enabled::size(&entry)
}

/// Streams progress, then `done` with the directory or `failed`; the archive is checked before it is unpacked.
pub fn text_model_download(
    entry: TextModelEntry,
    root: String,
    sink: StreamSink<TextModelEvent>,
) -> Result<(), String> {
    // Every outcome travels as an event: Dart holds only the stream.
    enabled::download(&entry, &root, &mut |event| {
        let _ = sink.add(event);
    });
    Ok(())
}

/// Ends the running download before its next chunk; it fails as `cancelled` and leaves nothing behind.
#[flutter_rust_bridge::frb(sync)]
pub fn text_model_cancel() {
    enabled::cancel();
}

fn event(kind: TextModelEventKind, bytes: u64, total: Option<u64>) -> TextModelEvent {
    TextModelEvent {
        kind,
        bytes,
        total,
        model_dir: None,
        failure: None,
    }
}

pub(crate) fn failed(kind: TextModelFailureKind, message: String) -> TextModelEvent {
    TextModelEvent {
        failure: Some(TextModelFailure { kind, message }),
        ..event(TextModelEventKind::Failed, 0, None)
    }
}

#[cfg(any(target_os = "linux", target_os = "android", windows))]
pub(crate) mod enabled {
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Mutex;

    use kataglyphis_text::download::{self, DownloadError, LockedModel};

    use super::{
        event, failed, TextModelEntry, TextModelEvent, TextModelEventKind, TextModelFailureKind,
    };

    static CANCEL: AtomicBool = AtomicBool::new(false);
    /// One download at a time: two would write the same part file.
    static RUNNING: Mutex<()> = Mutex::new(());

    fn locked(entry: &TextModelEntry) -> LockedModel {
        LockedModel {
            sha256: entry.sha256.clone(),
            file: entry.file.clone(),
            url: entry.url.clone(),
        }
    }

    /// A row of a lock as Dart sees it.
    pub(crate) fn entry(m: LockedModel) -> TextModelEntry {
        TextModelEntry {
            name: m.name().unwrap_or_default().into(),
            file: m.file,
            sha256: m.sha256,
            url: m.url,
        }
    }

    pub(super) fn catalog() -> Vec<TextModelEntry> {
        download::catalog().into_iter().map(entry).collect()
    }

    pub(super) fn installed(entry: &TextModelEntry, root: &str) -> Option<String> {
        download::installed(&locked(entry), Path::new(root)).map(|dir| dir.display().to_string())
    }

    pub(super) fn size(entry: &TextModelEntry) -> Result<Option<u64>, String> {
        download::remote_size(&entry.url).map_err(|e| e.to_string())
    }

    pub(super) fn kind(err: &DownloadError) -> TextModelFailureKind {
        use TextModelFailureKind as K;
        match err {
            DownloadError::Lock(_) => K::Lock,
            DownloadError::Unreachable(_) => K::Unreachable,
            DownloadError::HttpStatus(..) => K::HttpStatus,
            DownloadError::Truncated(_) => K::Truncated,
            DownloadError::HashMismatch { .. } => K::HashMismatch,
            DownloadError::Archive(_) => K::Archive,
            DownloadError::Storage(_) => K::Storage,
            DownloadError::Cancelled => K::Cancelled,
        }
    }

    pub(super) fn download(
        entry: &TextModelEntry,
        root: &str,
        emit: &mut dyn FnMut(TextModelEvent),
    ) {
        let _running = RUNNING
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        // A press while nothing ran must not end this download.
        CANCEL.store(false, Ordering::Relaxed);
        report(emit, |progress| {
            download::ensure(&locked(entry), Path::new(root), &CANCEL, progress)
        });
    }

    /// Runs `fetch` and tells `emit` how far it is, then how it ended.
    pub(crate) fn report(
        emit: &mut dyn FnMut(TextModelEvent),
        fetch: impl FnOnce(&mut dyn FnMut(u64, Option<u64>)) -> Result<PathBuf, DownloadError>,
    ) {
        let mut last = (0, None);
        let result = fetch(&mut |bytes, total| {
            last = (bytes, total);
            emit(event(TextModelEventKind::Progress, bytes, total));
        });
        emit(match result {
            Ok(dir) => super::TextModelEvent {
                model_dir: Some(dir.display().to_string()),
                ..event(TextModelEventKind::Done, last.0, last.1)
            },
            Err(err) => failed(kind(&err), err.to_string()),
        });
    }

    pub(super) fn cancel() {
        CANCEL.store(true, Ordering::Relaxed);
    }
}

/// The web has no chain GenAI to run a downloaded model; the browser fetches its own in its worker.
#[cfg(not(any(target_os = "linux", target_os = "android", windows)))]
mod enabled {
    use super::{failed, TextModelEntry, TextModelEvent, TextModelFailureKind};

    const UNSUPPORTED: &str = "this build runs no downloaded model";

    pub(super) fn catalog() -> Vec<TextModelEntry> {
        Vec::new()
    }

    pub(super) fn installed(_: &TextModelEntry, _: &str) -> Option<String> {
        None
    }

    pub(super) fn size(_: &TextModelEntry) -> Result<Option<u64>, String> {
        Err(UNSUPPORTED.into())
    }

    pub(super) fn download(_: &TextModelEntry, _: &str, emit: &mut dyn FnMut(TextModelEvent)) {
        emit(failed(
            TextModelFailureKind::Unsupported,
            UNSUPPORTED.into(),
        ));
    }

    pub(super) fn cancel() {}
}

#[cfg(all(test, any(target_os = "linux", target_os = "android", windows)))]
mod tests {
    use super::*;
    use kataglyphis_text::download::DownloadError;

    // The cancel flag is process-wide, so tests that download or cancel run one at a time.
    static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn serial() -> std::sync::MutexGuard<'static, ()> {
        SERIAL
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn entry(file: &str, url: String) -> TextModelEntry {
        TextModelEntry {
            name: String::new(),
            file: file.into(),
            sha256: "0".repeat(64),
            url,
        }
    }

    fn events(entry: &TextModelEntry, root: &std::path::Path) -> Vec<TextModelEvent> {
        let mut seen = Vec::new();
        enabled::download(entry, &root.display().to_string(), &mut |e| seen.push(e));
        seen
    }

    #[test]
    fn the_catalog_is_the_locks_archives() {
        let catalog = text_model_catalog();
        let smol = catalog.first().expect("a model");
        assert_eq!(smol.name, "smollm2_135m_instruct-cpu");
        assert!(smol.file.ends_with(".tar.xz"));
        assert_eq!(smol.sha256.len(), 64);
        let root = tempfile::tempdir().expect("tmp");
        assert_eq!(
            text_model_installed(smol.clone(), root.path().display().to_string()),
            None
        );
    }

    #[test]
    fn a_changed_archive_ends_in_a_hash_mismatch_after_its_progress() {
        let _serial = serial();
        let root = tempfile::tempdir().expect("tmp");
        let file = root.path().join("m.tar.xz");
        std::fs::write(&file, b"not the locked bytes").expect("write");
        let url = format!("file://{}", file.display());
        assert_eq!(
            text_model_size(entry("m.tar.xz", url.clone())),
            Ok(Some(20))
        );
        let seen = events(&entry("m.tar.xz", url), &root.path().join("models"));
        let last = seen.last().expect("an event");
        assert_eq!(
            seen.first().map(|e| (e.kind, e.bytes)),
            Some((TextModelEventKind::Progress, 0))
        );
        assert_eq!(last.kind, TextModelEventKind::Failed);
        let failure = last.failure.as_ref().expect("failure");
        assert_eq!(failure.kind, TextModelFailureKind::HashMismatch);
        assert!(!root.path().join("models/m").exists());
    }

    #[test]
    fn a_source_or_lock_row_that_cannot_work_fails_typed() {
        let _serial = serial();
        let root = tempfile::tempdir().expect("tmp");
        let seen = events(&entry("m.tar.xz", "ftp://x/m.tar.xz".into()), root.path());
        assert_eq!(
            seen.last().and_then(|e| e.failure.as_ref()).map(|f| f.kind),
            Some(TextModelFailureKind::Unreachable)
        );
        let seen = events(&entry("m.LICENSE", "https://x/m".into()), root.path());
        assert_eq!(seen.len(), 1);
        assert_eq!(
            seen[0].failure.as_ref().map(|f| f.kind),
            Some(TextModelFailureKind::Lock)
        );
        assert!(text_model_size(entry("m", "ftp://x".into())).is_err());
        // A cancel outside a download is forgotten by the next one.
        text_model_cancel();
        let seen = events(&entry("m.tar.xz", "ftp://x/m.tar.xz".into()), root.path());
        assert_eq!(
            seen.last().and_then(|e| e.failure.as_ref()).map(|f| f.kind),
            Some(TextModelFailureKind::Unreachable)
        );
    }

    #[test]
    fn every_download_error_has_its_kind() {
        use TextModelFailureKind as K;
        let cases = [
            (DownloadError::Lock(String::new()), K::Lock),
            (DownloadError::Unreachable(String::new()), K::Unreachable),
            (DownloadError::HttpStatus(404, String::new()), K::HttpStatus),
            (DownloadError::Truncated(String::new()), K::Truncated),
            (
                DownloadError::HashMismatch {
                    url: String::new(),
                    expected: String::new(),
                    actual: String::new(),
                },
                K::HashMismatch,
            ),
            (DownloadError::Archive(String::new()), K::Archive),
            (DownloadError::Storage(String::new()), K::Storage),
            (DownloadError::Cancelled, K::Cancelled),
        ];
        for (err, kind) in cases {
            assert_eq!(enabled::kind(&err), kind);
        }
    }
}
