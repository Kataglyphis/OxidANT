//! The program from the first folder to an answer, against a scripted model server.

use std::fs;
use std::path::Path;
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
        .stdout("[1] Haus: Strom.txt\n\nAm 31.12.2027 [1].\n")
        .stderr(contains("cited [1]"));
}

#[test]
fn a_measurement_prints_numbers_and_shows_the_files_only_when_asked() {
    let dir = looked_at();
    let path = dir.path().join("Haus/Zimtlaterne.txt");
    let thanks = "Wir danken und grüßen aus der Ferne. ".repeat(10);
    fs::write(
        &path,
        format!("Der Quarzvogel wohnt in Musterstadt. {thanks}"),
    )
    .unwrap();
    let file = fs::File::options().write(true).open(&path).unwrap();
    file.set_modified(std::time::SystemTime::now() - Duration::from_secs(3_600))
        .unwrap();
    for args in [&["look"][..], &["approve", "1"], &["read"]] {
        knowledge(dir.path()).args(args).assert().success();
    }
    let measure = |more: &[&str]| {
        let mut script = vec![(404, "text/plain".into(), String::new())];
        script.extend(["Wo wohnt der Quarzvogel?", "JA"].map(|reply| {
            let body = chat_stream(&[reply], "stop", 9);
            (200, "text/event-stream".into(), body)
        }));
        let server = FakeServer::script(script);
        let output = knowledge(dir.path())
            .env("RUST_LOG", "trace")
            .args(["measure", "--model", "m", "--base-url", &server.base_url])
            .args(more)
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        let said = String::from_utf8(output.stdout).unwrap();
        (said, String::from_utf8_lossy(&output.stderr).into_owned())
    };
    let (said, logged) = measure(&[]);
    assert_eq!(
        said,
        "1: place 1\n\
         1 questions: right file among the places 1, in the first place 1\n\
         0 missed: another passage answers 0, listed by name 0\n\
         not asked: 0 passages the model declined, 1 files without a passage\n"
    );
    for word in ["Zimtlaterne", "Quarzvogel", "Musterstadt"] {
        assert!(!logged.contains(word), "{word} in {logged}");
    }
    let (said, _) = measure(&["--show"]);
    assert!(said.contains("Wo wohnt der Quarzvogel?") && said.contains("Zimtlaterne.txt"));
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
    system.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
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
    // Refused twice, while the server still answers for another text.
    script.extend([refused(), one_point(), refused(), one_point()]);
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
