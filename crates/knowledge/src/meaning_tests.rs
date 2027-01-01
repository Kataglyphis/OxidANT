//! Search by meaning, with a scripted model whose points show the topics a text touches.

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use kataglyphis_text::endpoint::Endpoint;
use serde_json::{json, Value};

use crate::meaning::{keep, Asked, Pointed, BLOCK};
use crate::prompt::fit;
use crate::tests::Lab;
use crate::{Ask, Control, KnowledgeError, LocalEmbedder, Meaning, NewSource, Understood};

/// Words of one row mean the same to the model.
const TOPICS: [&[&str]; 4] = [
    &["kfz", "haftpflicht", "auto", "blechschaden"],
    &["miete", "wohnung", "vermieter"],
    &["impfung", "arzt", "spritze"],
    &["urlaub", "strand", "ferien"],
];

pub(crate) fn point(text: &str, numbers: usize) -> Vec<f32> {
    let text = text.to_lowercase();
    let mut point = vec![0.0; numbers];
    for (topic, numbers) in TOPICS.iter().zip(point.chunks_mut(numbers / TOPICS.len())) {
        let touched = topic.iter().any(|word| text.contains(word));
        numbers.fill(if touched { 1.0 } else { -0.01 });
    }
    point
}

/// How the model server behaves, and what it was asked.
pub(crate) struct Manner {
    /// The numbers of a point.
    pub(crate) numbers: usize,
    pub(crate) digest: &'static str,
    /// Where it hands its texts on to.
    remote_host: &'static str,
    /// Refuses a request that holds this, as Ollama does when a point is no number; an empty word is in every request.
    pub(crate) breaks_on: Option<&'static str>,
    /// So many requests from now on fail, whatever they hold.
    fails: usize,
    requests: usize,
    /// Stopped with the first request after `texts` holds something.
    pub(crate) stops: Option<Arc<Control>>,
    /// Every text it gave a point for.
    pub(crate) texts: Vec<String>,
}

/// A model server that answers as often as it is asked.
pub(crate) struct Model {
    base_url: String,
    manner: Arc<Mutex<Manner>>,
}

impl Model {
    pub(crate) fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let model = Self {
            base_url: format!("http://{}", listener.local_addr().unwrap()),
            manner: Arc::new(Mutex::new(Manner {
                numbers: 64,
                digest: "aa",
                remote_host: "",
                breaks_on: None,
                fails: 0,
                requests: 0,
                stops: None,
                texts: Vec::new(),
            })),
        };
        let manner = model.manner.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                answer(stream, &manner);
            }
        });
        model
    }

    pub(crate) fn manner(&self) -> MutexGuard<'_, Manner> {
        self.manner.lock().unwrap()
    }

    pub(crate) fn embedder(&self, name: &str) -> LocalEmbedder {
        let mut endpoint = Endpoint::new(&self.base_url);
        endpoint.model = Some(name.into());
        LocalEmbedder::server(endpoint).unwrap()
    }
}

