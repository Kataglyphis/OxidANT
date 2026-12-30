//! `knowledge understand`: gives each passage its point, so that a question finds what says the same in other words.

use std::process::ExitCode;
use std::sync::Arc;
use std::time::Instant;

use anyhow::Result;
use kataglyphis_knowledge::{stay_awake, Control, Knowledge};

use crate::read::{on_ctrl_c, show_progress, STOPPED};

pub fn understand(knowledge: &Knowledge) -> Result<ExitCode> {
    stay_awake(true);
    let control = Arc::new(Control::default());
    let stop = control.clone();
    on_ctrl_c(move || stop.stop())?;
    let before = knowledge.meaning()?;
    let failed: u64 = before.failed.values().sum();
    show_progress(
        &control,
        before.passages - before.understood - failed,
        "passages",
    );
    let start = Instant::now();
    let report = knowledge.understand(&control)?;
    println!(
        "{} passages in {} s, {} the model gave no point for",
        report.passages,
        start.elapsed().as_secs(),
        report.failed
    );
    Ok(ExitCode::from(if report.stopped { STOPPED } else { 0 }))
}
