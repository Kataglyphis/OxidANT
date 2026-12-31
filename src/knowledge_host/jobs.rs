//! One long job at a time, on a thread of its own, and what those who watch it see of it.

use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::{Builder, JoinHandle};
use std::time::{Duration, Instant};

use kataglyphis_knowledge::{stay_awake, Control, Knowledge, KnowledgeError};

use crate::api::knowledge::{
    KnowledgeFailureKind, KnowledgeJob, KnowledgeJobKind, KnowledgeJobState,
};

use super::flat::{count, failure, refused};
use super::{lock, Answer};

/// How often those who watch hear of a running job.
const TICK: Duration = Duration::from_millis(500);
/// How soon a resting job sees that it was stopped.
const LOOK_AGAIN: Duration = Duration::from_millis(50);
/// Before so many files and so much time a guess of the rest would jump about.
const GUESS_AFTER: (u64, Duration) = (20, Duration::from_secs(5));

/// Gets the states of a job; `false` when nobody listens any more.
pub(crate) type Watcher = Box<dyn Fn(&KnowledgeJob) -> bool + Send>;

/// What a job tells about itself beside the files it has handled.
#[derive(Default)]
pub(super) struct Progress {
    pub(super) total: Option<u64>,
    pub(super) left_waiting: u64,
    pub(super) unreadable: u64,
    /// The sources that went away, and how much was handled then: a job that handles more runs again.
    missing: Option<(Vec<u32>, u64)>,
    /// The time it neither rested nor waited.
    worked: Duration,
}

pub(super) struct Running {
    kind: KnowledgeJobKind,
    source: Option<u32>,
    pub(super) control: Arc<Control>,
    progress: Mutex<Progress>,
}

impl Running {
    pub(super) fn progress(&self) -> MutexGuard<'_, Progress> {
        lock(&self.progress)
    }

    /// The end of a job that only a stop ends early.
    pub(super) fn ended(&self) -> KnowledgeJobState {
        if self.control.is_stopped() {
            KnowledgeJobState::Stopped
        } else {
            KnowledgeJobState::Done
        }
    }

    /// The sources whose folder is away; none when all are back.
    pub(super) fn miss(&self, sources: Vec<u32>) {
        let missing = (!sources.is_empty()).then(|| (sources, self.control.seen()));
        self.progress().missing = missing;
    }

    /// Waits; `false` as soon as the job is stopped.
    pub(super) fn rest(&self, pause: Duration) -> bool {
        let start = Instant::now();
        while start.elapsed() < pause && !self.control.is_stopped() {
            std::thread::sleep(LOOK_AGAIN.min(pause));
        }
        !self.control.is_stopped()
    }

    fn now(&self) -> KnowledgeJob {
        let progress = self.progress();
        let handled = self.control.seen();
        let missing = progress.missing.as_ref();
        let missing = missing.filter(|(_, at)| *at == handled);
        let missing = missing.map(|(sources, _)| sources.clone());
        let can_pause = matches!(
            self.kind,
            KnowledgeJobKind::Read | KnowledgeJobKind::Understand
        );
        // The user's own wish first: a pause shows at once, and `missing` tells the rest.
        let state = match &missing {
            _ if can_pause && self.control.is_paused() => KnowledgeJobState::Paused,
            Some(_) => KnowledgeJobState::FolderMissing,
            None => KnowledgeJobState::Running,
        };
        let (files, time) = GUESS_AFTER;
        let can_guess =
            state == KnowledgeJobState::Running && handled >= files && progress.worked >= time;
        let left = progress.total.map(|total| total.saturating_sub(handled));
        let seconds_left = left.filter(|_| can_guess).map(|left| {
            let seconds = left as f64 * progress.worked.as_secs_f64() / handled as f64;
            count(seconds as u64)
        });
        KnowledgeJob {
            job: self.kind,
            source: self.source,
            state,
            handled: count(handled),
            total: progress.total.map(count),
            seconds_left,
            missing: missing.unwrap_or_default(),
            left_waiting: count(progress.left_waiting),
            unreadable_folders: count(progress.unreadable),
            failure: None,
        }
    }

    fn at_its_end(&self, end: Result<KnowledgeJobState, KnowledgeError>) -> KnowledgeJob {
        let (state, failure) = match end {
            Ok(state) => (state, None),
            Err(e) => (KnowledgeJobState::Failed, Some(failure(&e))),
        };
        KnowledgeJob {
            state,
            failure,
            seconds_left: None,
            ..self.now()
        }
    }
}

