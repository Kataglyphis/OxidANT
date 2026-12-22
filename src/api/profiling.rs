//! The camera pipeline's spans and the app's load for its Profiling page. Only a debug or profile build records
//! them: a release build compiles the probes away, so [`profiling_marker`] is empty there and nothing is kept.

use kataglyphis_probes as probes;

use crate::profiling_load;

/// A stage of one camera frame's way through the core, as `kataglyphis_probes` names it.
pub enum PipelineStage {
    Capture,
    Display,
    Preprocess,
    Model,
    Postprocess,
    Publish,
}

/// One stage of one frame, in microseconds on [`profiling_clock_us`]'s clock.
pub struct StageSpan {
    pub stage: PipelineStage,
    pub start_us: f64,
    pub duration_us: f64,
    pub frame: u32,
}

impl From<probes::Span> for StageSpan {
    fn from(span: probes::Span) -> Self {
        let stage = match span.stage {
            probes::Stage::Capture => PipelineStage::Capture,
            probes::Stage::Display => PipelineStage::Display,
            probes::Stage::Preprocess => PipelineStage::Preprocess,
            probes::Stage::Model => PipelineStage::Model,
            probes::Stage::Postprocess => PipelineStage::Postprocess,
            probes::Stage::Publish => PipelineStage::Publish,
        };
        Self {
            stage,
            start_us: span.start_us,
            duration_us: span.duration_us,
            frame: u32::try_from(span.frame).unwrap_or(u32::MAX),
        }
    }
}

/// What the app, the machine and its first graphics card used at one moment; one a second while recording.
pub struct LoadSample {
    /// On [`profiling_clock_us`]'s clock, like the spans.
    pub at_us: f64,
    /// In percent of all cores together, like the machine's.
    pub app_cpu: f64,
    /// None where the system keeps it to itself, as Android does.
    pub machine_cpu: Option<f64>,
    pub app_memory_mib: f64,
    /// In percent, whoever uses the card; None without a driver that tells.
    pub gpu: Option<f64>,
    pub gpu_memory_mib: Option<f64>,
}

/// The CPU time of the app's threads of one name since the recording began.
#[derive(Clone)]
pub struct ThreadLoad {
    /// Linux keeps the first 15 characters.
    pub name: String,
    pub threads: u32,
    pub cpu_ms: f64,
    /// In percent of one core.
    pub core_share: f64,
}

/// The literal a release build must not hold, which the app's release check looks for; empty in release.
#[flutter_rust_bridge::frb(sync)]
pub fn profiling_marker() -> String {
    // black_box keeps the literal whole in the binary, where the check searches for it.
    std::hint::black_box(probes::MARKER).to_string()
}

#[flutter_rust_bridge::frb(sync)]
pub fn profiling_set_recording(recording: bool) {
    probes::set_recording(recording);
    if probes::ENABLED {
        profiling_load::set_recording(recording);
    }
}

/// Microseconds now on the spans' clock, for the app to align with its own timeline.
#[flutter_rust_bridge::frb(sync)]
pub fn profiling_clock_us() -> f64 {
    probes::clock_us()
}

/// Every span recorded since the last call.
#[flutter_rust_bridge::frb(sync)]
pub fn profiling_drain() -> Vec<StageSpan> {
    probes::drain().into_iter().map(StageSpan::from).collect()
}

/// Every load sample since the last call.
#[flutter_rust_bridge::frb(sync)]
pub fn profiling_drain_load() -> Vec<LoadSample> {
    profiling_load::drain()
}

/// The app's threads by name, the busiest first.
#[flutter_rust_bridge::frb(sync)]
pub fn profiling_threads() -> Vec<ThreadLoad> {
    profiling_load::threads()
}
