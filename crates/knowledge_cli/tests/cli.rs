//! The program from the first folder to an answer, against a scripted model server.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use assert_cmd::Command;
use predicates::prelude::PredicateBooleanExt;
use predicates::str::contains;
use tempfile::TempDir;

// The text crate's scripted server; its other helpers stay unused here.
#[path = "../../text/tests/common/mod.rs"]
mod common;

use common::{chat_stream, FakeServer};

/// The program on an index of its own, without the variables a developer's shell may carry.
fn knowledge(dir: &Path) -> Command {
    let mut command = assert_cmd::cargo::cargo_bin_cmd!("knowledge");
    for var in [
        "LLM_BASE_URL",
        "OLLAMA_BASE_URL",
        "LLM_BACKENDS",
        "RUST_LOG",
    ] {
        command.env_remove(var);
    }
    command.arg("--index").arg(dir.join("index"));
    command
}

/// A folder with two old files, looked at but not approved.
fn looked_at() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    let tree = dir.path().join("Haus");
    fs::create_dir(&tree).unwrap();
    for (name, text) in [
        ("Strom.txt", "Der Stromvertrag endet am 31.12.2027."),
        ("Hund.jpg", "x"),
    ] {
        fs::write(tree.join(name), text).unwrap();
        let file = fs::File::options()
            .write(true)
            .open(tree.join(name))
            .unwrap();
        // A file written a moment ago would wait, as one that is still being uploaded.
        let date = std::time::SystemTime::now() - Duration::from_secs(3_600);
        file.set_modified(date).unwrap();
    }
    knowledge(dir.path())
        .arg("add")
        .arg(&tree)
        .assert()
        .success()
        .stdout("source 1\n");
    knowledge(dir.path())
        .arg("look")
        .assert()
        .success()
        .stdout(contains("1 Haus: 2 files"));
    dir
}

#[test]
fn nothing_is_read_before_the_source_is_approved() {
    let dir = looked_at();
    knowledge(dir.path())
        .arg("read")
        .assert()
        .success()
        .stdout(contains("0 files in"));
    knowledge(dir.path())
        .arg("status")
        .assert()
        .success()
        .stdout(contains("(not approved)").and(contains("Text Waiting: 1 files")));
}

#[test]
fn a_file_written_a_moment_ago_waits_and_the_program_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let tree = dir.path().join("Haus");
    fs::create_dir(&tree).unwrap();
    fs::write(
        tree.join("Strom.txt"),
        "Der Stromvertrag endet am 31.12.2027.",
    )
    .unwrap();
    let run = |args: &[&str]| knowledge(dir.path()).args(args).assert().success();
    run(&["add", tree.to_str().unwrap()]);
    run(&["look"]);
    run(&["approve", "1"]);
    run(&["read"]).stdout(contains("1 left waiting").and(contains("again in two minutes")));
}

#[test]
fn a_question_is_answered_from_the_folder() {
    let dir = looked_at();
    knowledge(dir.path())
        .args(["approve", "1"])
        .assert()
        .success();
    knowledge(dir.path())
        .arg("read")
        .assert()
        .success()
        .stdout(contains("1 files in"));
    knowledge(dir.path())
        .args(["ask", "Wann endet der Stromvertrag?", "--find"])
        .assert()
        .success()
        .stdout(contains("[1] Haus: Strom.txt").and(contains("endet am 31.12.2027")));
    let server = FakeServer::script(vec![
        (404, "text/plain".into(), String::new()),
        (
            200,
            "text/event-stream".into(),
            chat_stream(&["Am 31.12.2027 [", "1]."], "stop", 9),
        ),
    ]);
    knowledge(dir.path())
        .args([
            "ask",
            "Wann endet der Stromvertrag?",
            "--model",
            "m",
            "--base-url",
            &server.base_url,
        ])
        .assert()
        .success()
        .stdout("[1] Haus: Strom.txt\n\nAm 31.12.2027 [1].\n    [1] Der Stromvertrag endet am 31.12.2027.\n")
        .stderr(contains("cited [1]"));
}

