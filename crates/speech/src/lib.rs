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

#[cfg(test)]
mod tests {
    use super::*;

    /// A 16-bit PCM mono WAV file of `samples` at `rate`.
    fn wav_file(rate: u32, samples: &[i16]) -> Vec<u8> {
        let data: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        let len = u32::try_from(data.len()).unwrap();
        let mut out = b"RIFF".to_vec();
        out.extend((36 + len).to_le_bytes());
        out.extend(b"WAVEfmt ");
        out.extend(16_u32.to_le_bytes());
        out.extend([1_u16, 1].iter().flat_map(|v| v.to_le_bytes()));
        out.extend([rate, rate * 2].iter().flat_map(|v| v.to_le_bytes()));
        out.extend([2_u16, 16].iter().flat_map(|v| v.to_le_bytes()));
        out.extend(b"data");
        out.extend(len.to_le_bytes());
        out.extend(data);
        out
    }

    #[test]
    fn a_wav_file_is_read_at_16_khz() {
        let path = std::env::temp_dir().join(format!("speech-read-{}.wav", std::process::id()));
        std::fs::write(&path, wav_file(8_000, &[16_384; 800])).unwrap();
        let samples = read_wav_file_16k(&path);
        std::fs::remove_file(&path).unwrap();
        let samples = samples.unwrap();
        assert_eq!(samples.len(), 1_600, "a tenth of a second at 16 kHz");
        assert!(samples.iter().all(|s| (s - 0.5).abs() < 1e-3));
    }

    #[test]
    fn a_missing_wav_file_is_named() {
        let err = read_wav_file_16k(Path::new("/nonexistent/x.wav")).unwrap_err();
        assert!(
            matches!(&err, Error::Io { path, .. } if path.ends_with("x.wav")),
            "{err}"
        );
    }
}
