//! What each operator of the detector costs, for the app's Profiling page: ONNX Runtime's profile of a second session.

use std::borrow::Cow;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use anyhow::{ensure, Context, Result};
use serde::Deserialize;

use crate::api::profiling::{NodeLoad, OperatorLoad, OperatorProfile};
use crate::person_detection::{model_file_name, resolve_model_path, PersonDetector};

/// They allocate and pack the weights, so they run but do not count.
const WARM_UP_RUNS: usize = 3;
const COUNTED_RUNS: usize = 20;
/// After this no further run starts, for a machine that needs seconds for one.
const LONGEST: Duration = Duration::from_secs(5);
const SLOWEST_NODES: usize = 10;

/// Runs the model on a blank frame. A camera session goes on meanwhile and shares the cores with this one.
pub(crate) fn measure(model_path: &str, device: Option<&str>) -> Result<OperatorProfile> {
    let model_path = resolve_model_path(Some(model_path));
    // An app cannot write to the temporary folder of an Android before 13, but it owns its model's.
    let parent = match Path::new(&model_path).parent() {
        Some(folder) if cfg!(target_os = "android") => folder.to_path_buf(),
        _ => std::env::temp_dir(),
    };
    measure_in(&parent, &model_path, device)
}

fn measure_in(parent: &Path, model_path: &str, device: Option<&str>) -> Result<OperatorProfile> {
    // Declared before the detector, so ONNX Runtime has closed its file when the folder goes.
    let scratch = Scratch::new(parent)?;
    let mut detector =
        PersonDetector::with_ort_profiling(model_path, &scratch.0.join("profile"), device)?;
    let ran = run(&mut detector);
    // Ended before an error of the runs returns: ONNX Runtime writes its file either way.
    let file = detector.end_ort_profiling()?;
    let profile = std::fs::read(&file).with_context(|| format!("cannot read {file}"));
    ran?;
    Ok(OperatorProfile {
        model: model_file_name(model_path),
        provider: detector.execution_provider().to_owned(),
        ..read(&profile?)?
    })
}

/// A folder for one measurement. A session that fails to start leaves its file and never names it, so the folder goes.
struct Scratch(PathBuf);

impl Scratch {
    fn new(parent: &Path) -> Result<Self> {
        static TAKEN: AtomicU32 = AtomicU32::new(0);
        let number = TAKEN.fetch_add(1, Ordering::Relaxed);
        let path = parent.join(format!("oxidant-operators-{}-{number}", std::process::id()));
        std::fs::create_dir_all(&path)
            .with_context(|| format!("cannot create {}", path.display()))?;
        Ok(Self(path))
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_dir_all(&self.0) {
            log::warn!("cannot remove {}: {error}", self.0.display());
        }
    }
}

fn run(detector: &mut PersonDetector) -> Result<()> {
    const SIDE: u32 = 64;
    let blank = [0; (SIDE * SIDE * 4) as usize];
    let started = Instant::now();
    for run in 0..WARM_UP_RUNS + COUNTED_RUNS {
        if run > WARM_UP_RUNS && started.elapsed() > LONGEST {
            break;
        }
        detector.infer_rgba(&blank, SIDE, SIDE, 0.5, None)?;
    }
    Ok(())
}

/// One entry of ONNX Runtime's profile, a Chrome trace; times are microseconds.
#[derive(Deserialize)]
struct Event<'a> {
    #[serde(borrow, default)]
    name: Cow<'a, str>,
    #[serde(default)]
    ts: f64,
    #[serde(default)]
    dur: f64,
    #[serde(borrow, default)]
    args: Args<'a>,
}

#[derive(Default, Deserialize)]
struct Args<'a> {
    #[serde(borrow, default)]
    op_name: Cow<'a, str>,
    #[serde(borrow, default)]
    provider: Cow<'a, str>,
}

