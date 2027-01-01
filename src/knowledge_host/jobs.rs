//! One long job at a time, on a thread of its own, and what those who watch it see of it.

use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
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
    /// All there is to do, with what jobs `before` this one did of it: who ends a job and goes on starts at no 0.
    pub(super) total: Option<u64>,
    pub(super) before: u64,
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
    /// Nobody asked for it: it goes on with an erasing after another job.
    by_itself: bool,
}

impl Running {
    fn new(kind: KnowledgeJobKind, source: Option<u32>) -> Self {
        Self {
            kind,
            source,
            control: Arc::default(),
            progress: Mutex::default(),
            by_itself: false,
        }
    }

    fn erases(&self) -> bool {
        self.kind == KnowledgeJobKind::Tidy
    }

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
        let all = progress.before + handled;
        let left = progress.total.map(|total| total.saturating_sub(all));
        let seconds_left = left.filter(|_| can_guess).map(|left| {
            let seconds = left as f64 * progress.worked.as_secs_f64() / handled as f64;
            count(seconds as u64)
        });
        KnowledgeJob {
            job: self.kind,
            source: self.source,
            state,
            handled: count(all),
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
    /// Whether something was taken out whose text is still in the index.
    to_erase: bool,
    /// Whether a thread waits to go on with an erasing.
    waits: bool,
}

impl Slot {
    fn tell(&mut self, job: &KnowledgeJob) {
        self.watchers.retain(|watcher| watcher(job));
    }
}

/// The one job at a time, and all it works with.
struct Desk {
    knowledge: Arc<Knowledge>,
    slot: Mutex<Slot>,
    /// Told whenever a job left the slot.
    freed: Condvar,
    /// The wait before an erasing that was cut goes on by itself.
    pause: Duration,
}

impl Desk {
    fn begin(
        self: &Arc<Self>,
        slot: &mut Slot,
        job: Running,
        work: impl FnOnce(&Running) -> Result<KnowledgeJobState, KnowledgeError> + Send + 'static,
    ) -> Answer<()> {
        let job = Arc::new(job);
        let supervised = (self.clone(), job.clone());
        // Its first step needs the slot, which the caller holds until the job stands in it.
        let supervisor = Builder::new().name("knowledge-job".into()).spawn(move || {
            let (desk, job) = supervised;
            desk.supervise(&job, work);
        });
        supervisor.map_err(|_| refused(KnowledgeFailureKind::Internal))?;
        slot.running = Some(job);
        Ok(())
    }

    /// Runs a job on a thread beside this one, tells its progress, and frees the slot whatever happens to it.
    fn supervise(
        self: &Arc<Self>,
        job: &Arc<Running>,
        work: impl FnOnce(&Running) -> Result<KnowledgeJobState, KnowledgeError> + Send + 'static,
    ) {
        drop(lock(&self.slot));
        let (ended, end) = channel();
        let worker = {
            let (desk, job) = (self.clone(), job.clone());
            let worker = Builder::new().name("knowledge-work".into());
            worker.spawn(move || {
                let end = work(&job);
                // A walk may have found files that are gone. The erasing finds out what nobody can tell.
                let left = !job.erases() && desk.knowledge.is_unsettled().unwrap_or(true);
                desk.finish(&job, job.at_its_end(end), left);
                let _ = ended.send(());
            })
        };
        if worker.is_ok() {
            tell_until(&end, &self.slot, job);
        }
        if !matches!(worker.map(JoinHandle::join), Ok(Ok(()))) {
            let end = KnowledgeJob {
                state: KnowledgeJobState::Failed,
                failure: Some(refused(KnowledgeFailureKind::Internal)),
                ..job.now()
            };
            self.finish(job, end, false);
        }
    }

    /// Tells the end of `job` and frees the slot. In the same step the erasing begins if something is `left` for it.
    fn finish(self: &Arc<Self>, job: &Running, end: KnowledgeJob, left: bool) {
        let mut slot = lock(&self.slot);
        slot.tell(&end);
        slot.watchers.clear();
        slot.running = None;
        self.freed.notify_all();
        let state = end.state;
        slot.to_erase |= left || (job.erases() && state != KnowledgeJobState::Done);
        // Whoever asked for the job before it still wants to know how that one ended.
        if !job.by_itself || state == KnowledgeJobState::Failed {
            slot.last = Some(end);
        }
        match state {
            _ if !slot.to_erase => {}
            KnowledgeJobState::Stopped => self.erase_later(&mut slot),
            // It would fail again; the end of the next job is the next try.
            KnowledgeJobState::Failed if job.erases() => {}
            _ => self.erase(&mut slot, true),
        }
    }

