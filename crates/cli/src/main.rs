// The owner's hard gate on function size; clippy.toml holds the limit.
#![warn(clippy::too_many_lines)]

// src/main.rs — Thin CLI driver.  All logic lives in the library crate.

/// Floor for the resource logging interval in milliseconds, against excessive logging overhead.
const MIN_RESOURCE_LOG_INTERVAL_MS: u64 = 100;
use anyhow::Result;
use clap::Parser;
use log::info;

mod cli;
mod text;

use cli::{Cli, Commands};
use oxidant::{logging, resource_monitor, utils};

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    logging::init_logger();

    let _resource_monitor = start_resource_monitor(&cli);

    match cli.command {
        Commands::Read { path } => {
            info!("Reading file: {}", path.display());
            let content = utils::read_file(&path).await?;
            println!("{}", content);
        }
        Commands::Stats { path } => {
            let stats = utils::file_stats(&path).await?;
            println!(
                "Lines: {}, Words: {}, Bytes: {}",
                stats.lines, stats.words, stats.bytes
            );
        }
        Commands::Gui { backend } => {
            kataglyphis_gui::gui_wgpu::run_with_backend(&backend)?;
        }
        #[cfg(target_os = "linux")]
        Commands::GuiGtk => {
            let code = kataglyphis_gui::gui::run()?;
            anyhow::ensure!(code == 0.into(), "GTK application exited with {code:?}");
        }
        #[cfg(any(target_os = "linux", windows))]
        Commands::OnnxRuntime => {
            let path = oxidant::ort_runtime::ensure_ort_loaded()?;
            println!("ONNX Runtime: {}", path.display());
        }
        #[cfg(any(target_os = "linux", windows))]
        Commands::OnnxCheck { profile } => onnx_check(profile.as_deref())?,
        #[cfg(any(target_os = "linux", windows))]
        Commands::OnnxDetect {
            image,
            output,
            profile: Some(profile),
            repeat_output,
            tract: false,
        } => {
            oxidant::detector_profile::run(&image, &output, &profile, repeat_output.as_deref())?;
        }
        #[cfg(any(target_os = "linux", windows))]
        Commands::OnnxDetect { image, output, .. } => {
            oxidant::detector_profile::run_tract(&image, &output)?;
        }
        #[cfg(any(target_os = "linux", windows))]
        Commands::DetectLatency { image, runs } => {
            println!(
                "{}",
                oxidant::detector_profile::latency_json(&image, usize::from(runs))?
            );
        }
        Commands::MediaCheck => {
            print!("{}", kataglyphis_gui::gui_wgpu::media_check()?);
        }
        Commands::Chat(args) => text::chat(args)?,
        Commands::Embed {
            texts,
            model_dir,
            provider,
            endpoint,
        } => text::embed(texts, model_dir, provider, endpoint)?,
    }
    Ok(())
}

/// The `--resource-log` sampler, kept alive for the whole run; `None` without the flag.
fn start_resource_monitor(cli: &Cli) -> Option<resource_monitor::ResourceMonitor> {
    cli.resource_log.then(|| {
        resource_monitor::ResourceMonitor::start(resource_monitor::ResourceMonitorConfig {
            interval: std::time::Duration::from_millis(
                cli.resource_log_interval_ms
                    .max(MIN_RESOURCE_LOG_INTERVAL_MS),
            ),
            log_file: cli.resource_log_file.clone(),
            include_gpu: cli.resource_log_gpu,
        })
    })
}

/// One ONNX Runtime inference on a blank 64x64 frame, profiled to `profile` when it names a prefix.
#[cfg(any(target_os = "linux", windows))]
fn onnx_check(profile: Option<&std::path::Path>) -> Result<()> {
    let model = oxidant::person_detection::resolve_model_path(None);
    let mut detector = match profile {
        Some(prefix) => {
            oxidant::person_detection::PersonDetector::with_ort_profiling(&model, prefix, None)?
        }
        None => oxidant::person_detection::PersonDetector::with_backend(&model, Some("ort"))?,
    };
    let detections = detector.infer_rgba(&[0; 64 * 64 * 4], 64, 64, 0.5, None)?;
    println!("ONNX inference completed ({} detections)", detections.len());
    if profile.is_some() {
        println!("ONNX profile: {}", detector.end_ort_profiling()?);
    }
    Ok(())
}