/// The counted runs of a profile, per run; its model and provider are the caller's to name.
fn read(profile: &[u8]) -> Result<OperatorProfile> {
    let events: Vec<Event> =
        serde_json::from_slice(profile).context("ONNX Runtime's profile does not parse")?;
    let mut runs: Vec<&Event> = events.iter().filter(|e| e.name == "model_run").collect();
    runs.sort_by(|a, b| a.ts.total_cmp(&b.ts));
    let counted = runs.get(WARM_UP_RUNS..).unwrap_or_default();
    ensure!(
        !counted.is_empty(),
        "ONNX Runtime's profile holds only {} runs",
        runs.len()
    );
    let count = counted.len() as f64;

    let mut operators: HashMap<(&str, &str), (f64, f64)> = HashMap::new();
    let mut nodes: HashMap<&str, (&str, f64)> = HashMap::new();
    for event in events.iter().filter(|e| e.ts >= counted[0].ts) {
        let Some(node) = event.name.strip_suffix("_kernel_time") else {
            continue;
        };
        let kind = event.args.op_name.as_ref();
        let (calls, us) = operators
            .entry((kind, event.args.provider.as_ref()))
            .or_default();
        *calls += 1.0;
        *us += event.dur;
        nodes.entry(node).or_insert((kind, 0.0)).1 += event.dur;
    }

    let mut operators: Vec<_> = operators
        .into_iter()
        .map(|((kind, provider), (calls, us))| OperatorLoad {
            kind: kind.to_owned(),
            provider: provider.to_owned(),
            calls: (calls / count).round() as u32,
            time_us: us / count,
        })
        .collect();
    operators.sort_by(|a, b| b.time_us.total_cmp(&a.time_us));
    let mut slowest: Vec<_> = nodes
        .into_iter()
        .map(|(name, (kind, us))| NodeLoad {
            name: name.to_owned(),
            kind: kind.to_owned(),
            time_us: us / count,
        })
        .collect();
    slowest.sort_by(|a, b| b.time_us.total_cmp(&a.time_us));
    slowest.truncate(SLOWEST_NODES);
    Ok(OperatorProfile {
        model: String::new(),
        provider: String::new(),
        runs: u32::try_from(counted.len()).unwrap_or(u32::MAX),
        run_us: counted.iter().map(|run| run.dur).sum::<f64>() / count,
        operators,
        slowest,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(
        cat: &str,
        name: &str,
        ts: u32,
        dur: u32,
        args: serde_json::Value,
    ) -> serde_json::Value {
        serde_json::json!({
            "cat": cat, "pid": 1, "tid": 1, "dur": dur, "ts": ts, "ph": "X", "name": name, "args": args,
        })
    }

    /// A profile of `runs` runs, 1000 µs apart; the warm-up runs take ten times as long.
    fn profile(runs: usize) -> Vec<u8> {
        let mut events = vec![event(
            "Session",
            "session_initialization",
            0,
            900,
            serde_json::json!({}),
        )];
        for run in 0..runs {
            let start = 1000 * (run as u32 + 1);
            let slow = if run < WARM_UP_RUNS { 10 } else { 1 };
            for (at, name, operator, dur) in [
                (10, "/stem/Conv", "Conv", 40),
                (60, "/head/Conv", "Conv", 10),
                (75, "/head/MatMul", "MatMul", 20 + run as u32 % 2 * 2),
            ] {
                events.push(event(
                    "Node",
                    &format!("{name}_kernel_time"),
                    start + at,
                    slow * dur,
                    serde_json::json!({ "op_name": operator, "provider": "CPUExecutionProvider", "node_index": "3" }),
                ));
            }
            // ONNX Runtime writes a run after its nodes.
            events.push(event(
                "Session",
                "model_run",
                start,
                slow * 100,
                serde_json::json!({}),
            ));
        }
        serde_json::to_vec(&events).unwrap()
    }

    #[test]
    fn the_counted_runs_give_the_time_per_run_of_each_operator_and_node() {
        let measured = read(&profile(WARM_UP_RUNS + 2)).unwrap();
        assert_eq!((measured.runs, measured.run_us), (2, 100.0));
        let operators: Vec<_> = measured
            .operators
            .iter()
            .map(|o| (o.kind.as_str(), o.provider.as_str(), o.calls, o.time_us))
            .collect();
        let cpu = "CPUExecutionProvider";
        assert_eq!(
            operators,
            [("Conv", cpu, 2, 50.0), ("MatMul", cpu, 1, 21.0)]
        );
        let slowest: Vec<_> = measured
            .slowest
            .iter()
            .map(|n| (n.name.as_str(), n.kind.as_str(), n.time_us))
            .collect();
        assert_eq!(
            slowest,
            [
                ("/stem/Conv", "Conv", 40.0),
                ("/head/MatMul", "MatMul", 21.0),
                ("/head/Conv", "Conv", 10.0),
            ]
        );
    }

    #[test]
    fn a_profile_of_warm_up_runs_alone_and_one_that_is_no_json_are_errors() {
        let error = read(&profile(WARM_UP_RUNS)).err().unwrap().to_string();
        assert!(error.contains("only 3 runs"), "{error}");
        let error = read(b"[{").err().unwrap().to_string();
        assert!(error.contains("does not parse"), "{error}");
    }

    #[test]
    fn the_real_model_spends_its_run_in_its_operators_and_leaves_no_file() {
        let model = resolve_model_path(None);
        if !std::path::Path::new(&model).is_file() {
            let required = std::env::var("KATAGLYPHIS_REQUIRE_MODEL").as_deref() == Ok("1");
            assert!(
                !required,
                "no model at {model}: scripts/linux/fetch-models.sh fetches it"
            );
            eprintln!("SKIP: no model at {model}");
            return;
        }
        let _turn = crate::model_turn();
        let parent = tempfile::tempdir().unwrap();
        let measured = measure_in(parent.path(), &model, Some("cpu")).unwrap();
        assert_eq!(measured.model, model_file_name(&model));
        assert_eq!(measured.provider, "cpu");
        assert!((1..=COUNTED_RUNS as u32).contains(&measured.runs));
        let conv = measured.operators.iter().find(|o| o.kind == "Conv");
        let conv = conv.expect("a detector convolves");
        assert!(conv.calls > 1 && conv.time_us > 0.0);
        assert_eq!(conv.provider, "CPUExecutionProvider");
        assert_eq!(measured.slowest.len(), SLOWEST_NODES);

        let inside: f64 = measured.operators.iter().map(|o| o.time_us).sum();
        let share = inside / measured.run_us;
        assert!((0.5..=1.01).contains(&share), "{share} of the run");
        for operator in &measured.operators {
            eprintln!(
                "{:>9.0} us  {:>4} x {} ({})",
                operator.time_us, operator.calls, operator.kind, operator.provider
            );
        }
        eprintln!(
            "{:>9.0} us  the run, {} counted",
            measured.run_us, measured.runs
        );

        assert_eq!(std::fs::read_dir(parent.path()).unwrap().count(), 0);
    }

    #[test]
    fn a_model_that_does_not_load_leaves_no_file_either() {
        let parent = tempfile::tempdir().unwrap();
        let model = tempfile::NamedTempFile::new().unwrap();
        std::fs::write(model.path(), b"no model").unwrap();
        let _turn = crate::model_turn();
        assert!(measure_in(parent.path(), model.path().to_str().unwrap(), Some("cpu")).is_err());
        assert_eq!(std::fs::read_dir(parent.path()).unwrap().count(), 0);
    }

    #[test]
    fn a_model_that_is_missing_is_named() {
        let error = measure("/no/such/model.onnx", None).err().unwrap();
        assert!(
            format!("{error:#}").contains("/no/such/model.onnx"),
            "{error:#}"
        );
    }
}
