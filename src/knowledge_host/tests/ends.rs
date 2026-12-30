//! A job that nobody needs any more, one that has to go on, and the numbers it tells meanwhile.

use std::sync::mpsc::RecvTimeoutError;

use super::*;

const NOW: Ordering = Ordering::SeqCst;

/// Three files in the source `a`, and its number.
fn three_files() -> (Lab, u32) {
    let lab = Lab::new();
    for name in ["a/1.txt", "a/2.txt", "a/3.txt"] {
        lab.write(name, name);
    }
    let id = lab.add("a");
    (lab, id)
}

impl Lab {
    /// Takes the folder `a` away, or brings it back.
    fn folder_is_there(&self, there: bool) {
        let [here, away] = ["a", "weg"].map(|name| self.dir.path().join(name));
        let (from, to) = if there { (away, here) } else { (here, away) };
        fs::rename(from, to).unwrap();
    }

    fn is_idle(&self) -> bool {
        self.host.jobs.make_room().is_ok()
    }

    /// The first word of the running job that `is_so`.
    fn sees(&self, is_so: impl Fn(&KnowledgeJob) -> bool) -> KnowledgeJob {
        let (events, start) = (self.watch(), Instant::now());
        let events = std::iter::from_fn(|| events.recv_timeout(BOUND).ok());
        let mut events = events.take_while(|_| start.elapsed() < BOUND);
        events.find(is_so).expect("it never came to that")
    }

    /// Stops the job and sees it end, however long what it waits for would take.
    fn stops(&self) {
        self.host.jobs.stop();
        wait_until(|| self.is_idle());
        assert_eq!(self.end().state, KnowledgeJobState::Stopped);
    }
}

#[test]
fn a_stop_does_not_wait_for_a_share_that_sleeps() {
    let (lab, id) = three_files();
    let stops_asleep = |lists: usize, start: &dyn Fn() -> Answer<()>| {
        let before = lab.gate.asleep.load(NOW);
        lab.gate.lists.store(lists, NOW);
        start().unwrap();
        wait_until(|| lab.gate.asleep.load(NOW) > before);
        lab.stops();
        assert_eq!(lab.gate.asleep.load(NOW), before + 1, "another one waits");
        lab.gate.lists.store(usize::MAX, NOW);
    };
    // The source itself, a folder of it, and the question whether a folder went away.
    stops_asleep(0, &|| lab.host.look(id, Missing::Ask));
    stops_asleep(1, &|| lab.host.look(id, Missing::Ask));
    lab.folder_is_there(false);
    stops_asleep(0, &|| lab.host.read());
    lab.folder_is_there(true);
    assert_eq!(lab.read_state(), KnowledgeJobState::Done);
    assert_eq!(lab.counts(), (3, 0));
}

#[test]
fn a_stop_does_not_wait_for_a_model_for_meaning_that_says_nothing() {
    let is_silent = Arc::new(AtomicBool::new(false));
    let dir = Arc::new(tempfile::tempdir().unwrap());
    let lab = Lab::at(dir, Some(points(is_silent.clone())));
    lab.write(LETTER.0, LETTER.1);
    lab.add("a");
    assert_eq!(lab.read_state(), KnowledgeJobState::Done);
    is_silent.store(true, NOW);
    for again in [false, true] {
        lab.host.understand(again).unwrap();
        std::thread::sleep(Duration::from_millis(300));
        lab.stops();
    }
}

#[test]
fn another_program_between_two_tries_does_not_end_a_reading() {
    let (lab, _) = three_files();
    lab.folder_is_there(false);
    lab.host.read().unwrap();
    lab.sees(|job| job.state == KnowledgeJobState::FolderMissing);
    let lock = lab.dir.path().join("index/job.lock");
    let other = fs::File::options().write(true).open(lock).unwrap();
    other.lock().unwrap();
    std::thread::sleep(5 * lab.host.share_pause);
    assert!(!lab.is_idle(), "{:?}", lab.end().failure);
    drop(other);
    lab.folder_is_there(true);
    assert_eq!(lab.end().state, KnowledgeJobState::Done);
    assert_eq!(lab.counts(), (3, 0));
}

#[test]
fn a_folder_is_missed_even_for_one_file() {
    let lab = Lab::new();
    lab.write("a/1.txt", "eins");
    let id = lab.add("a");
    lab.folder_is_there(false);
    lab.host.read().unwrap();
    let missed = lab.sees(|job| job.state != KnowledgeJobState::Running);
    assert_eq!(missed.state, KnowledgeJobState::FolderMissing);
    assert_eq!(missed.missing, [id]);
    lab.folder_is_there(true);
    assert_eq!(lab.end().state, KnowledgeJobState::Done);
}

#[test]
fn a_folder_back_in_the_middle_of_a_round_leaves_no_file_behind() {
    let (lab, _) = three_files();
    let before = lab.gate.asked.load(NOW);
    let asks_for = |files| wait_until(|| lab.gate.asked.load(NOW) == before + files);
    lab.gate.passes.store(0, NOW);
    lab.host.read().unwrap();
    asks_for(1);
    lab.folder_is_there(false);
    lab.gate.passes.store(1, NOW);
    // The first file did not open, and the next two will.
    asks_for(2);
    lab.folder_is_there(true);
    lab.gate.passes.store(usize::MAX, NOW);
    let end = lab.end();
    let numbers = (end.state, end.handled, end.left_waiting);
    assert_eq!(numbers, (KnowledgeJobState::Done, 3, 0));
}