/// Writes a file of an hour ago: one of this moment would wait, as one that is still being uploaded.
fn write_old(path: &Path, text: &str) {
    fs::write(path, text).unwrap();
    let file = fs::File::options().write(true).open(path).unwrap();
    let date = std::time::SystemTime::now() - Duration::from_secs(3_600);
    file.set_modified(date).unwrap();
}

/// [`looked_at`] with a letter long enough to ask about, all of it read.
fn with_a_long_letter() -> TempDir {
    let dir = looked_at();
    let path = dir.path().join("Haus/Zimtlaterne.txt");
    let thanks = "Wir danken und grüßen aus der Ferne. ".repeat(10);
    write_old(
        &path,
        &format!("Der Quarzvogel wohnt in Musterstadt. {thanks}"),
    );
    for args in [&["look"][..], &["approve", "1"], &["read"]] {
        knowledge(dir.path()).args(args).assert().success();
    }
    dir
}

/// A server that is no Ollama and then says `replies`, one a request.
fn speaker(replies: &[&str]) -> FakeServer {
    let mut script = vec![(404, "text/plain".into(), String::new())];
    script.extend(replies.iter().map(|reply| {
        let body = chat_stream(&[reply], "stop", 9);
        (200, "text/event-stream".into(), body)
    }));
    FakeServer::script(script)
}

/// Runs `measure` in `dir`; returns what it said and what it logged.
fn measure(dir: &Path, args: &[&str]) -> (String, String) {
    let mut program = knowledge(dir);
    program.current_dir(dir).env("RUST_LOG", "trace");
    let output = program.arg("measure").args(args).output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let text = |bytes| String::from_utf8(bytes).unwrap();
    (text(output.stdout), text(output.stderr))
}

/// The lines without the last one of the summary, which tells how long a search took.
fn without_times(said: &str) -> Vec<&str> {
    let lines = said.lines();
    lines
        .filter(|line| !line.starts_with("a search: "))
        .collect()
}

#[test]
fn a_model_writes_the_questions_and_the_program_prints_numbers_only() {
    let dir = with_a_long_letter();
    let server = speaker(&["Wo wohnt der Quarzvogel?", "JA", "in Musterstadt"]);
    let model = ["--model", "m", "--base-url", &server.base_url];
    let write = [&["fragen.jsonl", "--write", "1"][..], &model].concat();
    let (said, logged) = measure(dir.path(), &write);
    assert_eq!(
        without_times(&said),
        [
            "1 questions written, 0 of them by name; 0 files declined, 0 without a passage",
            "words only, ranking words=1,meaning=2,names=1,named=8,damping=10",
            "fact: 1 questions, right file first 1, among the five 1, among fifty 1, answer in its excerpt 1 of 1",
            "missed, but listed by name: 0",
        ]
    );
    for word in ["Zimtlaterne", "Quarzvogel", "Musterstadt"] {
        assert!(!logged.contains(word) && !said.contains(word), "{word}");
    }
    let written = fs::read_to_string(dir.path().join("fragen.jsonl")).unwrap();
    assert_eq!(
        written,
        "{\"question\":\"Wo wohnt der Quarzvogel?\",\"files\":[\"Haus: Zimtlaterne.txt\"],\
         \"answer\":\"in Musterstadt\",\"kind\":\"fact\",\"by\":\"model\"}\n"
    );
    // The same questions again need no model.
    let (again, _) = measure(dir.path(), &["fragen.jsonl"]);
    assert_eq!(without_times(&again), without_times(&said)[1..]);
    // Questions are never written over.
    let mut program = knowledge(dir.path());
    program.current_dir(dir.path()).arg("measure").args(write);
    program
        .assert()
        .failure()
        .stderr(contains("exists already"));
}

