//! The model inside the program: how it shares the computer, with a scripted one, and what its folder must hold, with one
//! of a few numbers. The real model is asked where it is there.

#[path = "../../ort/tests/common/onnx.rs"]
mod onnx;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use kataglyphis_ort::ort_runtime::ensure_ort_loaded;
use kataglyphis_text::TextError;
use onnx::{bytes, constant, file, int, node, number, value, DYNAMIC, FLOAT, INT64};
use serde_json::{json, Value};

use crate::gate::Gate;
use crate::inside::{hash_of, Inside, Model, Part, Points, Recipe};
use crate::meaning_tests::{done, meaning, paths, point, read, understand, Model as Server};
use crate::tests::Lab;
use crate::{meaning_catalog, Control, Knowledge, KnowledgeError, LocalEmbedder};

const NAME: &str = "embeddinggemma-2";
const FOLDER: &str = "embeddinggemma_2-cpu";
const NEVER: Duration = Duration::from_secs(3_600);
const RENT: &str = "Was will der Vermieter?";

/// How the scripted model behaves, and what it saw.
#[derive(Default)]
struct Script {
    /// What one text of a job, one question and the loading take.
    text_takes: Duration,
    question_takes: Duration,
    load_takes: Duration,
    loads: AtomicUsize,
    texts: Mutex<Vec<String>>,
    /// Questions at work just now, and the texts of a job that began beside one.
    questions: AtomicUsize,
    begun_beside: AtomicUsize,
    /// At work just now, and the most at once so far.
    at_work: AtomicUsize,
    most: AtomicUsize,
}

impl Script {
    fn seen(&self) -> usize {
        self.texts.lock().unwrap().len()
    }

    fn loads(&self) -> usize {
        self.loads.load(Ordering::SeqCst)
    }
}

struct Scripted(Arc<Script>);

impl Points for Scripted {
    fn point(&self, text: &str) -> Result<Vec<f32>, TextError> {
        let Self(script) = self;
        let at_work = script.at_work.fetch_add(1, Ordering::SeqCst) + 1;
        script.most.fetch_max(at_work, Ordering::SeqCst);
        if text.starts_with("task: ") {
            script.questions.fetch_add(1, Ordering::SeqCst);
            std::thread::sleep(script.question_takes);
            script.questions.fetch_sub(1, Ordering::SeqCst);
        } else {
            if script.questions.load(Ordering::SeqCst) > 0 {
                script.begun_beside.fetch_add(1, Ordering::SeqCst);
            }
            std::thread::sleep(script.text_takes);
        }
        script.at_work.fetch_sub(1, Ordering::SeqCst);
        script.texts.lock().unwrap().push(text.into());
        match text.contains("kaputt") {
            true => Err(TextError::GenerationFailed("no point".into())),
            false => Ok(point(text, 64)),
        }
    }
}

fn scripted(script: &Arc<Script>, idle: Duration) -> Inside {
    let script = script.clone();
    let load = move || {
        script.loads.fetch_add(1, Ordering::SeqCst);
        std::thread::sleep(script.load_takes);
        Ok(Arc::new(Scripted(script.clone())) as Arc<dyn Points>)
    };
    Inside::with(NAME, Box::new(load), idle)
}

/// Letters of one passage each, about the rent.
fn letters(count: usize) -> Lab {
    let letters = (0..count).map(|i| (format!("{i}.txt"), format!("Miete {i}")));
    let letters: Vec<(String, String)> = letters.collect();
    let letters: Vec<(&str, &str)> = letters.iter().map(|(a, b)| (&**a, &**b)).collect();
    read(&letters)
}

fn with(lab: Lab, script: &Arc<Script>, workers: usize) -> Lab {
    let mut lab = lab.with_meaning(LocalEmbedder::of(scripted(script, NEVER)));
    knowledge(&mut lab).pace.workers = workers;
    lab
}

fn knowledge(lab: &mut Lab) -> &mut Knowledge {
    Arc::get_mut(&mut lab.knowledge).unwrap()
}