    /// Starts to erase what was taken out.
    fn erase(self: &Arc<Self>, slot: &mut Slot, by_itself: bool) {
        let job = Running {
            by_itself,
            ..Running::new(KnowledgeJobKind::Tidy, None)
        };
        let knowledge = self.knowledge.clone();
        let erasing = move |job: &Running| match knowledge.settle(&job.control) {
            Ok(report) if report.side_file_emptied => Ok(job.ended()),
            // Another program works in the index, or reads in it: what is left is for later.
            Ok(_) | Err(KnowledgeError::IndexBusy) => Ok(KnowledgeJobState::Stopped),
            Err(e) => Err(e),
        };
        // Without a thread for it the next job does it; nothing finds the text until then.
        slot.to_erase = self.begin(slot, job, erasing).is_err();
    }

    /// Goes on with an erasing after a while, unless a job came first: that one does so at its end.
    fn erase_later(self: &Arc<Self>, slot: &mut Slot) {
        if slot.waits {
            return;
        }
        let (desk, pause) = (Arc::downgrade(self), self.pause);
        let waiting = Builder::new().name("knowledge-later".into());
        let waiting = waiting.spawn(move || {
            std::thread::sleep(pause);
            let Some(desk) = desk.upgrade() else {
                return;
            };
            let mut slot = lock(&desk.slot);
            slot.waits = false;
            if slot.to_erase && slot.running.is_none() {
                desk.erase(&mut slot, true);
            }
        });
        slot.waits = waiting.is_ok();
    }
}

pub(super) struct Jobs(Arc<Desk>);

impl Jobs {
    /// An erasing that was cut goes on after `pause`.
    pub(super) fn new(knowledge: Arc<Knowledge>, pause: Duration) -> Self {
        Self(Arc::new(Desk {
            knowledge,
            slot: Mutex::default(),
            freed: Condvar::new(),
            pause,
        }))
    }

    /// Starts `work` and returns.
    pub(super) fn start(
        &self,
        kind: KnowledgeJobKind,
        source: Option<u32>,
        work: impl FnOnce(&Running) -> Result<KnowledgeJobState, KnowledgeError> + Send + 'static,
    ) -> Answer<()> {
        let mut slot = self.make_room()?;
        self.0.begin(&mut slot, Running::new(kind, source), work)
    }

    /// The slot without a job. A `Tidy` makes room and goes on afterwards; any other job is in the way.
    pub(super) fn make_room(&self) -> Answer<MutexGuard<'_, Slot>> {
        let mut slot = lock(&self.0.slot);
        loop {
            match &slot.running {
                None => return Ok(slot),
                Some(job) if job.erases() => job.control.stop(),
                Some(_) => return Err(refused(KnowledgeFailureKind::JobRunning)),
            }
            slot = self
                .0
                .freed
                .wait(slot)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// Erases what was taken out, now or after the job that runs.
    pub(super) fn erase(&self) {
        let mut slot = lock(&self.0.slot);
        slot.to_erase = true;
        if slot.running.is_none() {
            self.0.erase(&mut slot, false);
        }
    }

    pub(super) fn watch(&self, watcher: Watcher) {
        let mut slot = lock(&self.0.slot);
        let (now, goes_on) = match (&slot.running, &slot.last) {
            // A quick job may be over before its page watches it, and an erasing have begun.
            (Some(job), Some(last)) if job.by_itself => (last.clone(), false),
            (Some(job), _) => (job.now(), true),
            (None, Some(last)) => (last.clone(), false),
            (None, None) => return,
        };
        if watcher(&now) && goes_on {
            slot.watchers.push(watcher);
        }
    }

    fn control(&self) -> Option<Arc<Control>> {
        let slot = lock(&self.0.slot);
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
