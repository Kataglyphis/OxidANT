//! Prints the transcript of a WAV file, transcribed by Whisper base on the CPU.

use std::path::PathBuf;

use anyhow::Context;
use clap::Parser;
use kataglyphis_speech::{default_model_dir, read_wav_file_16k, Transcriber};

/// Transcribes a 16-bit PCM mono WAV file with Whisper base on the CPU and prints the text.
#[derive(Parser)]
struct Cli {
    /// The WAV file; any sample rate, resampled to 16 kHz.
    wav: PathBuf,
    /// The directory with model.safetensors, config.json and tokenizer.json; defaults to the cache.
    #[arg(long)]
    model_dir: Option<PathBuf>,
    /// A language code such as `en` or `de`; left out, Whisper detects it.
    #[arg(long)]
    language: Option<String>,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let model_dir = match cli.model_dir {
        Some(dir) => dir,
        None => default_model_dir()?,
    };
    let samples =
        read_wav_file_16k(&cli.wav).with_context(|| format!("reading {}", cli.wav.display()))?;
    let mut transcriber = Transcriber::from_dir(&model_dir)?;
    let text = transcriber.transcribe(&samples, cli.language.as_deref())?;
    println!("{text}");
    Ok(())
}