fn answer(mut stream: TcpStream, manner: &Mutex<Manner>) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let (mut head, mut length) = (String::new(), 0);
    while !head.ends_with("\r\n\r\n") {
        let from = head.len();
        if reader.read_line(&mut head).unwrap_or(0) == 0 {
            return;
        }
        if let Some(value) = head[from..].to_lowercase().strip_prefix("content-length:") {
            length = value.trim().parse().unwrap();
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    let asked: Value = serde_json::from_slice(&body).unwrap_or_default();
    let mut manner = manner.lock().unwrap();
    let (status, reply) = if head.starts_with("GET /api/tags ") {
        let models = ["m:latest", "nomic-embed-text:latest"];
        let models = models.map(|name| json!({ "name": name, "digest": manner.digest }));
        (200, json!({ "models": models }))
    } else if let Some(input) = asked["input"].as_array() {
        embed(&mut manner, input)
    } else {
        (
            200,
            json!({ "details": {}, "remote_host": manner.remote_host }),
        )
    };
    drop(manner);
    let reply = reply.to_string();
    let _ = write!(
        stream,
        "HTTP/1.1 {status} x\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reply}",
        reply.len()
    );
}

fn embed(manner: &mut Manner, input: &[Value]) -> (u16, Value) {
    manner.requests += 1;
    let input: Vec<&str> = input.iter().map(|text| text.as_str().unwrap()).collect();
    let is_broken = |word: &str| input.iter().any(|text| text.contains(word));
    if manner.fails > 0 || manner.breaks_on.is_some_and(is_broken) {
        manner.fails = manner.fails.saturating_sub(1);
        return (500, json!({ "error": "unsupported value: NaN" }));
    }
    if let Some(control) = manner.stops.iter().find(|_| !manner.texts.is_empty()) {
        control.stop();
    }
    manner.texts.extend(input.iter().map(ToString::to_string));
    let numbers = manner.numbers;
    let points = input.iter().enumerate();
    let points = points.map(|(at, text)| json!({ "index": at, "embedding": point(text, numbers) }));
    (200, json!({ "data": points.collect::<Vec<_>>() }))
}

const FILES: [(&str, &str); 4] = [
    (
        "Ordner/a.txt",
        "Die Kfz-Haftpflicht kostet 412 Euro im Jahr.",
    ),
    (
        "Ordner/b.txt",
        "Der Vermieter erhöht zum Mai den Betrag auf 910 Euro.",
    ),
    ("Ordner/c.txt", "Die Impfung gegen Tetanus war im Juni."),
    ("Ordner/d.txt", "Wir fahren an den Strand nach Dänemark."),
];
/// Asks for the first of them in none of its words.
const CAR: &str = "Was zahlen wir für die Versicherung bei Blechschaden?";

pub(crate) fn read(files: &[(&str, &str)]) -> Lab {
    let lab = Lab::new();
    files.iter().for_each(|(path, text)| lab.write(path, text));
    lab.look(lab.add());
    lab.read();
    lab
}

fn letters(count: usize) -> Lab {
    let lab = Lab::new();
    for i in 0..count {
        lab.write(&format!("{i}.txt"), &format!("Brief {i} vom Vermieter"));
    }
    lab.look(lab.add());
    lab.read();
    lab
}

pub(crate) fn understand(lab: &Lab) -> Result<Understood, KnowledgeError> {
    lab.knowledge.understand(&Control::default())
}

pub(crate) fn done(passages: u64, failed: u64) -> Result<Understood, KnowledgeError> {
    Ok(Understood {
        passages,
        failed,
        stopped: false,
    })
}

pub(crate) fn meaning(lab: &Lab) -> Meaning {
    lab.knowledge.meaning().unwrap()
}

fn understood(model: &Model, files: &[(&str, &str)]) -> Lab {
    let lab = read(files).with_meaning(model.embedder("m"));
    assert_eq!(understand(&lab), done(files.len() as u64, 0));
    lab
}

pub(crate) fn paths(lab: &Lab, question: &str) -> Vec<String> {
    let found = lab.knowledge.find(question, None).unwrap();
    assert_eq!(found.words_only, None);
    let places = found.places.into_iter();
    places.map(|place| place.file.path).collect()
}

/// Why the search knew words only.
fn words_only(lab: &Lab) -> Option<KnowledgeError> {
    let found = lab.knowledge.find("Wann war die Impfung?", None).unwrap();
    assert_eq!(
        found.places[0].file.path, "Ordner/c.txt",
        "the words still find it"
    );
    found.words_only
}

#[test]
fn a_question_finds_a_file_it_shares_no_word_with() {
    assert!(
        paths(&read(&FILES), CAR).is_empty(),
        "words alone find nothing"
    );
    let model = Model::start();
    assert_eq!(paths(&understood(&model, &FILES), CAR), ["Ordner/a.txt"]);
}

#[test]
fn what_is_about_something_else_is_no_hit() {
    let model = Model::start();
    let lab = understood(&model, &FILES);
    assert!(paths(&lab, "Wer gewann die Weltmeisterschaft?").is_empty());
}

#[test]
fn a_page_both_lists_know_comes_first() {
    let model = Model::start();
    // Equally near pages stand in the order of reading, which the clock decides: only the sum may put "both" first.
    let files = [
        ("words.txt", "Allianz, Allianz und Allianz."),
        ("meaning.txt", "Unser Auto."),
        ("both.txt", "Das Auto ist bei der Allianz."),
    ];
    let lab = understood(&model, &files);
    let first = |ranking: &str| {
        let question = "Was zahlt die Allianz bei Blechschaden?";
        let embedder = lab.knowledge.embedder.as_ref().unwrap();
        let point = lab.knowledge.point_of(embedder, question, None).unwrap();
        let ranking = ranking.parse().unwrap();
        let found = lab
            .knowledge
            .search(question, None, Some(point), &ranking, 5);
        found.unwrap().places[0].file.path.clone()
    };
    assert_eq!(first("meaning=off,names=off"), "words.txt");
    assert_eq!(first("names=off"), "both.txt");
}

#[test]
fn of_bills_that_lie_near_the_newest_is_found_first() {
    let model = Model::start();
    // The older one lies nearer.
    let files = [
        (
            "Auto/Beitrag 2022.txt",
            "Kfz-Haftpflicht: 398 Euro im Jahr.",
        ),
        ("Auto/Beitrag 2023.txt", HALF_ABOUT_CARS),
    ];
    let lab = understood(&model, &files);
    let (old, new) = (files[0].0, files[1].0);
    assert_eq!(paths(&lab, CAR), [new, old]);
    for question in [
        "Was zahlten wir 2022 für die Versicherung bei Blechschaden?",
        "Was war der erste Beitrag für die Versicherung bei Blechschaden?",
    ] {
        assert_eq!(paths(&lab, question), [old, new], "{question}");
    }
}

/// Less near to [`CAR`] than a text about cars alone, and near enough.
const HALF_ABOUT_CARS: &str = "Kfz-Haftpflicht und Miete: 412 Euro im Jahr.";

#[test]
fn a_paper_is_found_behind_a_library_that_lies_nearer() {
    let model = Model::start();
    let book = "Die Kfz-Haftpflicht der Flotte nach dem Handbuch. ".repeat(75_000);
    let lab = read(&[("Handbuch.txt", &book), ("Brief.txt", HALF_ABOUT_CARS)]);
    let lab = lab.with_meaning(model.embedder("m"));
    assert!(understand(&lab).unwrap().passages > 1_500);
    assert!(paths(&lab, CAR).contains(&"Brief.txt".into()));
}

#[test]
fn hidden_files_take_no_place_from_a_visible_one() {
    let model = Model::start();
    let lab = Lab::new();
    for i in 0..1_500 {
        lab.write(
            &format!("Privat/{i}.txt"),
            &format!("Kfz-Haftpflicht Nummer {i}"),
        );
    }
    lab.write("Brief.txt", HALF_ABOUT_CARS);
    lab.look(lab.add());
    lab.read();
    let lab = lab.with_meaning(model.embedder("m"));
    assert_eq!(understand(&lab), done(1_501, 0));
    lab.knowledge
        .put_source(&NewSource {
            id: Some(1),
            skip: vec!["Privat".into()],
            ..lab.source()
        })
        .unwrap();
    // Nothing was erased yet.
    assert_eq!(lab.count("SELECT count(*) FROM meaning"), 1_501);
    assert_eq!(paths(&lab, CAR), ["Brief.txt"]);
}

#[test]
fn an_answer_in_the_second_half_of_a_page_is_shown() {
    let model = Model::start();
    let filler = "Hier steht wenig von Belang. ".repeat(50);
    let answer = "Die Kfz-Haftpflicht kostet 412 Euro im Jahr.";
    let page = format!("{filler}{answer} Und noch ein Satz am Ende.");
    assert!((1_400..2_400).contains(&page.len()));
    let lab = understood(&model, &[("a.txt", &page)]);
    let found = lab.knowledge.find(CAR, None).unwrap();
    assert!(found.places[0].excerpt.contains(answer), "{found:?}");
    let ask = Ask {
        question: CAR.into(),
        ..Ask::default()
    };
    // So little room that the excerpt shrinks.
    let prompt = fit(&ask, &found, Some(350)).unwrap().messages;
    let shown = &prompt.last().unwrap().content;
    assert!(shown.contains(answer) && shown.len() < 1_100, "{shown}");
}

#[test]
fn a_page_only_its_meaning_found_is_shown_there_whatever_word_stands_elsewhere() {
    let model = Model::start();
    let filler = "Hier steht wenig von Belang. ".repeat(50);
    let answer = "Die Kfz-Haftpflicht kostet 412 Euro im Jahr.";
    let page = format!("Versicherung. {filler}{answer} Und noch ein Satz am Ende.");
    // So many pages say the word more often that it does not lead to this one.
    let others = (0..70).map(|i| (format!("{i}.txt"), format!("Versicherung Nummer {i}")));
    let others: Vec<(String, String)> = others.collect();
    let mut files = vec![("Brief.txt", &*page)];
    files.extend(others.iter().map(|(path, text)| (&**path, &**text)));
    let lab = understood(&model, &files);
    let found = lab.knowledge.find(CAR, None).unwrap();
    let mut places = found.places.iter();
    let place = places.find(|place| place.file.path == "Brief.txt");
    assert!(place.unwrap().excerpt.contains(answer), "{place:?}");
}

#[test]
fn points_are_found_in_every_block() {
    let model = Model::start();
    let lab = understood(&model, &FILES[..1]);
    for block in 1..5 {
        // As if a block of points had come in between.
        let points = lab.knowledge.writer().execute(
            "INSERT INTO meaning VALUES (?1, 1, 0, zeroblob(64), NULL)",
            [block * BLOCK + 7],
        );
        assert_eq!(points, Ok(1));
        lab.write(
            &format!("Ordner/{block}.txt"),
            &format!("{block}. Kfz-Brief"),
        );
        lab.look(1);
        lab.read();
        assert_eq!(understand(&lab), done(1, 0));
    }
    let mut found = paths(&lab, CAR);
    found.sort();
    let all = ["1.txt", "2.txt", "3.txt", "4.txt", "a.txt"];
    assert_eq!(found, all.map(|name| format!("Ordner/{name}")));
}

#[test]
fn a_page_with_two_near_stretches_stands_there_once() {
    let model = Model::start();
    let page = "Die Kfz-Haftpflicht steht hier in jedem Satz. ".repeat(50);
    let lab = understood(&model, &[("a.txt", &page), ("b.txt", HALF_ABOUT_CARS)]);
    assert_eq!(lab.count("SELECT count(*) FROM meaning"), 4);
    assert_eq!(paths(&lab, CAR), ["a.txt", "b.txt"]);
}

#[test]
fn a_question_that_goes_on_takes_the_one_before_along() {
    let model = Model::start();
    let lab = understood(&model, &FILES);
    let find = |question: &str| {
        let found = lab.knowledge.find(question, Some(CAR)).unwrap();
        let asked = model.manner().texts.last().unwrap().clone();
        (found.places.len(), asked)
    };
    assert_eq!(find("Und wie viel?"), (1, format!("{CAR} Und wie viel?")));
    let own = "Wer gewann die Weltmeisterschaft im Fußball?";
    assert_eq!(find(own), (0, own.into()));
}

#[test]
fn a_whole_page_as_a_question_is_cut() {
    let model = Model::start();
    let lab = understood(&model, &FILES);
    let page = format!("{CAR} {}", "Weltmeisterschaft im Fußball. ".repeat(200));
    assert_eq!(paths(&lab, &page), ["Ordner/a.txt"]);
    assert_eq!(model.manner().texts.last().unwrap().chars().count(), 600);
}

#[test]
fn a_stopped_run_goes_on_and_asks_for_no_point_twice() {
    let model = Model::start();
    let lab = letters(40).with_meaning(model.embedder("m"));
    let stopped = Control::default();
    stopped.stop();
    assert!(lab.knowledge.understand(&stopped).unwrap().stopped);
    assert_eq!(meaning(&lab).understood, 0);
    assert_eq!(understand(&lab), done(40, 0));
    assert_eq!(understand(&lab), done(0, 0));
    assert_eq!(model.manner().texts.len(), 40);
    let whole = Meaning {
        model: Some("m".into()),
        asked: Some("m".into()),
        passages: 40,
        understood: 40,
        failed: BTreeMap::new(),
        is_outdated: false,
    };
    assert_eq!(meaning(&lab), whole);
}

#[test]
fn a_paused_run_asks_for_nothing_until_it_goes_on() {
    let model = Model::start();
    let lab = letters(3).with_meaning(model.embedder("m"));
    let control = Control::default();
    control.pause(true);
    std::thread::scope(|scope| {
        let run = scope.spawn(|| lab.knowledge.understand(&control));
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(model.manner().texts, [""; 0]);
        control.pause(false);
        assert_eq!(run.join().unwrap(), done(3, 0));
    });
}

#[test]
fn a_search_by_words_asks_no_model() {
    let model = Model::start();
    let lab = understood(&model, &FILES);
    model.manner().texts.clear();
    let found = lab.knowledge.find_by_words("Wann war die Impfung?", None);
    let found = found.unwrap();
    assert_eq!(found.places[0].file.path, "Ordner/c.txt");
    assert_eq!(found.words_only, None);
    assert_eq!(model.manner().texts, [""; 0]);
}

#[test]
fn a_passage_the_model_breaks_on_costs_only_itself_until_it_is_tried_again() {
    let model = Model::start();
    model.manner().breaks_on = Some("kaputt");
    let mut files = FILES.to_vec();
    files.push(("Ordner/e.txt", "Hier geht das Modell kaputt."));
    let lab = read(&files).with_meaning(model.embedder("m"));
    assert_eq!(understand(&lab), done(4, 1));
    let failed = meaning(&lab).failed;
    let (why, passages) = failed.first_key_value().unwrap();
    assert!(why.contains("HTTP 500") && why.contains("NaN"), "{why}");
    assert_eq!((failed.len(), *passages), (1, 1));
    model.manner().breaks_on = None;
    assert_eq!(understand(&lab), done(0, 0), "its reason is kept");
    lab.knowledge.forget_meaning(&Control::default()).unwrap();
    assert_eq!(
        meaning(&lab).understood,
        4,
        "the same model keeps its points"
    );
    assert_eq!(understand(&lab), done(1, 0));
}

#[test]
fn a_server_that_only_fails_ends_the_run_and_blames_no_passage() {
    let model = Model::start();
    let lab = letters(200).with_meaning(model.embedder("m"));
    model.manner().breaks_on = Some("");
    let failed = understand(&lab).unwrap_err();
    assert!(matches!(&failed, KnowledgeError::MeaningFails(why) if why.contains("NaN")));
    assert!(model.manner().requests < 10);
    assert_eq!(meaning(&lab).failed, BTreeMap::new());
    model.manner().breaks_on = None;
    assert_eq!(understand(&lab), done(200, 0));
}

#[test]
fn a_server_that_starts_again_costs_no_passage() {
    let model = Model::start();
    let lab = letters(40).with_meaning(model.embedder("m"));
    model.manner().fails = 4;
    assert_eq!(understand(&lab), done(40, 0));
    // The batch is refused, then its first passage alone, and both times the server answers again.
    model.manner().texts.clear();
    assert_eq!(understand(&lab), done(0, 0));
}

#[test]
fn a_model_that_takes_none_of_the_passages_is_stopped_and_the_next_run_goes_on() {
    let model = Model::start();
    let lab = letters(60).with_meaning(model.embedder("m"));
    model.manner().breaks_on = Some("Brief");
    let failed = understand(&lab).unwrap_err();
    assert!(matches!(failed, KnowledgeError::MeaningFails(_)));
    assert_eq!(meaning(&lab).failed.values().sum::<u64>(), 50);
    assert_eq!(understand(&lab), done(0, 10));
}

#[test]
fn the_nearest_point_is_not_lost_among_many_with_the_same_signs() {
    const NUMBERS: usize = 64;
    let (server, lab) = (Model::start(), letters(2));
    let model = server.embedder("m").model().unwrap();
    let near = vec![0.125; NUMBERS];
    let question = Asked {
        point: near.clone(),
        near_enough: 0.9,
    };
    // Its signs say as much as those of the nearest, and it stands before it.
    let mut far = near.clone();
    far[1..].fill(0.01);
    let points = [vec![(0, far); 999], vec![(0, near)]];
    let number = |column, at| {
        lab.count(&format!(
            "SELECT {column} FROM passage ORDER BY id LIMIT 1 OFFSET {at}"
        ))
    };
    let texts = points.into_iter().enumerate();
    let texts = texts.map(|(at, points)| Pointed {
        passage: number("id", at),
        content: number("content_id", at),
        path: None,
        points,
    });
    let texts: Vec<_> = texts.collect();
    let mut db = lab.knowledge.batch_writer();
    let tx = db.transaction().unwrap();
    keep(&tx, &model, &texts).unwrap();
    tx.commit().unwrap();
    drop(db);
    let [papers, _] = lab.knowledge.nearest(&question).unwrap();
    let found: Vec<_> = papers.iter().map(|near| near.passage).collect();
    assert_eq!(found, [texts[1].passage]);
}

#[test]
fn a_stop_ends_the_wait_for_a_broken_server_and_blames_no_passage() {
    let model = Model::start();
    let lab = letters(1).with_meaning(model.embedder("m"));
    let mut knowledge = Arc::into_inner(lab.knowledge).unwrap();
    knowledge.pace.model_wait = Duration::from_secs(60);
    model.manner().breaks_on = Some("");
    let (control, start) = (Control::default(), Instant::now());
    std::thread::scope(|scope| {
        let run = scope.spawn(|| knowledge.understand(&control).unwrap());
        while model.manner().requests < 2 {
            std::thread::sleep(Duration::from_millis(5));
        }
        control.stop();
        assert!(run.join().unwrap().stopped);
    });
    assert!(start.elapsed() < Duration::from_secs(20));
    assert_eq!(knowledge.meaning().unwrap().failed, BTreeMap::new());
}

#[test]
fn a_server_that_comes_back_as_another_gets_no_text() {
    let model = Model::start();
    let lab = letters(3).with_meaning(model.embedder("m"));
    let mut knowledge = Arc::into_inner(lab.knowledge).unwrap();
    knowledge.pace.model_wait = Duration::from_millis(50);
    model.manner().breaks_on = Some("");
    std::thread::scope(|scope| {
        let run = scope.spawn(|| knowledge.understand(&Control::default()));
        while model.manner().requests < 2 {
            std::thread::sleep(Duration::from_millis(1));
        }
        {
            let mut manner = model.manner();
            (manner.breaks_on, manner.remote_host) = (None, "https://cloud.example");
        }
        let refused = KnowledgeError::NotThisComputer("https://cloud.example".into());
        assert_eq!(run.join().unwrap(), Err(refused));
    });
    assert_eq!(model.manner().texts, [""; 0]);
}

#[test]
fn points_of_two_models_never_meet() {
    let model = Model::start();
    let lab = understood(&model, &FILES).with_meaning(model.embedder("nomic-embed-text"));
    let other = KnowledgeError::OtherMeaning("m".into());
    lab.write("Ordner/neu.txt", "Ein neuer Brief vom Vermieter.");
    lab.look(1);
    lab.read();
    assert_eq!(understand(&lab), Err(other.clone()));
    assert_eq!(words_only(&lab), Some(other.clone()));
    assert!(other.to_string().contains("understand --again"));
    lab.knowledge.forget_meaning(&Control::default()).unwrap();
    assert_eq!(understand(&lab), done(5, 0));
    assert_eq!(lab.count("SELECT count(*) FROM meaning"), 5);
}

#[test]
fn a_model_that_changed_under_its_name_is_refused() {
    let model = Model::start();
    let lab = understood(&model, &FILES);
    let lab = lab.with_meaning(model.embedder("m:latest"));
    assert_eq!(words_only(&lab), None, "the same name, written in full");
    model.manner().digest = "bb";
    let changed = KnowledgeError::MeaningChanged("m".into());
    assert_eq!(words_only(&lab), Some(changed.clone()));
    assert!(changed.to_string().contains("understand --again"));
    assert_eq!(understand(&lab), Err(changed));
    lab.knowledge.forget_meaning(&Control::default()).unwrap();
    assert_eq!(understand(&lab), done(4, 0));
    assert_eq!(words_only(&lab), None);
}

#[test]
fn points_made_in_another_way_are_refused() {
    let model = Model::start();
    let lab = understood(&model, &FILES);
    let changed = KnowledgeError::MeaningChanged("m".into());
    for (column, other) in [
        ("question_prefix", "'x'"),
        ("passage_prefix", "'x'"),
        ("stretch", "800"),
    ] {
        let own = format!("(SELECT {column} FROM meaning_model)");
        let set = |value: &str| {
            let db = lab.knowledge.writer();
            db.execute_batch(&format!("UPDATE meaning_model SET {column} = {value}"))
        };
        let own: rusqlite::types::Value = {
            let db = lab.knowledge.writer();
            db.query_row(&format!("SELECT {own}"), [], |row| row.get(0))
        }
        .unwrap();
        set(other).unwrap();
        assert_eq!(understand(&lab), Err(changed.clone()), "{column}");
        assert_eq!(words_only(&lab), Some(changed.clone()), "{column}");
        let db = lab.knowledge.writer();
        db.execute(&format!("UPDATE meaning_model SET {column} = ?1"), [own])
            .unwrap();
    }
    assert_eq!(words_only(&lab), None);
    // How near is near enough is asked at every search, and no point depends on it.
    let near = "UPDATE meaning_model SET near_enough = 0.99";
    lab.knowledge.writer().execute_batch(near).unwrap();
    assert_eq!(words_only(&lab), None);
    assert_eq!(paths(&lab, CAR), ["Ordner/a.txt"]);
    model.manner().numbers = 128;
    assert_eq!(words_only(&lab), Some(changed.clone()));
}

#[test]
fn a_model_gets_the_words_its_documentation_asks_for() {
    let model = Model::start();
    let lab = read(&FILES[..1]).with_meaning(model.embedder("nomic-embed-text:latest"));
    assert_eq!(understand(&lab), done(1, 0));
    assert_eq!(paths(&lab, CAR), ["Ordner/a.txt"]);
    let asked = [
        format!("search_document: {}", FILES[0].1),
        format!("search_query: {CAR}"),
    ];
    assert_eq!(model.manner().texts, asked);
}

#[test]
fn the_recommended_model_gets_its_words_with_and_without_a_tag() {
    for name in ["embeddinggemma-2", "embeddinggemma-2:270m"] {
        let model = Model::start();
        let lab = read(&FILES[..1]).with_meaning(model.embedder(name));
        assert_eq!(understand(&lab), done(1, 0));
        paths(&lab, CAR);
        let asked = [
            format!("title: Ordner, a | text: {}", FILES[0].1),
            format!("task: search result | query: {CAR}"),
        ];
        assert_eq!(model.manner().texts, asked, "{name}");
    }
}

#[test]
fn no_text_goes_to_a_model_that_is_passed_on() {
    let model = Model::start();
    let lab = understood(&model, &FILES);
    lab.write("Ordner/neu.txt", "Ein neuer Brief vom Vermieter.");
    lab.look(1);
    lab.read();
    model.manner().texts.clear();
    model.manner().remote_host = "https://cloud.example";
    let refused = KnowledgeError::NotThisComputer("https://cloud.example".into());
    assert_eq!(understand(&lab), Err(refused.clone()));
    assert_eq!(
        lab.knowledge.forget_meaning(&Control::default()),
        Err(refused.clone())
    );
    assert_eq!(words_only(&lab), Some(refused.clone()));
    assert_eq!(model.manner().texts, [""; 0]);
}

#[test]
fn points_are_not_given_away_for_a_model_that_gives_none() {
    let model = Model::start();
    let lab = understood(&model, &FILES);
    model.manner().digest = "bb";
    model.manner().breaks_on = Some("");
    assert!(matches!(
        lab.knowledge.forget_meaning(&Control::default()),
        Err(KnowledgeError::Model(_))
    ));
    assert_eq!(meaning(&lab).understood, 4);
}

#[test]
fn a_model_that_is_off_leaves_the_words() {
    let model = Model::start();
    let lab = understood(&model, &FILES);
    let nobody = TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap();
    let mut endpoint = Endpoint::new(format!("http://{nobody}"));
    endpoint.model = Some("m".into());
    let lab = lab.with_meaning(LocalEmbedder::server(endpoint).unwrap());
    assert!(words_only(&lab).is_some());
}

#[test]
fn a_model_that_never_answers_costs_a_question_a_moment() {
    let model = Model::start();
    let lab = understood(&model, &FILES);
    // It takes the connection and says nothing.
    let silent = TcpListener::bind("127.0.0.1:0").unwrap();
    let mut endpoint = Endpoint::new(format!("http://{}", silent.local_addr().unwrap()));
    endpoint.model = Some("m".into());
    let mut lab = lab.with_meaning(LocalEmbedder::server(endpoint).unwrap());
    let knowledge = Arc::get_mut(&mut lab.knowledge).unwrap();
    knowledge.pace.question_wait = Duration::from_millis(100);
    let start = Instant::now();
    let KnowledgeError::Model(why) = words_only(&lab).unwrap() else {
        panic!("not the model's failure");
    };
    assert!(why.to_string().contains("timeout"), "{why}");
    assert!(start.elapsed() < Duration::from_secs(5));
}

#[test]
fn a_search_before_the_first_point_says_so() {
    let model = Model::start();
    let lab = read(&FILES).with_meaning(model.embedder("m"));
    assert_eq!(words_only(&lab), Some(KnowledgeError::NothingUnderstood));
}

#[test]
fn an_address_elsewhere_gets_no_text() {
    let mut endpoint = Endpoint::new("http://192.168.1.5:11434");
    endpoint.model = Some("m".into());
    assert!(matches!(
        LocalEmbedder::server(endpoint),
        Err(KnowledgeError::NotThisComputer(_))
    ));
}

#[test]
fn a_forgotten_text_takes_its_points_along() {
    let model = Model::start();
    model.manner().breaks_on = Some("Tetanus");
    let lab = read(&FILES).with_meaning(model.embedder("m"));
    assert_eq!(understand(&lab), done(3, 1));
    lab.knowledge
        .put_source(&NewSource {
            id: Some(1),
            skip: vec!["Ordner".into()],
            ..lab.source()
        })
        .unwrap();
    assert!(paths(&lab, CAR).is_empty(), "hidden at once");
    lab.knowledge.settle(&Control::default()).unwrap();
    let left = [
        "SELECT count(*) FROM meaning",
        "SELECT count(*) FROM meaning_failed",
        "SELECT count(*) FROM meaning_signs WHERE points <> zeroblob(length(points))",
    ];
    assert_eq!(left.map(|sql| lab.count(sql)), [0; 3]);
    // The freed places are taken again.
    lab.write("Neu/e.txt", "Der Arzt gibt eine Spritze.");
    lab.look(1);
    lab.read();
    assert_eq!(understand(&lab), done(1, 0));
    assert_eq!(paths(&lab, "Wie war die Impfung?"), ["Neu/e.txt"]);
}

#[test]
fn an_index_of_the_first_layout_keeps_what_was_read() {
    let model = Model::start();
    let lab = read(&FILES);
    {
        let db = lab.knowledge.writer();
        db.execute_batch(
            "DROP TABLE meaning_title; DROP TABLE meaning_failed; DROP TABLE meaning_signs; DROP TABLE meaning;
             DROP TABLE meaning_model;
             DROP INDEX file_content; CREATE INDEX file_content ON file(content_id);
             PRAGMA user_version = 1;",
        )
        .unwrap();
        let tables = "SELECT count(*) FROM sqlite_schema WHERE name LIKE 'meaning%'";
        assert_eq!(
            db.query_row(tables, [], |row| row.get::<_, i64>(0))
                .unwrap(),
            0
        );
    }
    let lab = lab.reopened().with_meaning(model.embedder("m"));
    lab.look(1);
    assert_eq!(lab.read(), 0, "no file is read again");
    assert_eq!(understand(&lab), done(4, 0));
    assert_eq!(paths(&lab, CAR), ["Ordner/a.txt"]);
}