fn until(what: impl Fn() -> bool) {
    let start = Instant::now();
    while !what() {
        assert!(start.elapsed() < Duration::from_secs(20), "it never comes");
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Ends the job of a test that fails, which would wait for it for ever.
struct EndsWith<'a>(&'a Control);

impl Drop for EndsWith<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.0.stop();
        }
    }
}

/// Takes `work` out of a run of `understand`, and lets the run end.
fn beside_a_run(lab: &Lab, control: &Control, work: impl FnOnce()) -> crate::Understood {
    std::thread::scope(|scope| {
        let _test = EndsWith(control);
        let run = scope.spawn(|| lab.knowledge.understand(control).unwrap());
        work();
        run.join().unwrap()
    })
}

#[test]
fn points_of_a_server_and_of_this_program_are_the_same_model() {
    let (server, script) = (Server::start(), Arc::default());
    let files = [("a.txt", "Der Vermieter schreibt."), ("b.txt", "Ein Arzt.")];
    let lab = read(&files).with_meaning(server.embedder(NAME));
    assert_eq!(understand(&lab), done(2, 0));
    let lab = with(lab, &script, 0);
    let now = meaning(&lab);
    assert_eq!((now.understood, now.is_outdated), (2, false));
    assert_eq!(understand(&lab), done(0, 0));
    assert_eq!(paths(&lab, RENT), ["a.txt"]);
    lab.write("c.txt", "Die Wohnung ist kalt.");
    lab.look(1);
    lab.read();
    assert_eq!(understand(&lab), done(1, 0));
    let lab = lab.with_meaning(server.embedder(NAME));
    assert_eq!(paths(&lab, RENT).len(), 2);
}

#[test]
fn points_of_a_model_with_a_number_of_its_own_are_made_anew() {
    let script = Arc::default();
    let lab = with(letters(2), &script, 0);
    assert_eq!(understand(&lab), done(2, 0));
    let of_ollama = "UPDATE meaning_model SET digest = 'aa'";
    lab.knowledge.writer().execute_batch(of_ollama).unwrap();
    assert!(meaning(&lab).is_outdated);
    let changed = KnowledgeError::MeaningChanged(NAME.into());
    assert_eq!(understand(&lab), Err(changed));
}

#[test]
fn several_threads_make_the_points_and_each_text_gets_its_own() {
    let script = Arc::new(Script {
        text_takes: Duration::from_millis(5),
        ..Script::default()
    });
    let lab = Lab::new();
    let mut gate = Gate::new(&lab.knowledge, &Control::default());
    gate.workers = 3;
    let texts: Vec<String> = (0..40)
        .map(|i| {
            let topic = ["Miete", "Arzt", "Strand"][i % 3];
            format!("{topic} {}", "Wort ".repeat(i * 7 % 11))
        })
        .collect();
    let model = Arc::new(scripted(&script, NEVER));
    let points = model.embed_modestly(&texts, &gate).unwrap();
    let wanted: Vec<_> = texts.iter().map(|text| point(text, 64)).collect();
    assert_eq!(points, wanted);
    assert_eq!(script.most.load(Ordering::SeqCst), 3);
    assert_eq!(script.loads(), 1);
    assert_eq!(model.embed_modestly(&[], &gate), Ok(Vec::new()));
}

#[test]
fn a_question_stops_the_work_after_the_text_at_hand() {
    let script = Arc::new(Script {
        text_takes: Duration::from_millis(20),
        ..Script::default()
    });
    // One batch, so nothing but the look between two texts can help.
    let lab = with(letters(16), &script, 2);
    let ran = beside_a_run(&lab, &Control::default(), || {
        until(|| script.seen() >= 2);
        let answer = lab.knowledge.stand_aside();
        std::thread::sleep(Duration::from_millis(100));
        let before = script.seen();
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(script.seen(), before);
        assert!(before < 10, "{before}");
        drop(answer);
    });
    assert_eq!(Ok(ran), done(16, 0));
}

