//! `auto`: every device that loads runs the model on an empty picture once, and the fastest is kept.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use anyhow::Result;

/// A first run compiles shaders and fills caches, so these are not timed.
const WARM_UP_RUNS: usize = 3;
const TIMED_RUNS: usize = 5;
/// A device this slow has lost already; its remaining runs would only delay the start.
const LONG_ENOUGH: Duration = Duration::from_secs(3);

/// The last answer, good while `key` (the model, ONNX Runtime, the version and the cards) stays the same.
pub(super) struct Kept {
    /// `None` on a system without a place for it: each start then measures.
    pub(super) file: Option<PathBuf>,
    pub(super) key: String,
}

impl Kept {
    fn read(&self) -> Option<String> {
        let text = std::fs::read_to_string(self.file.as_ref()?).ok()?;
        let (key, name) = text.split_once('\n')?;
        (key == self.key).then(|| name.trim().to_owned())
    }

    fn write(&self, name: &str) {
        let Some(file) = &self.file else { return };
        let written = file
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(file, format!("{}\n{name}\n", self.key)));
        if let Err(err) = written {
            log::warn!(
                "the fastest device is not kept in {}: {err}",
                file.display()
            );
        }
    }
}

/// Loads the fastest of `names`, the CPU last among them, and says which it is.
/// A device that does not load or run is left out; without any other the CPU needs no timing.
pub(super) fn fastest<T>(
    names: &[&str],
    kept: &Kept,
    mut load: impl FnMut(usize) -> Result<T>,
    mut time: impl FnMut(&mut T) -> Result<Duration>,
) -> Result<(T, usize)> {
    let cpu = names.len() - 1;
    if let Some(index) = kept
        .read()
        .and_then(|name| names.iter().position(|known| *known == name))
    {
        match load(index) {
            Ok(loaded) => return Ok((loaded, index)),
            Err(err) if index == cpu => return Err(err),
            Err(err) => log::warn!("ORT {} ran before and fails now: {err:#}", names[index]),
        }
    }
    let mut best: Option<(T, usize, Duration)> = None;
    for (index, name) in names.iter().enumerate() {
        if index == cpu && best.is_none() {
            break;
        }
        let measured = load(index).and_then(|mut loaded| {
            let took = time(&mut loaded)?;
            Ok((loaded, took))
        });
        match measured {
            Ok((loaded, took)) => {
                log::info!("ORT {name} takes {:.1} ms a run", took.as_secs_f64() * 1e3);
                if best.as_ref().is_none_or(|(_, _, least)| took < *least) {
                    best = Some((loaded, index, took));
                }
            }
            Err(err) => log::warn!("ORT {name} failed: {err:#}"),
        }
    }
    let Some((loaded, index, _)) = best else {
        return Ok((load(cpu)?, cpu));
    };
    kept.write(names[index]);
    Ok((loaded, index))
}

/// The first of `names` that loads, the CPU last among them: for a system where timing costs more than it can win.
pub(super) fn first_that_loads<T>(
    names: &[&str],
    mut load: impl FnMut(usize) -> Result<T>,
) -> Result<(T, usize)> {
    let cpu = names.len() - 1;
    for (index, name) in names[..cpu].iter().enumerate() {
        match load(index) {
            Ok(loaded) => return Ok((loaded, index)),
            Err(err) => log::warn!("ORT {name} failed: {err:#}"),
        }
    }
    Ok((load(cpu)?, cpu))
}

/// The median of a few runs after the warm-up.
pub(super) fn median_run(run: impl FnMut() -> Result<()>) -> Result<Duration> {
    median_run_within(LONG_ENOUGH, run)
}

