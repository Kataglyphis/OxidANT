//! flutter_rust_bridge surface for speech to text: `kataglyphis_speech`'s Whisper base on the CPU, one WAV file at a time,
//! and the download of its model, which no package carries.

#[cfg(desktop)]
use std::path::Path;
#[cfg(desktop)]
use std::sync::Mutex;

#[cfg(desktop)]
use kataglyphis_speech::{default_model_dir, read_wav_file_16k, Transcriber};

use super::text_models::TextModelEvent;
use crate::frb_generated::StreamSink;

/// The loaded model, kept for the next call: loading reads its 290 MB of weights once.
#[cfg(desktop)]
static TRANSCRIBER: Mutex<Option<Transcriber>> = Mutex::new(None);

/// Transcribes the 16-bit PCM mono WAV file at `path` (any sample rate) with Whisper base on the CPU.
/// `language` (`en`, `de`) skips the detection; `None` lets Whisper detect it.
pub fn transcribe_wav(path: String, language: Option<String>) -> Result<String, String> {
    #[cfg(desktop)]
    {
        transcribe_desktop(&path, language.as_deref())
    }
    #[cfg(not(desktop))]
    {
        let _ = (path, language);
        Err("speech to text is built for the desktop only".to_owned())
    }
}

#[cfg(desktop)]
fn transcribe_desktop(path: &str, language: Option<&str>) -> Result<String, String> {
    let samples = read_wav_file_16k(Path::new(path)).map_err(|err| err.to_string())?;
    let mut slot = TRANSCRIBER
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if slot.is_none() {
        let model_dir = default_model_dir().map_err(|err| err.to_string())?;
        *slot = Some(Transcriber::from_dir(&model_dir).map_err(|err| err.to_string())?);
    }
    let transcriber = slot
        .as_mut()
        .ok_or_else(|| "the Whisper model did not load".to_owned())?;
    transcriber
        .transcribe(&samples, language)
        .map_err(|err| err.to_string())
}

/// Whether the speech model is on this computer; nothing is fetched.
#[flutter_rust_bridge::frb(sync)]
pub fn speech_model_installed() -> bool {
    model::installed()
}

/// What the download of the speech model takes in bytes.
#[flutter_rust_bridge::frb(sync)]
pub fn speech_model_bytes() -> u32 {
    model::BYTES
}

/// Streams progress, then `done` with the directory or `failed`; each file is checked before it gets its name.
pub fn speech_model_download(sink: StreamSink<TextModelEvent>) -> Result<(), String> {
    // Every outcome travels as an event: Dart holds only the stream.
    model::download(&mut |event| {
        let _ = sink.add(event);
    });
    Ok(())
}

/// Ends the running download before its next chunk; what was checked before stays.
#[flutter_rust_bridge::frb(sync)]
pub fn speech_model_cancel() {
    model::cancel();
}

#[cfg(any(target_os = "linux", windows))]
mod model {
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Mutex;

    use kataglyphis_speech::default_model_dir;
    use kataglyphis_text::download::{ensure_files, files_here, read_lock, LockedModel};

    use crate::api::text_models::{enabled::report, failed, TextModelEvent, TextModelFailureKind};

    const LOCK: &str = include_str!("../../resources/models/speech.lock");
    /// The sizes of the lock's files, as `crates/speech/README.md` lists them.
    pub(super) const BYTES: u32 = 292_886_385;

    static CANCEL: AtomicBool = AtomicBool::new(false);
    /// One download at a time: two would write the same part file.
    static RUNNING: Mutex<()> = Mutex::new(());

    pub(super) fn files() -> Vec<LockedModel> {
        // A broken lock fails this module's tests, so the empty fallback never ships.
        read_lock(LOCK).unwrap_or_default()
    }

    pub(super) fn installed() -> bool {
        default_model_dir().is_ok_and(|dir| files_here(&files(), &dir))
    }

    pub(super) fn download(emit: &mut dyn FnMut(TextModelEvent)) {
        match default_model_dir() {
            Ok(dir) => download_to(&files(), &dir, emit),
            Err(err) => emit(failed(TextModelFailureKind::Storage, err.to_string())),
        }
    }

    pub(super) fn download_to(
        files: &[LockedModel],
        dir: &Path,
        emit: &mut dyn FnMut(TextModelEvent),
    ) {
        let _running = RUNNING
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        // A press while nothing ran must not end this download.
        CANCEL.store(false, Ordering::Relaxed);
        report(emit, |progress| {
            ensure_files(files, dir, &CANCEL, &mut |bytes| {
                progress(bytes, Some(BYTES.into()));
            })?;
            Ok(dir.to_path_buf())
        });
    }