#[test]
fn two_rankings_are_compared_question_by_question() {
    let dir = with_a_long_letter();
    let questions = [
        r#"{"question": "Wo ist die Zimtlaterne?", "files": ["Haus: Zimtlaterne.txt"], "kind": "by name"}"#,
        r#"{"question": "Wo wohnt der Quarzvogel?", "files": ["Zimtlaterne.txt"], "by": "model"}"#,
        r#"{"question": "Wer gewann die Weltmeisterschaft?", "kind": "no answer"}"#,
        r#"{"question": "Was steht im Mietvertrag?", "files": ["Haus: Mietvertrag.pdf"]}"#,
    ];
    fs::write(dir.path().join("fragen.jsonl"), questions.join("\n")).unwrap();
    let (said, _) = measure(dir.path(), &["fragen.jsonl", "--save", "a.json"]);
    assert_eq!(
        without_times(&said),
        [
            "words only, ranking words=1,meaning=2,names=1,named=8,damping=10",
            "fact: 1 questions, right file first 1, among the five 1, among fifty 1, answer in its excerpt 0 of 0",
            "by name: 1 questions, right file first 1, among the five 1, among fifty 1, answer in its excerpt 0 of 0",
            "no answer: 1 questions, nothing shown for 1",
            "all with a file: 2 questions, right file first 2, among the five 2, among fifty 2, answer in its excerpt 0 of 0",
            "by a person: 1 questions, right file first 1, among the five 1, among fifty 1, answer in its excerpt 0 of 0",
            "by a model: 1 questions, right file first 1, among the five 1, among fifty 1, answer in its excerpt 0 of 0",
            "missed, but listed by name: 0",
            "left out, for the index holds none of their files: 1",
        ]
    );
    let names_off = [
        "fragen.jsonl",
        "--ranking",
        "names=off",
        "--against",
        "a.json",
    ];
    let (said, _) = measure(
        dir.path(),
        &[&names_off[..], &["--details", "einzeln.txt"]].concat(),
    );
    let lines = without_times(&said);
    assert_eq!(
        lines[0],
        "words only, ranking words=1,meaning=2,names=0,named=8,damping=10"
    );
    assert_eq!(
        lines[7..],
        [
            "missed, but listed by name: 1",
            "left out, for the index holds none of their files: 1",
            "against words only, ranking words=1,meaning=2,names=1,named=8,damping=10",
            "among the five: won 0, lost 1, unchanged 1, p = 1.000",
            "earlier place: won 0, lost 1, unchanged 1, p = 1.000",
            "nothing shown: won 0, lost 0, unchanged 1, p = 1.000",
        ]
    );
    assert!(!said.contains("Zimtlaterne") && !said.contains("Quarzvogel"));
    let details = fs::read_to_string(dir.path().join("einzeln.txt")).unwrap();
    assert!(
        details.starts_with(
            "lost: not found (before: place 1)  Wo ist die Zimtlaterne?\n    right  Haus: Zimtlaterne.txt\n    \
             name   Haus: Zimtlaterne.txt\nplace 1 (before: place 1)  Wo wohnt der Quarzvogel?\n"
        ),
        "{details}"
    );
    assert!(details.contains("    [1]    Haus: Zimtlaterne.txt\n"));
    assert!(details.contains("nothing shown (before: nothing shown)  Wer gewann"));
    let left_out = "left out, not in the index: Haus: Mietvertrag.pdf  Was steht im Mietvertrag?\n";
    assert!(details.ends_with(left_out), "{details}");
    // A question the earlier file did not have, and an index that grew.
    let more = r#"{"question": "Wann endet der Stromvertrag?", "files": ["Strom.txt"]}"#;
    let changed = format!("{}\n{more}", questions[1]);
    fs::write(dir.path().join("fragen.jsonl"), changed).unwrap();
    write_old(&dir.path().join("Haus/neu.txt"), "Ein neuer Brief.");
    for args in [&["look"][..], &["read"]] {
        knowledge(dir.path()).args(args).assert().success();
    }
    let (said, _) = measure(dir.path(), &["fragen.jsonl", "--against", "a.json"]);
    assert!(
        said.contains("asked them: 3\nthe index changed, from 2 passages to 3"),
        "{said}"
    );
}

