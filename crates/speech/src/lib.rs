//! CPU speech to text: a WAV reader, a resampler to 16 kHz and Whisper base on candle.

// No unsafe code, and no panic path outside the tests: the gates kataglyphis_assets uses.
#![warn(clippy::too_many_lines)]
#![forbid(unsafe_code)]
#![cfg_attr(
    not(test),
    deny(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented
    )
)]

mod error;
mod filters;
mod resample;
mod tokens;
mod transcribe;
mod wav;

use std::path::Path;

pub use error::Error;
pub use resample::{resample, WHISPER_SAMPLE_RATE};
pub use transcribe::{default_model_dir, Transcriber};
pub use wav::{read_wav, WavAudio};

/// Reads a WAV file as 16 kHz samples in -1.0..1.0, ready for `Transcriber::transcribe`.
pub fn read_wav_file_16k(path: &Path) -> Result<Vec<f32>, Error> {
    let bytes = std::fs::read(path).map_err(|source| Error::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let audio = read_wav(&bytes)?;
    Ok(resample(
        &audio.to_f32(),
        audio.sample_rate,
        WHISPER_SAMPLE_RATE,
    ))
}