#[test]
fn a_question_gets_its_point_before_the_job_goes_on() {
    let script = Arc::new(Script {
        text_takes: Duration::from_millis(50),
        question_takes: Duration::from_secs(1),
        ..Script::default()
    });
    let lab = with(letters(48), &script, 2);
    beside_a_run(&lab, &Control::default(), || {
        until(|| meaning(&lab).understood > 0);
        assert_eq!(lab.knowledge.find(RENT, None).unwrap().words_only, None);
        // Each thread may have looked a moment before; without the wait it would be all that were left.
        let begun = script.begun_beside.load(Ordering::SeqCst);
        assert!(begun <= 2, "{begun}");
    });
}

#[test]
fn a_paused_batch_waits_too_and_a_stop_ends_the_pause() {
    let script = Arc::new(Script {
        text_takes: Duration::from_millis(20),
        ..Script::default()
    });
    let lab = with(letters(16), &script, 1);
    let control = Control::default();
    let ran = beside_a_run(&lab, &control, || {
        until(|| script.seen() >= 2);
        control.pause(true);
        std::thread::sleep(Duration::from_millis(100));
        let before = script.seen();
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(script.seen(), before);
        control.stop();
    });
    assert!(ran.stopped);
    assert_eq!(meaning(&lab).failed, BTreeMap::new());
}

#[test]
fn a_stop_waits_for_no_text_however_long_it_takes() {
    let script = Arc::new(Script {
        text_takes: Duration::from_secs(4),
        ..Script::default()
    });
    let lab = with(letters(16), &script, 2);
    let control = Control::default();
    let start = Instant::now();
    let ran = beside_a_run(&lab, &control, || {
        until(|| script.at_work.load(Ordering::SeqCst) > 0);
        control.stop();
    });
    assert!(ran.stopped);
    assert!(start.elapsed() < Duration::from_secs(1), "{start:?}");
    // The threads end with the texts they have, and take no further one.
    until(|| script.at_work.load(Ordering::SeqCst) == 0);
    std::thread::sleep(Duration::from_millis(50));
    assert_eq!(script.at_work.load(Ordering::SeqCst), 0);
}

#[test]
fn a_text_without_a_point_costs_only_itself() {
    let script = Arc::default();
    let files = [("a.txt", "Miete"), ("b.txt", "kaputt"), ("c.txt", "Arzt")];
    let lab = with(read(&files), &script, 2);
    assert_eq!(understand(&lab), done(2, 1));
    assert_eq!(meaning(&lab).failed.values().sum::<u64>(), 1);
}

#[test]
fn a_model_nobody_asks_gives_its_memory_back_and_comes_again() {
    let script = Arc::default();
    let model = Arc::new(scripted(&script, Duration::from_millis(200)));
    let ask = || model.embed(&["Miete".into()], None).unwrap();
    for _ in 0..8 {
        ask();
        std::thread::sleep(Duration::from_millis(50));
    }
    assert_eq!(script.loads(), 1, "every text counts as a use");
    until(|| !model.is_loaded());
    // Only the test holds the script now, and the loader.
    assert_eq!(Arc::strong_count(&script), 2);
    ask();
    assert_eq!(script.loads(), 2);
    until(|| !model.is_loaded());
}

#[test]
fn a_paused_job_keeps_no_model_in_the_memory() {
    let script = Arc::default();
    let idle = Duration::from_millis(200);
    let lab = Lab::new();
    let control = Control::default();
    let gate = Gate::new(&lab.knowledge, &control);
    let model = Arc::new(scripted(&script, idle));
    model.embed(&["Miete".into()], None).unwrap();
    control.pause(true);
    let texts = ["Miete".to_owned(), "Arzt".to_owned()];
    std::thread::scope(|scope| {
        let _test = EndsWith(&control);
        let job = scope.spawn(|| {
            model
                .embed_modestly(&texts, &gate)
                .map(|points| points.len())
        });
        until(|| !model.is_loaded());
        control.pause(false);
        assert_eq!(job.join().unwrap(), Ok(2));
    });
}