#[test]
fn a_miss_may_be_judged_and_no_file_goes_into_a_source() {
    let dir = with_a_long_letter();
    let question = r#"{"question": "Stromvertrag?", "files": ["Zimtlaterne.txt"]}"#;
    fs::write(dir.path().join("fragen.jsonl"), question).unwrap();
    let server = speaker(&["Ja."]);
    let model = ["--model", "m", "--base-url", &server.base_url];
    let judge = [&["fragen.jsonl", "--judge"][..], &model].concat();
    let (said, _) = measure(dir.path(), &judge);
    assert!(said.contains("as the model judges it: 1 of 1\n"), "{said}");
    fs::write(dir.path().join("Haus/fragen.jsonl"), question).unwrap();
    for args in [
        &["Haus/fragen.jsonl"][..],
        &["fragen.jsonl", "--save", "Haus/a.json"],
        &["fragen.jsonl", "--details", "Haus/a.txt"],
    ] {
        let mut program = knowledge(dir.path());
        program.current_dir(dir.path()).arg("measure").args(args);
        let refused = "would lie in the source \"Haus\"";
        program.assert().failure().stderr(contains(refused));
    }
    assert!(!dir.path().join("Haus/a.json").exists());
    let mut program = knowledge(dir.path());
    program.args(["measure", "x", "--ranking", "names=off,merge=documents"]);
    let refused = "\"merge=documents\" is no setting of a ranking";
    program.assert().failure().stderr(contains(refused));
}

#[test]
fn a_judge_that_fails_costs_its_verdicts_and_not_the_measurement() {
    let dir = with_a_long_letter();
    let question = r#"{"question": "Stromvertrag?", "files": ["Zimtlaterne.txt"]}"#;
    fs::write(dir.path().join("fragen.jsonl"), question).unwrap();
    let server = speaker(&[]);
    let mut program = knowledge(dir.path());
    program.current_dir(dir.path()).args([
        "measure",
        "fragen.jsonl",
        "--judge",
        "--save",
        "a.json",
        "--details",
        "einzeln.txt",
        "--model",
        "m",
        "--base-url",
        &server.base_url,
    ]);
    let told = program
        .assert()
        .failure()
        .stdout(contains("fact: 1 questions"));
    told.stderr(contains(&server.base_url[..]));
    for kept in ["a.json", "einzeln.txt"] {
        assert!(dir.path().join(kept).exists(), "{kept}");
    }
}

#[test]
fn whole_answers_are_graded_and_only_the_details_quote_them() {
    let dir = with_a_long_letter();
    let questions = [
        r#"{"question": "Wo wohnt der Quarzvogel?", "files": ["Zimtlaterne.txt"], "expect": ["Musterstadt"]}"#,
        r#"{"question": "Wann endet der Stromvertrag?", "files": ["Strom.txt"], "expect": ["31. Dezember 2027"], "kind": "newest"}"#,
        r#"{"question": "Wer gewann die Weltmeisterschaft?", "kind": "no answer"}"#,
    ];
    fs::write(dir.path().join("fragen.jsonl"), questions.join("\n")).unwrap();
    let run = |replies: &[&str], more: &[&str]| {
        // The program asks the server who it is before every answer.
        let script = replies.iter().flat_map(|reply| {
            let body = chat_stream(&[reply], "stop", 9);
            let who = (404, "text/plain".into(), String::new());
            [who, (200, "text/event-stream".into(), body)]
        });
        let server = FakeServer::script(script.collect());
        let model = ["--model", "klein", "--base-url", &server.base_url];
        measure(
            dir.path(),
            &[&["fragen.jsonl", "--answers"][..], &model, more].concat(),
        )
    };
    let (said, logged) = run(
        &["In Musterstadt [1].", "Am 30.12.2027 [1]."],
        &["--save", "a.json"],
    );
    let lines = without_times(&said);
    assert!(lines[0].ends_with(", answers by klein"), "{said}");
    let is_there = |start: &str| lines.iter().any(|line| line.starts_with(start));
    for line in [
        "answers, fact: right 1 of 1, first word after ",
        "answers, newest: right 0 of 1, first word after ",
        "answers, no answer: right 1 of 1",
        "answers, all: right 2 of 3, first word after ",
        "wrong, misread: 1",
        "in doubt: 0 of 1 right answers, 1 of 1 wrong ones",
        "sources later than 3.0 s: 0, the last ",
        "answers later than 60.0 s: 0, the last ",
    ] {
        assert!(is_there(line), "{line}: {said}");
    }
    let saved = fs::read_to_string(dir.path().join("a.json")).unwrap();
    for word in ["Quarzvogel", "Musterstadt", "Zimtlaterne", "30.12"] {
        let quotes = [&said, &logged, &saved].map(|text| text.contains(word));
        assert_eq!(quotes, [false; 3], "{word}");
    }
    let (said, _) = run(
        &["In Musterstadt [1].", "Am 31.12.2027 [1]."],
        &["--against", "a.json", "--details", "einzeln.txt"],
    );
    let won = "right answer: won 1, lost 0, unchanged 2, p = 1.000\n";
    assert!(said.contains(won), "{said}");
    let details = fs::read_to_string(dir.path().join("einzeln.txt")).unwrap();
    let start =
        "won: right; place 1 (before: wrong, misread; place 1)  Wann endet der Stromvertrag?\n";
    assert!(details.contains(start), "{details}");
    let told = "    wanted 31. Dezember 2027\n    said   Am 31.12.2027 [1].\n    took   ";
    assert!(details.contains(told), "{details}");
}