/// Past `limit` one warm-up and one timed run are enough.
fn median_run_within(limit: Duration, mut run: impl FnMut() -> Result<()>) -> Result<Duration> {
    let start = Instant::now();
    run()?;
    for _ in 1..WARM_UP_RUNS {
        if start.elapsed() >= limit {
            break;
        }
        run()?;
    }
    let mut took = Vec::with_capacity(TIMED_RUNS);
    while took.is_empty() || (took.len() < TIMED_RUNS && start.elapsed() < limit) {
        let begun = Instant::now();
        run()?;
        took.push(begun.elapsed());
    }
    took.sort_unstable();
    Ok(took[took.len() / 2])
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    const NAMES: [&str; 3] = ["cuda", "migraphx", "cpu"];

    /// Loads devices that take `ms` a run; `None` does not load. Returns the pick and every load.
    fn pick(ms: [Option<u64>; 3], kept: &Kept) -> (Result<usize>, Vec<usize>, usize) {
        let loads = RefCell::new(Vec::new());
        let mut timed = 0;
        let picked = fastest(
            &NAMES,
            kept,
            |index| {
                loads.borrow_mut().push(index);
                ms[index].ok_or_else(|| anyhow::anyhow!("does not load"))
            },
            |ms| {
                timed += 1;
                Ok(Duration::from_millis(*ms))
            },
        );
        (picked.map(|(_, index)| index), loads.into_inner(), timed)
    }

    fn nowhere() -> Kept {
        Kept {
            file: None,
            key: "a".into(),
        }
    }

    #[test]
    fn a_slow_card_loses_to_a_fast_cpu_and_a_fast_card_wins() {
        assert_eq!(pick([Some(90), None, Some(20)], &nowhere()).0.unwrap(), 2);
        assert_eq!(pick([Some(5), None, Some(20)], &nowhere()).0.unwrap(), 0);
        assert_eq!(pick([Some(9), Some(4), Some(20)], &nowhere()).0.unwrap(), 1);
    }

    #[test]
    fn without_a_card_the_cpu_loads_once_and_untimed() {
        let (picked, loads, timed) = pick([None, None, Some(20)], &nowhere());
        assert_eq!((picked.unwrap(), loads, timed), (2, vec![0, 1, 2], 0));
        assert!(pick([None, None, None], &nowhere()).0.is_err());
    }

    #[test]
    fn a_card_that_loads_but_does_not_run_is_left_out() {
        let picked = fastest(&["cuda", "cpu"], &nowhere(), Ok, |index| {
            if *index == 0 {
                anyhow::bail!("no kernel");
            }
            Ok(Duration::from_millis(1))
        });
        assert_eq!(picked.unwrap().1, 1);
    }

    #[test]
    fn the_answer_is_kept_until_the_key_changes_or_the_device_fails() {
        let dir = std::env::temp_dir().join(format!("kataglyphis-fastest-{}", std::process::id()));
        let kept = |key: &str| Kept {
            file: Some(dir.join("new").join("auto-device")),
            key: key.into(),
        };
        let all = [Some(5), Some(9), Some(20)];
        assert_eq!(pick(all, &kept("a")).2, 3);
        let (picked, loads, timed) = pick(all, &kept("a"));
        assert_eq!((picked.unwrap(), loads, timed), (0, vec![0], 0));
        assert_eq!(pick(all, &kept("b")).2, 3);
        let (picked, _, timed) = pick([None, Some(9), Some(20)], &kept("b"));
        assert_eq!((picked.unwrap(), timed), (1, 2));
        assert_eq!(kept("b").read().as_deref(), Some("migraphx"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_median_leaves_out_the_warm_up_and_a_failed_run_is_an_error() {
        let mut runs = 0;
        median_run(|| {
            runs += 1;
            Ok(())
        })
        .unwrap();
        assert_eq!(runs, WARM_UP_RUNS + TIMED_RUNS);
        assert!(median_run(|| anyhow::bail!("no kernel")).is_err());
    }

    #[test]
    fn a_very_slow_device_runs_twice_only() {
        let mut runs = 0;
        median_run_within(Duration::ZERO, || {
            runs += 1;
            Ok(())
        })
        .unwrap();
        assert_eq!(runs, 2);
    }

    #[test]
    fn the_first_that_loads_is_taken_untimed() {
        let load = |fine: [bool; 2]| {
            first_that_loads(&["xnnpack", "cpu"], move |index| {
                anyhow::ensure!(fine[index], "does not load");
                Ok(())
            })
        };
        assert_eq!(load([true, true]).unwrap().1, 0);
        assert_eq!(load([false, true]).unwrap().1, 1);
        assert!(load([false, false]).is_err());
    }
}