#[test]
fn a_question_does_not_wait_for_a_slow_loading_and_the_next_has_the_model() {
    let script = Arc::new(Script {
        load_takes: Duration::from_secs(2),
        ..Script::default()
    });
    let mut lab = with(letters(1), &script, 1);
    assert_eq!(understand(&lab), done(1, 0));
    let embedder = LocalEmbedder::of(scripted(&script, NEVER));
    let knowledge = knowledge(&mut lab);
    knowledge.pace.question_wait = Duration::from_millis(100);
    knowledge.embedder = Some(embedder);
    let start = Instant::now();
    let found = lab.knowledge.find("Miete", None).unwrap();
    assert!(start.elapsed() < Duration::from_secs(1), "{start:?}");
    assert_eq!(found.places.len(), 1, "its words still find it");
    let why = found.words_only.unwrap();
    assert!(matches!(
        why,
        KnowledgeError::Model(TextError::EndpointTimedOut(_))
    ));
    until(|| script.loads() == 2);
    std::thread::sleep(Duration::from_millis(2_100));
    assert_eq!(paths(&lab, RENT), ["0.txt"]);
    assert_eq!(script.loads(), 2, "loaded once for both questions");
}

/// What a search says when the folder is no model.
fn refused(folder: &Path) -> String {
    let lab = letters(1);
    let index = [
        "INSERT INTO meaning_model VALUES (1, 'embeddinggemma-2', '', 'task: search result | query: ',
             'title: {title} | text: ', 0.69, 1200, 768)",
        "INSERT INTO meaning VALUES (0, 1, 0, zeroblob(768), NULL)",
    ];
    lab.knowledge
        .writer()
        .execute_batch(&index.join(";"))
        .unwrap();
    let lab = lab.with_meaning(LocalEmbedder::inside(FOLDER, folder).unwrap());
    let found = lab.knowledge.find("Miete", None).unwrap();
    assert_eq!(found.places.len(), 1, "its words still find it");
    found.words_only.unwrap().to_string()
}

#[test]
fn a_folder_without_the_model_is_refused_at_once_and_blames_no_passage() {
    let dir = tempfile::tempdir().unwrap();
    let embedder = LocalEmbedder::inside(FOLDER, dir.path()).unwrap();
    let mut lab = letters(3).with_meaning(embedder);
    // A server would get so much time to come back.
    knowledge(&mut lab).pace.model_wait = Duration::from_secs(3);
    let start = Instant::now();
    let why = understand(&lab).unwrap_err();
    assert!(start.elapsed() < Duration::from_secs(10));
    let KnowledgeError::Model(TextError::ModelLoadFailed(why)) = why else {
        panic!("{why:?}")
    };
    assert!(why.contains("model_quantized.onnx_data"), "{why}");
    assert_eq!(meaning(&lab).failed, BTreeMap::new());
    assert!(refused(dir.path()).contains("model_quantized.onnx_data"));
    // A download that was cut in the middle.
    fs::write(dir.path().join("model_quantized.onnx_data"), [7; 100]).unwrap();
    assert!(refused(dir.path()).contains("has 100 bytes, not 313724928"));
}

#[test]
fn every_model_of_the_lock_can_be_fetched_and_run_and_none_of_them_talks() {
    let models = meaning_catalog();
    assert_eq!(models.len(), 1);
    let model = &models[0];
    assert_eq!(model.name(), Some(FOLDER));
    let release = "https://github.com/Kataglyphis/ModelANT/releases/download/";
    assert!(model.url.starts_with(release) && model.url.ends_with(&model.file));
    assert!(LocalEmbedder::inside(FOLDER, Path::new("x")).is_ok());
    let talks = kataglyphis_text::download::catalog();
    assert!(talks.iter().all(|other| other.name() != Some(FOLDER)));
    // A row without a recipe would be left out without a word.
    let lock = include_str!("../../../resources/models/meaning.lock");
    let rows = lock.lines().filter(|line| !line.starts_with('#'));
    assert_eq!(rows.count(), models.len());
}

#[test]
fn only_a_model_of_the_catalog_runs_inside() {
    let refused = LocalEmbedder::inside("qwen3_0_6b-cpu", Path::new("x")).err();
    let KnowledgeError::Model(TextError::ModelLoadFailed(why)) = refused.unwrap() else {
        panic!("not the model's failure")
    };
    assert!(why.contains(FOLDER), "{why}");
}