#[test]
fn a_folder_that_is_missing_is_named_before_the_first_question() {
    let dir = with_a_long_letter();
    let question = r#"{"question": "Quarzvogel?", "files": ["Zimtlaterne.txt"]}"#;
    fs::write(dir.path().join("fragen.jsonl"), question).unwrap();
    for option in ["--save", "--details"] {
        let mut program = knowledge(dir.path());
        program.current_dir(dir.path());
        program.args(["measure", "fragen.jsonl", option, "fehlt/a.json"]);
        program
            .assert()
            .failure()
            .stdout("")
            .stderr(contains("fehlt"));
    }
}

#[test]
fn an_answer_that_no_file_carries_is_told_as_not_certain() {
    let dir = with_a_long_letter();
    let server = speaker(&["Am 30.12.2027 [1]."]);
    let told = "\nNOT CERTAIN, it states what no source holds: 30.12.2027\n\
                Das habe ich in deinen Dateien nicht sicher gefunden.\nAm besten passen: Strom.txt [1]";
    knowledge(dir.path())
        .args(["ask", "Wann endet der Stromvertrag?", "--model", "klein"])
        .args(["--base-url", &server.base_url])
        .assert()
        .success()
        .stdout(contains(told));
}

#[test]
fn files_are_counted_without_a_model() {
    let dir = looked_at();
    for year in [2022, 2023] {
        let name = format!("Haus/Rechnung {year}.txt");
        write_old(&dir.path().join(name), "Betrag: 30 EUR");
    }
    for command in [&["look"][..], &["approve", "1"], &["read"]] {
        knowledge(dir.path()).args(command).assert().success();
    }
    // No server listens there.
    let nobody = ["--model", "m", "--base-url", "http://127.0.0.1:9"];
    knowledge(dir.path())
        .args(["ask", "Wie viele Rechnungen haben wir?"])
        .args(nobody)
        .assert()
        .success()
        .stdout(contains("counted: 2 files, Rechnungen\n").and(contains("2 Dateien passen")));
}

#[test]
fn folders_marked_as_apart_add_up() {
    let dir = looked_at();
    for folder in ["Bücher", "Protokolle", "Bücher"] {
        knowledge(dir.path())
            .args(["approve", "1", "--apart-proposed", "--apart", folder])
            .assert()
            .success();
    }
    knowledge(dir.path())
        .arg("status")
        .assert()
        .stdout(contains("  2 folders apart\n"));
}

#[test]
fn a_model_elsewhere_is_refused() {
    let dir = looked_at();
    knowledge(dir.path())
        .args([
            "ask",
            "Strom?",
            "--model",
            "m",
            "--base-url",
            "http://192.168.1.5:11434",
        ])
        .assert()
        .code(1)
        .stderr(contains("does not run on this computer"));
}

#[test]
fn a_removed_source_leaves_the_index_and_not_the_folder() {
    let dir = looked_at();
    knowledge(dir.path())
        .args(["remove", "1"])
        .assert()
        .success()
        .stdout(contains("2 files and 0 texts erased"));
    assert!(dir.path().join("Haus/Strom.txt").exists());
    knowledge(dir.path())
        .args(["approve", "1"])
        .assert()
        .code(1)
        .stderr(contains("no source 1"));
}

