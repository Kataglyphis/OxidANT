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
    std::thread::sleep(5 * lab.host.pause);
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

/// A lab that has read the folder `viel` with so much text that nobody erases it in a moment, and that folder's number.
fn with_much_text(passages: usize) -> (Lab, u32) {
    let lab = with_letter();
    let words = (0..passages * 240).map(|i| format!("zebra{:04x}", i * 7_919 % 65_536));
    let text = words.collect::<Vec<_>>().join(" ");
    lab.write("viel/buch.txt", &text);
    let id = lab.add("viel");
    assert_eq!(lab.read_state(), KnowledgeJobState::Done);
    assert!(traces(&lab, "zebra") > 0);
    (lab, id)
}

fn time<T>(waits: &mut Vec<Duration>, work: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let done = work();
    waits.push(start.elapsed());
    done
}

#[test]
fn an_erasing_keeps_nobody_waiting_who_adds_counts_approves_removes_or_stops() {
    let (lab, much) = with_much_text(1_200);
    lab.write("b/1.txt", "eins");
    let root = lab.dir.path().join("b").to_str().unwrap().to_string();
    let source = NewSource {
        root,
        ..NewSource::default()
    };
    let host = &lab.host;
    let mut waits = Vec::new();
    time(&mut waits, || host.remove_source(much)).unwrap();
    for _ in 0..4 {
        std::thread::sleep(Duration::from_millis(300));
        let id = time(&mut waits, || host.put_source(&source)).unwrap();
        let look = time(&mut waits, || {
            host.look(id, Missing::Ask).unwrap();
            lab.end()
        });
        assert_eq!(
            (look.job, look.state, look.handled),
            (KnowledgeJobKind::Look, KnowledgeJobState::Done, 1)
        );
        std::thread::sleep(Duration::from_millis(300));
        time(&mut waits, || host.approve(id, &[], &[])).unwrap();
        time(&mut waits, || host.remove_source(id)).unwrap();
    }
    time(&mut waits, || {
        host.jobs.stop();
        wait_until(|| lab.is_idle());
    });
    assert!(traces(&lab, "zebra") > 0, "there was nothing to wait for");
    waits.sort();
    println!("{waits:?}");
    // A person is promised half a second; two of them may meet another program of this machine.
    let most = waits[waits.len() - 3];
    assert!(most < Duration::from_millis(500), "{waits:?}");
}

#[test]
fn an_erasing_that_was_cut_goes_on_by_itself() {
    let (lab, much) = with_much_text(60);
    lab.host.remove_source(much).unwrap();
    lab.host.jobs.stop();
    let end = lab.end();
    assert_eq!(
        (end.job, end.state),
        (KnowledgeJobKind::Tidy, KnowledgeJobState::Stopped)
    );
    assert!(traces(&lab, "zebra") > 0);
    wait_until(|| traces(&lab, "zebra") == 0);
    // Nobody asked for that one, so nobody hears of it.
    assert_eq!(lab.end(), end);
}

#[test]
fn another_program_in_between_spoils_no_erasing_and_leaves_it_for_later() {
    let (lab, much) = with_much_text(4);
    let lock = lab.dir.path().join("index/job.lock");
    let other = fs::File::options().write(true).open(lock).unwrap();
    other.lock().unwrap();
    lab.host.remove_source(much).unwrap();
    let end = lab.end();
    assert_eq!(
        (end.job, end.state, end.failure),
        (KnowledgeJobKind::Tidy, KnowledgeJobState::Stopped, None)
    );
    std::thread::sleep(3 * lab.host.pause);
    assert!(traces(&lab, "zebra") > 0);
    drop(other);
    wait_until(|| traces(&lab, "zebra") == 0);
}

#[test]
fn what_is_taken_out_during_a_reading_is_erased_after_it() {
    let (lab, much) = with_much_text(4);
    lab.write("b/1.txt", "eins");
    lab.add("b");
    let asked = lab.gate.asked.load(NOW);
    lab.gate.passes.store(0, NOW);
    lab.host.read().unwrap();
    wait_until(|| lab.gate.asked.load(NOW) > asked);
    lab.host.remove_source(much).unwrap();
    lab.gate.passes.store(usize::MAX, NOW);
    let end = lab.end();
    assert_eq!(
        (end.job, end.state),
        (KnowledgeJobKind::Read, KnowledgeJobState::Done)
    );
    wait_until(|| traces(&lab, "zebra") == 0);
    assert_eq!(lab.end(), end);
}

