//! Whisper base on candle: the log-mel front end, language detection and greedy decoding.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use candle_core::{DType, Device, IndexOp, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::whisper::audio;
use candle_transformers::models::whisper::model::Whisper;
use candle_transformers::models::whisper::{
    Config, EOT_TOKEN, NO_SPEECH_TOKENS, NO_TIMESTAMPS_TOKEN, N_FFT, N_FRAMES, N_SAMPLES,
    SAMPLE_RATE, SOT_TOKEN, TRANSCRIBE_TOKEN,
};

use crate::filters::mel_filters;
use crate::tokens::Tokens;
use crate::Error;

/// The directory under the cache root that holds the three model files.
const MODEL_SUBDIR: &str = "kataglyphis/whisper/base";

/// A window that has no speech with more than this probability stays empty.
const NO_SPEECH: f32 = 0.6;

/// A loaded Whisper model; load it once and transcribe as often as needed.
pub struct Transcriber {
    model: Whisper,
    config: Config,
    tokens: Tokens,
    filters: Vec<f32>,
    suppress: Vec<f32>,
    device: Device,
}

impl Transcriber {
    /// Builds the model from safetensors weights and the text of config.json and tokenizer.json.
    pub fn new(weights: Vec<u8>, config_json: &str, tokenizer_json: &str) -> Result<Self, Error> {
        let config: Config = serde_json::from_str(config_json)
            .map_err(|err| Error::Model(format!("config.json: {err}")))?;
        let tokens = Tokens::parse(tokenizer_json)?;
        let device = Device::Cpu;
        let vb = VarBuilder::from_buffered_safetensors(weights, DType::F32, &device)
            .map_err(|err| Error::Model(format!("model.safetensors: {err}")))?;
        let model = Whisper::load(&vb, config.clone())
            .map_err(|err| Error::Model(format!("model.safetensors: {err}")))?;
        let filters = mel_filters(config.num_mel_bins, N_FFT, SAMPLE_RATE);
        let mut suppress = vec![0.0_f32; config.vocab_size];
        for &id in &config.suppress_tokens {
            if let Some(score) = suppress.get_mut(id as usize) {
                *score = f32::NEG_INFINITY;
            }
        }
        Ok(Self {
            model,
            config,
            tokens,
            filters,
            suppress,
            device,
        })
    }

    /// Loads `model.safetensors`, `config.json` and `tokenizer.json` from a directory.
    pub fn from_dir(dir: &Path) -> Result<Self, Error> {
        let weights = read_file(&dir.join("model.safetensors"))?;
        let config = read_text(&dir.join("config.json"))?;
        let tokenizer = read_text(&dir.join("tokenizer.json"))?;
        Self::new(weights, &config, &tokenizer)
    }