#[test]
fn a_folder_back_before_it_is_asked_for_leaves_no_file_behind() {
    let (lab, _) = three_files();
    lab.folder_is_there(false);
    lab.host.read().unwrap();
    lab.sees(|job| job.state == KnowledgeJobState::FolderMissing);
    // No file of this round opened, and then the folder is there.
    let before = lab.gate.asleep.load(NOW);
    lab.gate.lists.store(0, NOW);
    wait_until(|| lab.gate.asleep.load(NOW) > before);
    lab.folder_is_there(true);
    lab.gate.lists.store(usize::MAX, NOW);
    let end = lab.end();
    let numbers = (end.state, end.handled, end.left_waiting);
    assert_eq!(numbers, (KnowledgeJobState::Done, 3, 0));
}

#[test]
fn files_the_system_refused_count_once_in_a_reading() {
    let (lab, _) = three_files();
    let numbers = |job: KnowledgeJob| (job.state, job.handled, job.total);
    lab.gate.refuses.store(true, NOW);
    for _ in 0..2 {
        assert_eq!(
            numbers(lab.read()),
            (KnowledgeJobState::Done, 3, Some(3)),
            "each reading tries them again"
        );
    }
    lab.write("b/1.txt", "eins");
    let b = lab.add("b");
    fs::rename(lab.dir.path().join("b"), lab.dir.path().join("fort")).unwrap();
    let before = lab.gate.asked.load(NOW);
    lab.host.read().unwrap();
    // Two tries of the folder that is away, and with it no second one of the files that were refused.
    wait_until(|| lab.gate.asked.load(NOW) >= before + 3 + 3);
    let now = lab.sees(|job| job.state == KnowledgeJobState::FolderMissing);
    assert_eq!((now.missing.as_slice(), now.handled), ([b].as_slice(), 3));
    assert_eq!(now.total, Some(4));
    lab.stops();
}

#[test]
fn a_pause_shows_while_a_folder_is_away() {
    let (lab, id) = three_files();
    lab.folder_is_there(false);
    lab.host.read().unwrap();
    lab.sees(|job| job.state == KnowledgeJobState::FolderMissing);
    lab.host.jobs.pause(true);
    let paused = lab.sees(|job| job.state == KnowledgeJobState::Paused);
    assert_eq!(paused.missing, [id]);
    lab.stops();
}

#[test]
fn what_an_app_could_not_erase_any_more_is_erased_at_the_next_start() {
    let lab = with_letter();
    let id = lab.host.knowledge.sources().unwrap()[0].id;
    // The app ends right after the user took the source out.
    lab.host.knowledge.remove_source(id).unwrap();
    assert!(traces(&lab, "Stromvertrag") > 0);
    let next = Lab::at(lab.dir.clone(), None);
    let end = next.end();
    assert_eq!(
        (end.job, end.state),
        (KnowledgeJobKind::Tidy, KnowledgeJobState::Done)
    );
    assert_eq!(traces(&next, "Stromvertrag"), 0);
    // Nothing is left, so the next start has no job.
    let third = Lab::at(lab.dir.clone(), None);
    assert!(third.watch().recv().is_err());
}

#[test]
fn a_stop_right_after_the_question_ends_it() {
    let lab = with_letter();
    let answers = model(&["Am 31.12.2027 [1]."]);
    for _ in 0..50 {
        let events = lab.ask(WHEN, server(&answers.base_url));
        lock(&lab.host.question).cancel();
        let last = events.iter().last().unwrap();
        assert_eq!(last.finish_reason, Some(TextFinishReason::Cancelled));
    }
    // A model clears its token when it begins; a stop in that very moment holds all the same.
    let stopped = lab.host.begin_question();
    stopped.cancel();
    stopped.reset();
    assert!(stopped.is_cancelled());
}

#[test]
fn a_question_that_was_stopped_loads_no_model() {
    let stopped = CancelToken::for_one_answer();
    stopped.cancel();
    // The folder is not there, so to load it would fail.
    let answered = with_local_model(&in_process(), &stopped, |_| ());
    assert_eq!(answered, Ok(None));
}

#[test]
fn an_answer_nobody_listens_to_any_more_ends() {
    let lab = with_letter();
    let (out, alive) = channel::<()>();
    let listens_once = move |event: KnowledgeEvent| {
        let _alive = &out;
        event.kind == KnowledgeEventKind::Sources
    };
    let model = server(&slow_model());
    let host = lab.host.clone();
    host.ask(question(WHEN), model, Box::new(listens_once));
    let end = alive.recv_timeout(BOUND);
    assert_eq!(end, Err(RecvTimeoutError::Disconnected));
}

#[test]
fn a_server_that_says_nothing_is_not_asked_for_its_model_for_long() {
    let nobody = question::model(&server(&silent()), Duration::from_secs(1));
    let why = failure(&nobody.unwrap_err());
    assert_eq!(why.text, Some(TextFailureKind::EndpointTimedOut));
}
