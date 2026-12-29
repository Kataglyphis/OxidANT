//! `knowledge read`: a parent that starts the reader again whenever a file ends it, and the reader itself.

use std::path::Path;
use std::process::{Command, ExitCode};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::{bail, Context, Result};
use kataglyphis_knowledge::{Control, Ended, Knowledge, State};

/// How the reader tells its parent why it ended. Never 1: Windows says 1 for a program somebody killed.
pub const FAILED: u8 = 9;
const STUCK: u8 = 10;
const UNREACHABLE: u8 = 11;
pub const STOPPED: u8 = 12;
/// Starts without a file less to read. A file that kills the reader needs three to be given up.
const VAIN_STARTS: u32 = 5;
const SHARE_PAUSE: Duration = Duration::from_secs(60);
const PROGRESS_EVERY: Duration = Duration::from_secs(10);

/// Runs `on_stop` at the first Ctrl+C, instead of ending the program.
pub fn on_ctrl_c(on_stop: impl FnOnce() + Send + 'static) -> Result<()> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    std::thread::spawn(move || {
        if runtime.block_on(tokio::signal::ctrl_c()).is_ok() {
            on_stop();
        }
    });
    Ok(())
}

/// Files that still wait in sources the user approved.
fn waiting(knowledge: &Knowledge) -> Result<u64> {
    let status = knowledge.status()?;
    let approved = status.iter().filter(|status| status.source.approved);
    let counts = approved.flat_map(|status| &status.counts);
    Ok(counts
        .filter(|count| count.state == State::Waiting)
        .map(|count| count.files)
        .sum())
}

pub fn supervise(dir: &Path) -> Result<ExitCode> {
    let stopped = Arc::new(AtomicBool::new(false));
    // The reader gets the same Ctrl+C and ends cleanly; this program only has to wait for it.
    let seen = stopped.clone();
    on_ctrl_c(move || seen.store(true, Ordering::SeqCst))?;
    let program = std::env::current_exe().context("this program does not find itself")?;
    let (mut left, mut vain) = (u64::MAX, 0);
    loop {
        let mut reader = Command::new(&program);
        reader
            .arg("--index")
            .arg(dir)
            .args(["read", "--in-process"]);
        be_modest(&mut reader);
        let code = reader.status().context("the reader does not start")?.code();
        let now = waiting(&Knowledge::open(dir)?)?;
        vain = if now < left { 0 } else { vain + 1 };
        left = now;
        match code.and_then(|code| u8::try_from(code).ok()) {
            Some(0) => return Ok(ExitCode::SUCCESS),
            Some(FAILED) => return Ok(ExitCode::FAILURE),
            Some(STOPPED) => return Ok(ExitCode::from(STOPPED)),
            _ if stopped.load(Ordering::SeqCst) => return Ok(ExitCode::from(STOPPED)),
            Some(UNREACHABLE) => {
                eprintln!("a folder cannot be reached; {left} files wait, next try in a minute");
                vain = 0;
                let start = Instant::now();
                while start.elapsed() < SHARE_PAUSE && !stopped.load(Ordering::SeqCst) {
                    std::thread::sleep(Duration::from_millis(200));
                }
            }
            _ if vain >= VAIN_STARTS => {
                bail!("the reader ended {vain} times without reading a file")
            }
            Some(STUCK) => eprintln!("too many files hang; starting again, {left} files wait"),
            _ => eprintln!("the reader was ended; starting again, {left} files wait"),
        }
    }
}

/// Below everything else on the computer: the family works on it while it reads.
#[cfg(windows)]
fn be_modest(reader: &mut Command) {
    use std::os::windows::process::CommandExt;
    const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x4000;
    reader.creation_flags(BELOW_NORMAL_PRIORITY_CLASS);
}

#[cfg(not(windows))]
fn be_modest(_: &mut Command) {}

/// No sleep while this thread lives; the screen may still go dark.
#[cfg(windows)]
pub fn stay_awake() {
    use windows_sys::Win32::System::Power::{
        SetThreadExecutionState, ES_CONTINUOUS, ES_SYSTEM_REQUIRED,
    };
    // SAFETY: takes flags only and touches no memory of ours.
    unsafe { SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED) };
}

#[cfg(not(windows))]
pub fn stay_awake() {}

/// The numbers only: a file's name is nobody's business in a log.
pub fn show_progress(control: &Arc<Control>, left: u64, what: &'static str) {
    let control = Arc::downgrade(control);
    let start = Instant::now();
    std::thread::spawn(move || {
        while let Some(control) = control.upgrade() {
            let seen = control.seen();
            drop(control);
            if seen > 0 {
                let speed = seen as f64 / start.elapsed().as_secs_f64();
                eprintln!("{seen} of {left} {what}, {speed:.1} per second");
            }
            std::thread::sleep(PROGRESS_EVERY);
        }
    });
}

pub fn in_process(knowledge: &Knowledge) -> Result<ExitCode> {
    stay_awake();
    let control = Arc::new(Control::default());
    let stop = control.clone();
    on_ctrl_c(move || stop.stop())?;
    show_progress(&control, waiting(knowledge)?, "files");
    let start = Instant::now();
    let report = knowledge.read(&control)?;
    println!(
        "{} files in {} s: {} pages new, {} files known before, {} errors, {} left waiting",
        report.files,
        start.elapsed().as_secs(),
        report.pages,
        report.known,
        report.errors,
        report.left_waiting
    );
    // Exiting frees the threads that hang; nothing else can.
    std::process::exit(i32::from(match report.ended {
        Ended::Stopped => STOPPED,
        Ended::Stuck => STUCK,
        Ended::Done if !report.unreachable.is_empty() => UNREACHABLE,
        Ended::Done => 0,
    }));
}