#[derive(Default)]
pub(super) struct Slot {
    running: Option<Arc<Running>>,
    /// How the last job ended, for a page that is opened later.
    last: Option<KnowledgeJob>,
    watchers: Vec<Watcher>,
    /// So often something was taken out whose text is still in the index.
    to_tidy: u32,
}

impl Slot {
    fn tell(&mut self, job: &KnowledgeJob) {
        self.watchers.retain(|watcher| watcher(job));
    }

    fn finish(&mut self, job: KnowledgeJob) {
        self.tell(&job);
        self.watchers.clear();
        self.running = None;
        self.last = Some(job);
    }
}

pub(super) struct Jobs {
    knowledge: Arc<Knowledge>,
    slot: Arc<Mutex<Slot>>,
}

impl Jobs {
    pub(super) fn new(knowledge: Arc<Knowledge>) -> Self {
        Self {
            knowledge,
            slot: Arc::default(),
        }
    }

    /// Starts `work` and returns. At its end the same job erases what was taken out meanwhile.
    pub(super) fn start(
        &self,
        kind: KnowledgeJobKind,
        source: Option<u32>,
        work: impl FnOnce(&Running) -> Result<KnowledgeJobState, KnowledgeError> + Send + 'static,
    ) -> Answer<()> {
        let mut slot = self.make_room()?;
        self.begin(&mut slot, kind, source, work)
    }

    /// The slot without a job. A `Tidy` makes room, for the next job goes on with its work; any other is in the way.
    pub(super) fn make_room(&self) -> Answer<MutexGuard<'_, Slot>> {
        loop {
            let slot = lock(&self.slot);
            match &slot.running {
                None => return Ok(slot),
                Some(job) if job.kind == KnowledgeJobKind::Tidy => job.control.stop(),
                Some(_) => return Err(refused(KnowledgeFailureKind::JobRunning)),
            }
            drop(slot);
            std::thread::sleep(LOOK_AGAIN);
        }
    }

    fn begin(
        &self,
        slot: &mut Slot,
        kind: KnowledgeJobKind,
        source: Option<u32>,
        work: impl FnOnce(&Running) -> Result<KnowledgeJobState, KnowledgeError> + Send + 'static,
    ) -> Answer<()> {
        let job = Arc::new(Running {
            kind,
            source,
            control: Arc::default(),
            progress: Mutex::default(),
        });
        let supervised = (self.knowledge.clone(), self.slot.clone(), job.clone());
        // Its first step needs the slot, which the caller holds until the job stands in it.
        let supervisor = Builder::new().name("knowledge-job".into()).spawn(move || {
            let (knowledge, slot, job) = supervised;
            supervise(&knowledge, &slot, &job, work);
        });
        supervisor.map_err(|_| refused(KnowledgeFailureKind::Internal))?;
        slot.running = Some(job);
        Ok(())
    }

    /// Lets the next job, or the one that runs, erase what was taken out.
    pub(super) fn tidy_later(&self) {
        lock(&self.slot).to_tidy += 1;
    }

    /// Erases what was taken out, now or at the end of the job that runs.
    pub(super) fn tidy(&self) {
        let mut slot = lock(&self.slot);
        slot.to_tidy += 1;
        if slot.running.is_none() {
            // Without a thread for it the next job does it; nothing finds the text until then.
            let _ = self.begin(&mut slot, KnowledgeJobKind::Tidy, None, |job| {
                Ok(job.ended())
            });
        }
    }

    pub(super) fn watch(&self, watcher: Watcher) {
        let mut slot = lock(&self.slot);
        let (now, goes_on) = match (&slot.running, &slot.last) {
            (Some(job), _) => (job.now(), true),
            (None, Some(last)) => (last.clone(), false),
            (None, None) => return,
        };
        if watcher(&now) && goes_on {
            slot.watchers.push(watcher);
        }
    }

    fn control(&self) -> Option<Arc<Control>> {
        let slot = lock(&self.slot);
        slot.running.as_ref().map(|job| job.control.clone())
    }

    pub(super) fn pause(&self, paused: bool) {
        if let Some(control) = self.control() {
            control.pause(paused);
        }
    }

    pub(super) fn stop(&self) {
        if let Some(control) = self.control() {
            control.stop();
        }
    }
}