#[test]
fn a_source_removed_during_a_job_is_out_and_its_text_goes_with_the_next_look() {
    let dir = read_folder();
    let index = dir.path().join("index");
    let holds_text = || {
        let files = fs::read_dir(&index).unwrap();
        let mut files = files.map(|file| fs::read(file.unwrap().path()).unwrap_or_default());
        files.any(|bytes| bytes.windows(18).any(|part| part == b"Stromvertrag endet"))
    };
    // What a job of another program holds until its end.
    let job = fs::File::create(index.join("job.lock")).unwrap();
    job.lock().unwrap();
    knowledge(dir.path())
        .args(["remove", "1"])
        .assert()
        .success()
        .stdout(contains("source 1 is taken out").and(contains("the next `look` erases")));
    drop(job);
    assert!(holds_text());
    knowledge(dir.path()).arg("look").assert().success();
    assert!(!holds_text());
}

/// An approved folder with a thousand letters, enough to interrupt the reading.
fn a_thousand_letters() -> TempDir {
    let dir = looked_at();
    let tree = dir.path().join("Haus");
    let date = std::time::SystemTime::now() - Duration::from_secs(3_600);
    for number in 0..1_000 {
        let path = tree.join(format!("Brief {number}.txt"));
        let words: String = (0..400)
            .map(|word| format!("w{} ", word * number))
            .collect();
        fs::write(&path, format!("Brief Nummer {number}. {words}")).unwrap();
        let file = fs::File::options().write(true).open(&path).unwrap();
        file.set_modified(date).unwrap();
    }
    for args in [&["look"][..], &["approve", "1"]] {
        knowledge(dir.path()).args(args).assert().success();
    }
    dir
}

/// Starts `knowledge read` and returns once its reader has files open.
fn reading(dir: &Path) -> std::process::Child {
    let mut command = std::process::Command::new(assert_cmd::cargo::cargo_bin!("knowledge"));
    command.arg("--index").arg(dir.join("index")).arg("read");
    command.env_remove("RUST_LOG").stderr(Stdio::piped());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    let reading = command.stdout(Stdio::piped()).spawn().unwrap();
    let open = dir.join("index/in_progress");
    let start = Instant::now();
    while fs::read_to_string(&open).unwrap_or_default().is_empty() {
        assert!(start.elapsed() < Duration::from_secs(30), "nothing is read");
        std::thread::sleep(Duration::from_millis(2));
    }
    reading
}

/// Kills the program that `parent` started.
fn kill_reader_of(parent: u32) {
    let mut system = sysinfo::System::new().unwrap();
    // Only who started whom: with all the rest a busy PC takes longer than the reading does.
    let only_parents = sysinfo::ProcessRefreshKind::nothing();
    system.refresh_processes_specifics(sysinfo::ProcessesToUpdate::All, true, only_parents);
    let parent = Some(sysinfo::Pid::from_u32(parent));
    // Linux lists the parent's own threads as its children too.
    let readers = system.processes().values();
    let readers = readers.filter(|p| p.parent() == parent && p.thread_kind().is_none());
    assert_eq!(readers.filter(|reader| reader.kill()).count(), 1);
}

#[test]
fn a_killed_reader_is_started_again_and_reads_the_rest() {
    let dir = a_thousand_letters();
    let reading = reading(dir.path());
    kill_reader_of(reading.id());
    let output = reading.wait_with_output().unwrap();
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{said}");
    assert!(said.contains("starting again"), "{said}");
    knowledge(dir.path())
        .arg("status")
        .assert()
        .stdout(contains("Text Read: 1001 files").and(contains("Waiting").not()));
}

#[cfg(unix)]
#[test]
fn ctrl_c_ends_the_reading_between_two_files_and_blames_none() {
    let dir = a_thousand_letters();
    let reading = reading(dir.path());
    // A terminal sends it to the whole group.
    let group = format!("-{}", reading.id());
    let mut kill = std::process::Command::new("kill");
    kill.args(["-INT", "--", &group]);
    assert!(kill.status().unwrap().success());
    let output = reading.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(12), "{output:?}");
    let open = fs::read_to_string(dir.path().join("index/in_progress")).unwrap();
    assert_eq!(open, "");
    knowledge(dir.path())
        .arg("read")
        .assert()
        .success()
        .stdout(contains("0 errors, 0 left waiting"));
}