/// The place of ONNX Runtime decides whether a test can run; the image has it always.
fn has_onnx_runtime() -> bool {
    match ensure_ort_loaded() {
        Ok(_) => true,
        Err(why) => {
            let is_required = std::env::var("KATAGLYPHIS_REQUIRE_MODEL").as_deref() == Ok("1");
            assert!(!is_required, "{why:#}");
            eprintln!("SKIP: no chain ONNX Runtime loads here: {why:#}");
            false
        }
    }
}

/// A point of four numbers: the middle of the tokens' own numbers, 1, 0 and the first one turned around.
fn tiny_graph(output: &str) -> Vec<u8> {
    let table = (0..8_u8).flat_map(|id| {
        let id = f32::from(id);
        [id, 1.0, 0.0, -id]
    });
    let table: Vec<u8> = table.flat_map(f32::to_le_bytes).collect();
    let axis = [bytes(1, b"axes"), number(8, 1), number(20, 7)].concat();
    let axis = |keep| [bytes(5, &axis), int("keepdims", keep)];
    let row = |name| value(name, INT64, &[DYNAMIC, DYNAMIC]);
    let graph = [
        bytes(1, &node("Gather", &["table", "input_ids"], &["rows"], &[])),
        bytes(1, &node("ReduceMean", &["rows"], &["middle"], &axis(0))),
        bytes(
            1,
            &node("Cast", &["attention_mask"], &["mask"], &[int("to", FLOAT)]),
        ),
        bytes(1, &node("ReduceMean", &["mask"], &["one"], &axis(1))),
        bytes(1, &node("Mul", &["middle", "one"], &[output], &[])),
        bytes(2, b"tiny"),
        bytes(5, &constant("table", FLOAT, &[8, 4], &table)),
        bytes(11, &row("input_ids")),
        bytes(11, &row("attention_mask")),
        bytes(12, &value(output, FLOAT, &[DYNAMIC, 4])),
    ];
    file(&graph.concat(), &[])
}

fn tiny_tokenizer() -> String {
    let mark = |name: &str| json!({ "SpecialToken": { "id": name, "type_id": 0 } });
    let words = |name: &str, type_id: u8| json!({ "Sequence": { "id": name, "type_id": type_id } });
    let special = |name: &str, id: u8| json!({ "id": name, "ids": [id], "tokens": [name] });
    let added = [("<pad>", 0), ("<eos>", 1), ("<bos>", 2), ("<unk>", 3)];
    let added = added.map(|(name, id)| {
        json!({ "id": id, "content": name, "single_word": false, "lstrip": false, "rstrip": false,
            "normalized": false, "special": true })
    });
    json!({
        "version": "1.0", "truncation": null, "padding": null, "added_tokens": added,
        "normalizer": null, "pre_tokenizer": null, "decoder": null,
        "post_processor": {
            "type": "TemplateProcessing",
            "single": [mark("<bos>"), words("A", 0), mark("<eos>")],
            "pair": [mark("<bos>"), words("A", 0), mark("<eos>"), words("B", 1), mark("<eos>")],
            "special_tokens": { "<bos>": special("<bos>", 2), "<eos>": special("<eos>", 1) }
        },
        "model": {
            "type": "BPE", "dropout": null, "unk_token": "<unk>", "continuing_subword_prefix": null,
            "end_of_word_suffix": null, "fuse_unk": true, "byte_fallback": false, "ignore_merges": false,
            "vocab": { "<pad>": 0, "<eos>": 1, "<bos>": 2, "<unk>": 3, "a": 4, "b": 5, "ab": 6, "c": 7 },
            "merges": ["a b"]
        }
    })
    .to_string()
}