/// Runs a job on a thread beside this one, tells its progress, and frees the slot whatever happens to it.
fn supervise(
    knowledge: &Arc<Knowledge>,
    slot: &Arc<Mutex<Slot>>,
    job: &Arc<Running>,
    work: impl FnOnce(&Running) -> Result<KnowledgeJobState, KnowledgeError> + Send + 'static,
) {
    drop(lock(slot));
    let (ended, end) = channel();
    let worker = {
        let (knowledge, slot, job) = (knowledge.clone(), slot.clone(), job.clone());
        let worker = Builder::new().name("knowledge-work".into());
        worker.spawn(move || {
            let end = work(&job);
            let tidy = || knowledge.settle(&job.control).map(drop);
            tidy_and_finish(&slot, &job, end, tidy);
            let _ = ended.send(());
        })
    };
    if worker.is_ok() {
        tell_until(&end, slot, job);
    }
    if !matches!(worker.map(JoinHandle::join), Ok(Ok(()))) {
        lock(slot).finish(KnowledgeJob {
            state: KnowledgeJobState::Failed,
            failure: Some(refused(KnowledgeFailureKind::Internal)),
            ..job.now()
        });
    }
}

/// Tells the progress until the worker ended, by a word or by a panic.
fn tell_until(end: &Receiver<()>, slot: &Mutex<Slot>, job: &Arc<Running>) {
    let mut last = Instant::now();
    while end.recv_timeout(TICK) == Err(RecvTimeoutError::Timeout) {
        let now = job.now();
        let works = now.state == KnowledgeJobState::Running;
        if works {
            job.progress().worked += last.elapsed();
        }
        last = Instant::now();
        // It holds for this thread, so it ends with the job.
        stay_awake(works);
        let mut slot = lock(slot);
        // The job may have ended, and another begun, while this thread waited for the slot.
        let running = slot.running.as_ref();
        if running.is_some_and(|running| Arc::ptr_eq(running, job)) {
            slot.tell(&now);
        }
    }
}

/// Erases what was taken out, and what is taken out meanwhile, then frees the slot in the same step. What it cannot do
/// it leaves to the next job: nothing finds such a text any more.
fn tidy_and_finish(
    slot: &Mutex<Slot>,
    job: &Running,
    mut end: Result<KnowledgeJobState, KnowledgeError>,
    tidy: impl Fn() -> Result<(), KnowledgeError>,
) {
    loop {
        let asked = lock(slot).to_tidy;
        let tidied = if asked == 0 || job.control.is_stopped() {
            Ok(())
        } else {
            tidy()
        };
        let mut held = lock(slot);
        match tidied {
            Ok(()) if job.control.is_stopped() => {}
            Ok(()) if held.to_tidy != asked => continue,
            Ok(()) => held.to_tidy = 0,
            // Another program took its turn in between; that says nothing about the work before.
            Err(KnowledgeError::IndexBusy) if job.kind != KnowledgeJobKind::Tidy => {}
            Err(e) => end = end.and(Err(e)),
        }
        if end == Ok(KnowledgeJobState::Done) {
            end = Ok(job.ended());
        }
        return held.finish(job.at_its_end(end));
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::*;

    /// What is left to tidy, and the end of a `kind` whose tidying does what `tidy` says.
    fn end_of(
        kind: KnowledgeJobKind,
        tidy: impl Fn(&Mutex<Slot>) -> Result<(), KnowledgeError>,
    ) -> (u32, KnowledgeJobState) {
        let slot = Mutex::new(Slot {
            to_tidy: 1,
            ..Slot::default()
        });
        let job = Running {
            kind,
            source: None,
            control: Arc::default(),
            progress: Mutex::default(),
        };
        let done = Ok(KnowledgeJobState::Done);
        tidy_and_finish(&slot, &job, done, || tidy(&slot));
        let slot = lock(&slot);
        (slot.to_tidy, slot.last.as_ref().unwrap().state)
    }

    #[test]
    fn what_is_taken_out_while_a_job_tidies_is_erased_too() {
        let rounds = Cell::new(0);
        let end = end_of(KnowledgeJobKind::Tidy, |slot| {
            rounds.set(rounds.get() + 1);
            if rounds.get() == 1 {
                lock(slot).to_tidy += 1;
            }
            Ok(())
        });
        assert_eq!((rounds.get(), end), (2, (0, KnowledgeJobState::Done)));
    }

    #[test]
    fn another_program_in_between_spoils_no_job_and_leaves_the_rest_to_the_next() {
        let end = |kind| end_of(kind, |_| Err(KnowledgeError::IndexBusy));
        assert_eq!(end(KnowledgeJobKind::Read), (1, KnowledgeJobState::Done));
        assert_eq!(end(KnowledgeJobKind::Tidy), (1, KnowledgeJobState::Failed));
    }
}