#[test]
fn no_word_of_a_file_reaches_a_log() {
    let dir = looked_at();
    let tree = dir.path().join("Haus");
    let letter = include_bytes!("../../knowledge/tests/files/no-copying-rc4.pdf");
    let date = std::time::SystemTime::now() - Duration::from_secs(3_600);
    // Whole, and cut off, which makes the PDF library complain.
    for (name, bytes) in [
        ("Zimtlaterne.pdf", &letter[..]),
        ("Zimtlaterne halb.pdf", &letter[..letter.len() * 2 / 3]),
        ("Zimtlaterne.eml", b"Subject: Quarzvogel\n\nKontoauszug"),
    ] {
        fs::write(tree.join(name), bytes).unwrap();
        let file = fs::File::options()
            .write(true)
            .open(tree.join(name))
            .unwrap();
        file.set_modified(date).unwrap();
    }
    let mut logs = String::new();
    for args in [
        &["look"][..],
        &["approve", "1"],
        &["read"],
        &["ask", "Wo ist der Kontoauszug vom Quarzvogel?", "--find"],
    ] {
        let output = knowledge(dir.path())
            .env("RUST_LOG", "trace")
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        logs.push_str(&String::from_utf8_lossy(&output.stderr));
        if args[0] == "ask" {
            assert!(String::from_utf8_lossy(&output.stdout).contains("Zimtlaterne"));
        } else {
            logs.push_str(&String::from_utf8_lossy(&output.stdout));
        }
    }
    for word in ["Kontoauszug", "Zimtlaterne", "Quarzvogel"] {
        assert!(!logs.contains(word), "{word} in {logs}");
    }
}

type Reply = (u16, String, String);

fn json(status: u16, body: &str) -> Reply {
    (status, "application/json".into(), body.into())
}