/// The recipe of the files as they lie in `folder` now.
fn recipe(folder: &Path) -> &'static Recipe {
    let part = |name| {
        let path = folder.join(name);
        Part {
            name,
            bytes: path.metadata().unwrap().len(),
            sha256: hash_of(&path).unwrap().leak(),
        }
    };
    let parts = vec![part("tokenizer.json")];
    Box::leak(Box::new(Recipe {
        folder: "tiny",
        name: "tiny",
        numbers: 4,
        longest: 5,
        end: 1,
        parts: parts.leak(),
    }))
}

fn tiny() -> (tempfile::TempDir, &'static Recipe) {
    let dir = tempfile::tempdir().unwrap();
    fs::write(
        dir.path().join("model.onnx"),
        tiny_graph("sentence_embedding"),
    )
    .unwrap();
    fs::write(dir.path().join("tokenizer.json"), tiny_tokenizer()).unwrap();
    let recipe = recipe(dir.path());
    (dir, recipe)
}

#[test]
fn a_text_goes_through_the_tokenizer_and_the_graph() {
    if !has_onnx_runtime() {
        return;
    }
    let (dir, recipe) = tiny();
    let model = Model::load(recipe, dir.path()).unwrap();
    // The marks around it are tokens like the others: 2, 6, 7, 1.
    assert_eq!(model.tokens("abc").unwrap(), [2, 6, 7, 1]);
    let length = 33_f32.sqrt();
    let wanted = [4.0, 1.0, 0.0, -4.0].map(|number| number / length);
    assert_eq!(model.point("abc").unwrap(), wanted);
    // One that is too long loses its end, and no mark.
    assert_eq!(model.tokens("aaaaaaaa").unwrap(), [2, 4, 4, 4, 1]);
    std::thread::scope(|scope| {
        for (text, middle) in [("abc", 4.0), ("c", 10.0 / 3.0), ("", 1.5), ("aa", 2.75)] {
            let model = &model;
            scope.spawn(move || {
                for _ in 0..50 {
                    let point = model.point(text).unwrap();
                    assert!((point[0] / point[1] - middle).abs() < 1e-5, "{text}");
                }
            });
        }
    });
}

#[test]
fn files_that_are_not_the_model_s_are_refused() {
    if !has_onnx_runtime() {
        return;
    }
    let refused = |damage: &dyn Fn(&Path)| {
        let (dir, recipe) = tiny();
        damage(dir.path());
        match Model::load(recipe, dir.path()).map(drop) {
            Err(TextError::ModelLoadFailed(why)) => why,
            loaded => panic!("{loaded:?}"),
        }
    };
    let why = refused(&|dir| {
        let file = dir.join("tokenizer.json");
        let whole = fs::read_to_string(&file).unwrap();
        // As long as before, and still a tokenizer.
        fs::write(file, whole.replace("\"c\":7", "\"d\":7")).unwrap();
    });
    assert_eq!(why, "tokenizer.json is damaged");
    let why = refused(&|dir| fs::write(dir.join("model.onnx"), "no graph").unwrap());
    assert!(why.starts_with("model.onnx: "), "{why}");
    let why = refused(&|dir| fs::write(dir.join("model.onnx"), tiny_graph("logits")).unwrap());
    assert_eq!(why, "model.onnx is not the one of tiny");
    let why = refused(&|dir| fs::write(dir.join("tokenizer.json"), "{}").unwrap());
    assert!(why.starts_with("tokenizer.json has 2 bytes"), "{why}");
}

/// Where the archive of `meaning.lock` is unpacked, as the other models are.
fn real_model() -> Option<PathBuf> {
    let beside_the_lock = || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../resources/models");
    let models = std::env::var_os("KATAGLYPHIS_LLM_MODELS").filter(|dir| !dir.is_empty());
    let folder = models.map_or_else(beside_the_lock, PathBuf::from);
    let folder = folder.join(FOLDER);
    if folder.join("tokenizer.json").is_file() && has_onnx_runtime() {
        return Some(folder);
    }
    // The riscv64 lane emulates its CPU, where this model takes many minutes; it does not fetch it.
    let required = cfg!(not(target_arch = "riscv64"))
        && std::env::var("KATAGLYPHIS_REQUIRE_MODEL").as_deref() == Ok("1");
    assert!(
        !required,
        "no {}: scripts/linux/fetch-models.sh --meaning fetches it",
        folder.display()
    );
    eprintln!("SKIP: no {}", folder.display());
    None
}