    pub(super) fn cancel() {
        CANCEL.store(true, Ordering::Relaxed);
    }
}

/// Neither Android nor the browser runs speech to text yet.
#[cfg(not(any(target_os = "linux", windows)))]
mod model {
    use crate::api::text_models::{failed, TextModelEvent, TextModelFailureKind};

    pub(super) const BYTES: u32 = 0;

    pub(super) fn installed() -> bool {
        false
    }

    pub(super) fn download(emit: &mut dyn FnMut(TextModelEvent)) {
        emit(failed(
            TextModelFailureKind::Unsupported,
            "speech to text is not built for this target".into(),
        ));
    }

    pub(super) fn cancel() {}
}

#[cfg(all(test, any(target_os = "linux", windows)))]
mod model_tests {
    use super::model;
    use crate::api::text_models::{TextModelEvent, TextModelEventKind, TextModelFailureKind};
    use kataglyphis_text::download::LockedModel;

    #[test]
    fn the_lock_holds_what_the_transcriber_reads_at_one_revision() {
        let files = model::files();
        let names: Vec<&str> = files.iter().map(|f| f.file.as_str()).collect();
        assert_eq!(
            names,
            ["config.json", "tokenizer.json", "model.safetensors"]
        );
        for file in &files {
            let rest = file
                .url
                .strip_prefix("https://huggingface.co/openai/whisper-base/resolve/")
                .expect("OpenAI's own repository");
            let (revision, name) = rest.split_once('/').expect("a revision");
            assert_eq!((revision.len(), name), (40, file.file.as_str()), "{rest}");
        }
    }

    #[test]
    fn a_download_reports_its_progress_and_its_directory_or_its_failure() {
        let root = tempfile::tempdir().expect("tmp");
        let source = root.path().join("source");
        std::fs::write(&source, b"abc").expect("write");
        let mut files = vec![LockedModel {
            sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad".into(),
            file: "config.json".into(),
            url: format!("file://{}", source.display()),
        }];
        let dir = root.path().join("model");
        let run = |files: &[LockedModel]| {
            let mut seen: Vec<TextModelEvent> = Vec::new();
            model::download_to(files, &dir, &mut |event| seen.push(event));
            seen
        };
        let seen = run(&files);
        let total = Some(u64::from(model::BYTES));
        assert_eq!((seen[0].bytes, seen[0].total), (0, total));
        let last = seen.last().expect("an event");
        assert_eq!((last.kind, last.bytes), (TextModelEventKind::Done, 3));
        assert_eq!(last.model_dir, Some(dir.display().to_string()));
        assert!(dir.join("config.json").is_file());

        files[0].file = "tokenizer.json".into();
        files[0].sha256 = "0".repeat(64);
        let failure = run(&files).pop().and_then(|event| event.failure);
        assert_eq!(
            failure.map(|f| f.kind),
            Some(TextModelFailureKind::HashMismatch)
        );
        assert!(!dir.join("tokenizer.json").exists());
    }
}

#[cfg(all(test, desktop))]
mod tests {
    use super::transcribe_wav;

    /// What the recording the app's test uses says; `STT_TEST_EXPECTED` overrides it.
    const EXPECTED: &str = "Dies ist ein Test und ich finde C++ ziemlich kompliziert.";

    /// Case, punctuation and spacing do not count: the test compares the words.
    fn words(text: &str) -> String {
        let kept: String = text
            .chars()
            .filter(|c| c.is_alphanumeric() || c.is_whitespace())
            .collect();
        kept.to_lowercase()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// Reads `STT_TEST_WAV` (the recording) and the optional `STT_LANGUAGE`; without a recording it prints SKIP and passes.
    #[test]
    fn recording_transcribes_through_the_bridge() {
        let Ok(wav) = std::env::var("STT_TEST_WAV") else {
            eprintln!("SKIP: STT_TEST_WAV is not set; record one with scripts/linux/record-test-sentence.sh");
            return;
        };
        let expected = std::env::var("STT_TEST_EXPECTED").unwrap_or_else(|_| EXPECTED.to_owned());
        let language = std::env::var("STT_LANGUAGE").ok();
        let transcript = transcribe_wav(wav, language).expect("transcribe the recording");
        assert_eq!(
            words(&transcript),
            words(&expected),
            "transcript was {transcript:?}"
        );
    }
}