#[test]
fn what_was_taken_out_never_reaches_the_model_for_meaning() {
    let (lab, much) = with_much_text(4);
    let dir = lab.dir.clone();
    drop(lab);
    let asked = Arc::new(Mutex::new(String::new()));
    let hears = asked.clone();
    let model = serve(move |head, body| {
        *lock(&hears) += &body.to_string();
        one_point(head, body)
    });
    let lab = Lab::at(dir, Some(model));
    lab.host.remove_source(much).unwrap();
    // It makes the erasing end that has just begun.
    lab.host.understand(false).unwrap();
    let end = lab.end();
    assert_eq!(
        (end.job, end.state, end.handled, end.total),
        (
            KnowledgeJobKind::Understand,
            KnowledgeJobState::Done,
            1,
            Some(1)
        )
    );
    assert!(lock(&asked).contains("Stromvertrag"));
    assert!(!lock(&asked).contains("zebra"));
    assert_eq!(traces(&lab, "zebra"), 0);
}

#[test]
fn what_is_left_out_is_erased_after_the_next_reading() {
    let lab = with_letter();
    lab.write("b/privat/1.txt", "zebra");
    let id = lab.add("b");
    assert_eq!(lab.read_state(), KnowledgeJobState::Done);
    assert!(traces(&lab, "zebra") > 0);
    lab.host.approve(id, &["privat".into()], &[]).unwrap();
    assert_eq!(lab.read_state(), KnowledgeJobState::Done);
    wait_until(|| traces(&lab, "zebra") == 0);
}

/// Only [`an_app_that_is_killed_while_it_erases_goes_on_at_the_next_start`] gives it something to do.
#[test]
fn app_that_erases_until_it_is_killed() {
    let Some(dir) = std::env::var_os(APP_DIR) else {
        return;
    };
    let host = host_over(&PathBuf::from(dir), Gate::new(0), None);
    std::thread::sleep(Duration::from_secs(1));
    assert!(host.knowledge.is_unsettled().unwrap());
    println!("in the middle");
    std::thread::sleep(BOUND);
}

#[test]
fn an_app_that_is_killed_while_it_erases_goes_on_at_the_next_start() {
    let (lab, much) = with_much_text(600);
    lab.host.knowledge.remove_source(much).unwrap();
    let mut app = another_app("ends::app_that_erases_until_it_is_killed", lab.dir.path())
        .spawn()
        .unwrap();
    let mut lines = BufReader::new(app.stdout.take().unwrap()).lines();
    assert!(lines.any(|line| line.unwrap().contains("in the middle")));
    app.kill().unwrap();
    app.wait().unwrap();
    assert!(traces(&lab, "zebra") > 0);
    let next = Lab::at(lab.dir.clone(), None);
    assert_eq!(next.end().state, KnowledgeJobState::Done);
    assert_eq!(traces(&next, "zebra"), 0);
}

/// Tells on which thread the index that used it was closed.
struct ToldWhereItCloses(Sender<Option<String>>);

impl Files for ToldWhereItCloses {
    fn list(&self, folder: &Path) -> io::Result<Vec<Entry>> {
        Disk.list(folder)
    }

    fn open(&self, file: &Path) -> io::Result<Box<dyn Read + Send>> {
        Disk.open(file)
    }
}

impl Drop for ToldWhereItCloses {
    fn drop(&mut self) {
        let _ = self.0.send(std::thread::current().name().map(Into::into));
    }
}

#[test]
fn nobody_waits_until_the_index_before_has_closed() {
    let dir = tempfile::tempdir().unwrap();
    let (out, closed) = channel();
    let host = host_over(dir.path(), Arc::new(ToldWhereItCloses(out)), None);
    close(Arc::new(host));
    let thread = closed.recv_timeout(BOUND).unwrap();
    assert_eq!(thread.as_deref(), Some("knowledge-close"));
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