/// What an Ollama server says about its model `m`: its details, then its digest.
fn about_the_model() -> [Reply; 2] {
    let tags = r#"{"models":[{"name":"m:latest","digest":"aa"}]}"#;
    [json(200, r#"{"details":{}}"#), json(200, tags)]
}

fn one_point() -> Reply {
    json(200, r#"{"data":[{"index":0,"embedding":[1.0,0.5]}]}"#)
}

/// [`looked_at`], with its letter read.
fn read_folder() -> TempDir {
    let dir = looked_at();
    for command in [&["approve", "1"][..], &["read"]] {
        knowledge(dir.path()).args(command).assert().success();
    }
    dir
}

/// Runs a command with the model for meaning that `server` plays.
fn with_meaning(dir: &Path, server: &FakeServer, command: &[&str]) -> assert_cmd::assert::Assert {
    let mut program = knowledge(dir);
    program.args(["--meaning", "m", "--meaning-url", &server.base_url]);
    program.args(command).assert().success()
}

#[test]
fn understood_files_are_found_by_meaning_and_status_says_so() {
    let dir = read_folder();
    let mut script = Vec::from(about_the_model());
    script.push(one_point());
    script.extend(about_the_model());
    script.extend(about_the_model());
    script.push(one_point());
    let server = FakeServer::script(script);
    let with_meaning = |command: &[&str]| with_meaning(dir.path(), &server, command);
    with_meaning(&["understand"]).stdout(contains("1 passages in"));
    // No word of the question is in the file.
    let question = ["ask", "--find", "Bis wann beliefert uns der Versorger?"];
    with_meaning(&question).stdout(contains("[1] Haus: Strom.txt"));
    // The server has said everything it had to say.
    with_meaning(&question).stdout(contains("searched by words only").and(contains("[1]").not()));
    knowledge(dir.path())
        .arg("status")
        .assert()
        .success()
        .stdout(contains("m understood 1 of 1 passages"));
}

#[test]
fn status_tells_why_a_passage_has_no_point_and_again_tries_it() {
    let dir = read_folder();
    let refused = || json(500, r#"{"error":"unsupported value: NaN"}"#);
    let mut script = Vec::from(about_the_model());
    // Refused twice, while the same model still answers for another text.
    for _ in 0..2 {
        script.push(refused());
        script.extend(about_the_model());
        script.push(one_point());
    }
    // --again asks for a point first, before it forgets anything.
    script.extend(about_the_model());
    script.push(one_point());
    script.extend(about_the_model());
    script.push(one_point());
    script.extend(about_the_model());
    let server = FakeServer::script(script);
    with_meaning(dir.path(), &server, &["understand"])
        .stdout(contains("1 the model gave no point for"));
    let status = || knowledge(dir.path()).arg("status").assert().success();
    status().stdout(contains("no point for 1 passages").and(contains("NaN")));
    with_meaning(dir.path(), &server, &["understand", "--again"])
        .stdout(contains("1 passages in").and(contains("0 the model gave no point for")));
    status().stdout(contains("m understood 1 of 1 passages").and(contains("no point").not()));
}

#[test]
fn understanding_needs_a_model_and_a_model_here() {
    let dir = looked_at();
    knowledge(dir.path())
        .arg("understand")
        .assert()
        .failure()
        .stderr(contains("no model for meaning is set"));
    knowledge(dir.path())
        .args([
            "--meaning",
            "m",
            "--meaning-url",
            "http://192.168.1.5:11434",
        ])
        .arg("understand")
        .assert()
        .failure()
        .stderr(contains("does not run on this computer"));
}

/// The folder's name says which model lies in it.
const MODEL_FOLDER: &str = "embeddinggemma_2-cpu";

#[test]
fn a_model_folder_that_is_none_is_named_and_costs_a_question_only_its_meaning() {
    let dir = read_folder();
    let folder = dir.path().join(MODEL_FOLDER);
    fs::create_dir(&folder).unwrap();
    let inside = |folder: &Path, command: &[&str]| {
        let mut program = knowledge(dir.path());
        program.arg("--meaning-dir").arg(folder).args(command);
        program.assert()
    };
    inside(&folder, &["understand"])
        .failure()
        .stderr(contains("could not be loaded").and(contains("model_quantized.onnx_data")));
    knowledge(dir.path())
        .current_dir(&folder)
        .args(["--meaning-dir", ".", "understand"])
        .assert()
        .failure()
        .stderr(contains("model_quantized.onnx_data"));
    inside(&folder, &["ask", "--find", "Wann endet der Stromvertrag?"])
        .success()
        .stdout(contains("[1] Haus: Strom.txt").and(contains("searched by words only")));
    inside(&dir.path().join("Haus"), &["understand"])
        .failure()
        .stderr(contains(
            "no model for meaning, which is embeddinggemma_2-cpu",
        ));
    knowledge(dir.path())
        .arg("--meaning-dir")
        .arg(&folder)
        .args(["--meaning", "m", "understand"])
        .assert()
        .failure()
        .stderr(contains("cannot be used with"));
}

#[test]
fn the_real_model_in_a_folder_finds_what_no_word_does() {
    let beside_the_lock = || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../resources/models");
    let models = std::env::var_os("KATAGLYPHIS_LLM_MODELS").filter(|dir| !dir.is_empty());
    let folder = models.map_or_else(beside_the_lock, PathBuf::from);
    let folder = folder.join(MODEL_FOLDER);
    if !folder.join("model.onnx").is_file() {
        // The riscv64 lane emulates its CPU, where this model takes many minutes; it does not fetch it.
        let required = cfg!(not(target_arch = "riscv64"))
            && std::env::var("KATAGLYPHIS_REQUIRE_MODEL").as_deref() == Ok("1");
        assert!(
            !required,
            "no {}: scripts/linux/fetch-models.sh --meaning fetches it",
            folder.display()
        );
        eprintln!("SKIP: no {}", folder.display());
        return;
    }
    let dir = read_folder();
    let inside = |command: &[&str]| {
        let mut program = knowledge(dir.path());
        program.arg("--meaning-dir").arg(&folder).args(command);
        program.assert().success()
    };
    inside(&["understand"]).stdout(contains("1 passages in"));
    inside(&["ask", "--find", "Jusqu'à quand ai-je de l'électricité ?"])
        .stdout(contains("[1] Haus: Strom.txt").and(contains("words only").not()));
}