fn cosine(a: &[f32], b: &[f32]) -> f32 {
    let of = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f32>();
    of(a, b) / (of(a, a) * of(b, b)).sqrt()
}

/// Little-endian numbers in base64.
fn decoded(base64: &str) -> Vec<f32> {
    let digit = |byte: u8| match byte {
        b'A'..=b'Z' => byte - b'A',
        b'a'..=b'z' => byte - b'a' + 26,
        b'0'..=b'9' => byte - b'0' + 52,
        b'+' => 62,
        _ => 63,
    };
    let bits = |four: &[u8]| {
        let bits = four
            .iter()
            .fold(0_u32, |bits, byte| bits << 6 | u32::from(digit(*byte)));
        (bits << (6 * (4 - four.len()))).to_be_bytes()[1..four.len()].to_vec()
    };
    let digits = base64.trim_end_matches('=').as_bytes();
    let bytes: Vec<u8> = digits.chunks(4).flat_map(bits).collect();
    let numbers = bytes.as_chunks::<4>().0.iter();
    numbers.map(|number| f32::from_le_bytes(*number)).collect()
}

/// ModelANT's contract of the model; its points come from the server's file, so an index made there fits.
#[test]
fn the_real_model_gives_the_points_of_its_contract() {
    let Some(folder) = real_model() else {
        return;
    };
    let contract = include_str!("../../../third_party/ModelANT/contracts/text-embedding-v1.json");
    let contract: Value = serde_json::from_str(contract).unwrap();
    let embedder = LocalEmbedder::inside(FOLDER, &folder).unwrap();
    for case in contract["cases"].as_array().unwrap() {
        let name = &case["name"];
        let times = case["times"].as_u64().unwrap_or(0) as usize;
        let piece = case["piece"].as_str().unwrap_or("").repeat(times);
        let text = format!("{}{piece}", case["text"].as_str().unwrap());
        let point = embedder.embed(&[text]).unwrap().remove(0);
        let nearness = cosine(&point, &decoded(case["point"].as_str().unwrap()));
        assert!(
            f64::from(nearness) >= case["min_cosine"].as_f64().unwrap(),
            "{name}: {nearness}"
        );
    }
    for search in contract["searches"].as_array().unwrap() {
        let point = |name: &Value| {
            let cases = contract["cases"].as_array().unwrap().iter();
            let case = cases.clone().find(|case| case["name"] == *name).unwrap();
            let text = case["text"].as_str().unwrap().to_owned();
            embedder.embed(&[text]).unwrap().remove(0)
        };
        let question = point(&search["question"]);
        let near = search["nearest_first"].as_array().unwrap().iter();
        let near: Vec<f32> = near.map(|name| cosine(&question, &point(name))).collect();
        assert!(near.is_sorted_by(|a, b| a > b), "{near:?}");
    }
}

#[test]
fn the_real_model_finds_a_letter_that_says_it_in_other_words() {
    let Some(folder) = real_model() else {
        return;
    };
    let files = [
        (
            "Wohnung/Schreiben.txt",
            "Zum Mai steigt der monatliche Betrag auf 910 Euro.",
        ),
        ("Tiere/Pass.txt", "Der Hund bekam seine Spritze im Juni."),
        (
            "Reise/Plan.txt",
            "Wir fahren mit dem Zug nach Dänemark ans Meer.",
        ),
    ];
    let lab = read(&files);
    let lab = lab.with_meaning(LocalEmbedder::inside(FOLDER, &folder).unwrap());
    assert_eq!(understand(&lab), done(3, 0));
    let first = |question: &str| paths(&lab, question)[0].clone();
    assert_eq!(first("Wie teuer wird die Miete?"), "Wohnung/Schreiben.txt");
    assert_eq!(
        first("Quand le chien a-t-il été vacciné ?"),
        "Tiere/Pass.txt"
    );
}
