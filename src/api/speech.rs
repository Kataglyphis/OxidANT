//! flutter_rust_bridge surface for speech to text: `kataglyphis_speech`'s Whisper base on the CPU, one WAV file at a time.

#[cfg(desktop)]
use std::path::Path;
#[cfg(desktop)]
use std::sync::Mutex;

#[cfg(desktop)]
use kataglyphis_speech::{default_model_dir, read_wav_file_16k, Transcriber};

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
