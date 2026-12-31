use std::fmt;
use std::path::PathBuf;

/// What the speech crate refuses, with the path or the format it was given.
#[derive(Debug)]
pub enum Error {
    /// The file could not be read.
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    /// The bytes are not a WAVE file this reader can parse; the reason names the part.
    Wav(&'static str),
    /// A WAVE file that is not 16-bit PCM mono.
    Format {
        format: u16,
        channels: u16,
        bits: u16,
    },
    /// The model files cannot be read or loaded.
    Model(String),
    /// Inference failed on the samples.
    Transcribe(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => write!(f, "cannot read {}: {source}", path.display()),
            Self::Wav(reason) => write!(f, "not a WAV file this reader parses: {reason}"),
            Self::Format { format, channels, bits } => write!(
                f,
                "WAV format tag {format}, {channels} channel(s), {bits}-bit: only 16-bit PCM mono is read"
            ),
            Self::Model(reason) => write!(f, "model: {reason}"),
            Self::Transcribe(reason) => write!(f, "transcription failed: {reason}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

impl From<candle_core::Error> for Error {
    fn from(err: candle_core::Error) -> Self {
        Self::Transcribe(err.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_refusal_names_what_went_wrong() {
        let cases = [
            (Error::Wav("no data chunk"), "no data chunk"),
            (
                Error::Format {
                    format: 3,
                    channels: 2,
                    bits: 32,
                },
                "only 16-bit PCM mono",
            ),
            (Error::Model("missing".to_owned()), "model: missing"),
            (
                Error::Transcribe("boom".to_owned()),
                "transcription failed: boom",
            ),
            (
                Error::Io {
                    path: "x.wav".into(),
                    source: std::io::Error::other("gone"),
                },
                "cannot read x.wav: gone",
            ),
        ];
        for (err, text) in cases {
            assert!(err.to_string().contains(text), "{err}");
        }
    }

    #[test]
    fn only_a_file_error_has_a_source() {
        use std::error::Error as _;
        let io = Error::Io {
            path: "x.wav".into(),
            source: std::io::Error::other("gone"),
        };
        assert_eq!(
            io.source().map(ToString::to_string).as_deref(),
            Some("gone")
        );
        assert!(Error::Wav("no data chunk").source().is_none());
    }

    #[test]
    fn a_failed_tensor_operation_is_a_failed_transcription() {
        let err = Error::from(candle_core::Error::Msg("shape mismatch".to_owned()));
        assert!(
            matches!(&err, Error::Transcribe(reason) if reason.contains("shape mismatch")),
            "{err}"
        );
    }
}
