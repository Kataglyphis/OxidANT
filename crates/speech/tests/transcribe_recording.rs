//! Transcribes the recording STT_TEST_WAV points to and compares it with STT_TEST_EXPECTED.

use std::env;
use std::path::Path;

use kataglyphis_speech::{default_model_dir, read_wav_file_16k, Transcriber};

#[test]
fn recording_transcribes_to_the_expected_sentence() {
    let Some(wav) = env::var_os("STT_TEST_WAV") else {
        eprintln!("SKIP: STT_TEST_WAV is not set; record a sentence with scripts/linux/record-test-sentence.sh");
        return;
    };
    let expected = env::var("STT_TEST_EXPECTED")
        .expect("STT_TEST_EXPECTED must hold the sentence that STT_TEST_WAV says");
    let model_dir = default_model_dir().expect("model directory");
    let samples = read_wav_file_16k(Path::new(&wav)).expect("read the WAV file");
    let mut transcriber = Transcriber::from_dir(&model_dir)
        .unwrap_or_else(|err| panic!("load {}: {err}", model_dir.display()));
    let language = env::var("STT_LANGUAGE").ok();
    let transcript = transcriber
        .transcribe(&samples, language.as_deref())
        .expect("transcribe the recording");
    println!("transcript: {transcript}");
    assert_eq!(
        normalize(&transcript),
        normalize(&expected),
        "transcript was {transcript:?}"
    );
}

#[test]
fn a_clip_without_speech_has_no_words() {
    let model_dir = default_model_dir().expect("model directory");
    if !model_dir.join("model.safetensors").exists() {
        eprintln!("SKIP: no model in {}", model_dir.display());
        return;
    }
    let mut transcriber = Transcriber::from_dir(&model_dir).expect("load the model");
    let hum = |n: u16| 0.05 * (f32::from(n) * 50.0 * std::f32::consts::TAU / 16_000.0).sin();
    for clip in [vec![0.0; 48_000], (0..48_000).map(hum).collect()] {
        let transcript = transcriber.transcribe(&clip, None).expect("transcribe");
        assert_eq!(transcript, "");
    }
}

/// Case, punctuation and spacing are ignored: the test checks the words.
fn normalize(text: &str) -> String {
    let kept: String = text
        .chars()
        .filter(|c| c.is_alphanumeric() || c.is_whitespace())
        .collect();
    kept.to_lowercase()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}