    /// Transcribes 16 kHz samples in 30-second windows; `None` for `language` detects it.
    pub fn transcribe(&mut self, samples: &[f32], language: Option<&str>) -> Result<String, Error> {
        let mut pieces = Vec::new();
        for window in samples.chunks(N_SAMPLES) {
            let mel = self.log_mel(window)?;
            let audio = self.model.encoder.forward(&mel, true)?;
            let sot = self.special(SOT_TOKEN)?;
            let first = self.next_logits(&audio, &[sot], true)?;
            // Whisper makes up words for a window without speech, such as a muted microphone.
            if self.no_speech(&first) > NO_SPEECH {
                continue;
            }
            let language = self.language_token(&first, language)?;
            pieces.push(self.decode(&audio, language)?);
        }
        Ok(pieces
            .join(" ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" "))
    }

    /// The 80 log-mel rows of one window, zero-padded to 30 s and cut to Whisper's 3000 frames.
    fn log_mel(&self, window: &[f32]) -> Result<Tensor, Error> {
        let mut padded = window.to_vec();
        padded.resize(N_SAMPLES, 0.0);
        let n_mels = self.config.num_mel_bins;
        let values = audio::pcm_to_mel(&self.config, padded.as_slice(), self.filters.as_slice());
        let frames = values.len().checked_div(n_mels).unwrap_or(0);
        let mel =
            Tensor::from_vec(values, (n_mels, frames), &self.device)?.narrow(1, 0, N_FRAMES)?;
        Ok(mel.unsqueeze(0)?)
    }

    /// How likely the window has no speech, from the scores `first` after `<|sot|>`.
    fn no_speech(&self, first: &[f32]) -> f32 {
        let id = NO_SPEECH_TOKENS
            .iter()
            .find_map(|token| self.tokens.special(token));
        probability(first, id)
    }

    /// The token of the language `code`, or of the one that `first`, the scores after `<|sot|>`, prefers.
    fn language_token(&self, first: &[f32], code: Option<&str>) -> Result<u32, Error> {
        if let Some(code) = code {
            return self
                .tokens
                .special(&format!("<|{code}|>"))
                .ok_or_else(|| Error::Transcribe(format!("the model has no language `{code}`")));
        }
        let score = |id: &u32| {
            first
                .get(*id as usize)
                .copied()
                .unwrap_or(f32::NEG_INFINITY)
        };
        self.tokens
            .language_ids()
            .into_iter()
            .max_by(|a, b| score(a).total_cmp(&score(b)))
            .ok_or_else(|| {
                Error::Model(
                    "tokenizer.json has no language tokens: only multilingual models".to_owned(),
                )
            })
    }

    /// Greedy decoding after the prompt `<|sot|><|language|><|transcribe|><|notimestamps|>`.
    fn decode(&mut self, audio: &Tensor, language: u32) -> Result<String, Error> {
        let eot = self.special(EOT_TOKEN)?;
        let prompt = [
            self.special(SOT_TOKEN)?,
            language,
            self.special(TRANSCRIBE_TOKEN)?,
            self.special(NO_TIMESTAMPS_TOKEN)?,
        ];
        let mut tokens = prompt.to_vec();
        while tokens.len() < self.config.max_target_positions {
            let flush = tokens.len() == prompt.len();
            let logits = self.next_logits(audio, &tokens, flush)?;
            let Some(next) = best_token(&logits, &self.suppress) else {
                break;
            };
            tokens.push(next);
            if next == eot {
                break;
            }
        }
        Ok(self.tokens.decode(&tokens[prompt.len()..]))
    }

    /// The decoder's scores for the token after `tokens`; `flush` starts a new cache.
    fn next_logits(
        &mut self,
        audio: &Tensor,
        tokens: &[u32],
        flush: bool,
    ) -> Result<Vec<f32>, Error> {
        let input = Tensor::new(tokens, &self.device)?.unsqueeze(0)?;
        let ys = self.model.decoder.forward(&input, audio, flush)?;
        let (_, seq, _) = ys.dims3()?;
        let last = self.model.decoder.final_linear(&ys.i((..1, seq - 1..))?)?;
        Ok(last.i(0)?.i(0)?.to_vec1::<f32>()?)
    }

    fn special(&self, content: &str) -> Result<u32, Error> {
        self.tokens
            .special(content)
            .ok_or_else(|| Error::Model(format!("tokenizer.json has no {content}")))
    }
}

/// The softmax of `scores` at `id`; zero for a token the model does not have.
fn probability(scores: &[f32], id: Option<u32>) -> f32 {
    let Some(&score) = id.and_then(|id| scores.get(id as usize)) else {
        return 0.0;
    };
    let best = scores.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let sum: f32 = scores.iter().map(|other| (other - best).exp()).sum();
    (score - best).exp() / sum
}

/// The highest-scoring token, with the suppressed tokens' -infinity added in.
fn best_token(logits: &[f32], suppress: &[f32]) -> Option<u32> {
    logits
        .iter()
        .zip(suppress)
        .map(|(score, penalty)| score + penalty)
        .enumerate()
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .and_then(|(id, _)| u32::try_from(id).ok())
}

/// The directory with the model files: `STT_MODEL_DIR`, else the cache path the README names.
pub fn default_model_dir() -> Result<PathBuf, Error> {
    model_dir_from(
        std::env::var_os("STT_MODEL_DIR"),
        std::env::var_os("XDG_CACHE_HOME"),
        std::env::var_os("HOME"),
        std::env::var_os("LOCALAPPDATA"),
    )
}

fn model_dir_from(
    model_dir: Option<OsString>,
    cache_home: Option<OsString>,
    home: Option<OsString>,
    local_app_data: Option<OsString>,
) -> Result<PathBuf, Error> {
    if let Some(dir) = model_dir {
        return Ok(PathBuf::from(dir));
    }
    cache_home
        .map(PathBuf::from)
        .or_else(|| home.map(|home| PathBuf::from(home).join(".cache")))
        // Windows sets neither of the two outside a Unix shell.
        .or_else(|| local_app_data.map(PathBuf::from))
        .map(|cache| cache.join(MODEL_SUBDIR))
        .ok_or_else(|| {
            Error::Model(
                "set STT_MODEL_DIR: none of XDG_CACHE_HOME, HOME and LOCALAPPDATA is set"
                    .to_owned(),
            )
        })
}

fn read_file(path: &Path) -> Result<Vec<u8>, Error> {
    std::fs::read(path).map_err(|source| Error::Io {
        path: path.to_path_buf(),
        source,
    })
}

fn read_text(path: &Path) -> Result<String, Error> {
    std::fs::read_to_string(path).map_err(|source| Error::Io {
        path: path.to_path_buf(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn os(text: &str) -> Option<OsString> {
        Some(OsString::from(text))
    }

    #[test]
    fn the_model_dir_comes_from_the_environment_in_order() {
        let at_cache = PathBuf::from("/cache").join(MODEL_SUBDIR);
        let at_home = PathBuf::from("/home/u/.cache").join(MODEL_SUBDIR);
        let at_local = PathBuf::from("/local").join(MODEL_SUBDIR);
        let (cache, home, local) = (os("/cache"), os("/home/u"), os("/local"));
        let found = |model, cache: &Option<_>, home: &Option<_>, local: &Option<_>| {
            model_dir_from(model, cache.clone(), home.clone(), local.clone())
        };
        let named = found(os("/m"), &cache, &home, &local).unwrap();
        assert_eq!(named, PathBuf::from("/m"));
        assert_eq!(found(None, &cache, &home, &local).unwrap(), at_cache);
        assert_eq!(found(None, &None, &home, &local).unwrap(), at_home);
        assert_eq!(found(None, &None, &None, &local).unwrap(), at_local);
        assert!(matches!(
            found(None, &None, &None, &None),
            Err(Error::Model(_))
        ));
    }

    #[test]
    fn a_probability_is_the_share_of_all_scores() {
        let scores = [0.0, f32::ln(3.0), f32::NEG_INFINITY];
        assert!((probability(&scores, Some(1)) - 0.75).abs() < 1e-6);
        assert!(probability(&scores, Some(2)) < 1e-6);
        assert_eq!(probability(&scores, Some(9)).to_bits(), 0);
        assert_eq!(probability(&scores, None).to_bits(), 0);
    }

    #[test]
    fn suppressed_tokens_never_win() {
        assert_eq!(
            best_token(&[0.1, 0.9, 0.5], &[0.0, f32::NEG_INFINITY, 0.0]),
            Some(2)
        );
        assert_eq!(best_token(&[], &[]), None);
    }

    #[test]
    fn a_missing_model_directory_is_an_io_error() {
        let missing = Path::new("/nonexistent/kataglyphis/whisper/base");
        assert!(matches!(
            Transcriber::from_dir(missing),
            Err(Error::Io { .. })
        ));
    }

    #[test]
    fn a_config_that_is_not_whisper_is_refused() {
        let refused = Transcriber::new(vec![0; 8], "{}", "{}");
        assert!(matches!(refused, Err(Error::Model(_))));
    }
}
