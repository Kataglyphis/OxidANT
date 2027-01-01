//! The index against real folders: what a walk, a removal and a second program may and may not do.

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use tempfile::TempDir;

use crate::files::{Disk, Entry, EntryKind, Files};
use crate::sources::FINDABLE;
use crate::store;
use crate::{
    Control, Ended, Held, Kind, Knowledge, KnowledgeError, Limits, LocalEmbedder, LookReport,
    Missing, NewSource, Pace, State,
};

type Hook = Box<dyn Fn(&Path) + Send + Sync>;

/// The real folders, except those told to refuse; it counts every opened file.
#[derive(Default)]
struct Watched {
    refused: Mutex<Vec<PathBuf>>,
    opened: AtomicUsize,
    on_list: OnceLock<Hook>,
}

struct Shared(Arc<Watched>);

impl Files for Shared {
    fn list(&self, folder: &Path) -> io::Result<Vec<Entry>> {
        if let Some(hook) = self.0.on_list.get() {
            hook(folder);
        }
        if self
            .0
            .refused
            .lock()
            .unwrap()
            .iter()
            .any(|refused| refused == folder)
        {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        Disk.list(folder)
    }

    fn open(&self, file: &Path) -> io::Result<Box<dyn Read + Send>> {
        self.0.opened.fetch_add(1, Ordering::SeqCst);
        Disk.open(file)
    }
}

pub(crate) struct Lab {
    pub(crate) knowledge: Arc<Knowledge>,
    watched: Arc<Watched>,
    dir: TempDir,
}

impl Lab {
    pub(crate) fn new() -> Self {
        Self::with(Limits::default())
    }

    fn with(limits: Limits) -> Self {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("tree")).unwrap();
        let watched = Arc::new(Watched::default());
        let files = Arc::new(Shared(watched.clone()));
        // The files of a test were written a moment ago.
        let pace = Pace {
            settle_time: Duration::ZERO,
            model_wait: Duration::ZERO,
            steps_time: Duration::from_secs(60),
            ..Pace::default()
        };
        let index = dir.path().join("index");
        let knowledge = Knowledge::open_with(&index, files, limits, pace).unwrap();
        Self {
            knowledge: Arc::new(knowledge),
            watched,
            dir,
        }
    }

    /// The same index opened again, as by the next start of the program.
    pub(crate) fn reopened(self) -> Self {
        let Self {
            knowledge,
            watched,
            dir,
        } = self;
        let (limits, pace) = (knowledge.limits.clone(), knowledge.pace.clone());
        drop(knowledge);
        let files = Arc::new(Shared(watched.clone()));
        let index = dir.path().join("index");
        let knowledge = Knowledge::open_with(&index, files, limits, pace).unwrap();
        Self {
            knowledge: Arc::new(knowledge),
            watched,
            dir,
        }
    }

    pub(crate) fn with_meaning(self, embedder: LocalEmbedder) -> Self {
        let lab = self.reopened();
        let knowledge = Arc::into_inner(lab.knowledge).unwrap();
        Self {
            knowledge: Arc::new(knowledge.with_meaning(embedder)),
            ..lab
        }
    }

    pub(crate) fn dir(&self) -> &Path {
        self.dir.path()
    }

    pub(crate) fn tree(&self) -> PathBuf {
        self.dir.path().join("tree")
    }

    pub(crate) fn write(&self, path: &str, text: &str) {
        let path = self.tree().join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    pub(crate) fn source(&self) -> NewSource {
        NewSource {
            name: "Haus".into(),
            root: self.tree().to_str().unwrap().into(),
            approved: true,
            ..NewSource::default()
        }
    }

    pub(crate) fn add(&self) -> u32 {
        self.knowledge.put_source(&self.source()).unwrap()
    }

    /// Looks, and erases what is gone, as a host does it.
    pub(crate) fn look(&self, id: u32) -> LookReport {
        let looked = self.knowledge.look(id, Missing::Ask, &Control::default());
        self.knowledge.settle(&Control::default()).unwrap();
        looked.unwrap()
    }

    /// Reads what waits; returns how many texts were new.
    pub(crate) fn read(&self) -> u64 {
        let report = self.knowledge.read(&Arc::default()).unwrap();
        assert_eq!(
            (report.ended, report.errors, report.left_waiting),
            (Ended::Done, 0, 0)
        );
        report.files - report.known
    }

    pub(crate) fn count(&self, sql: &str) -> i64 {
        self.knowledge
            .writer()
            .query_row(sql, [], |row| row.get(0))
            .unwrap()
    }

    /// The files a word leads to, through the list that holds it, as a search will ask.
    fn find(&self, word: &str) -> Vec<(String, &'static str)> {
        let db = self.knowledge.writer();
        ["paper", "library"]
            .into_iter()
            .flat_map(|shelf| {
                db.prepare(&format!(
                    "SELECT f.path FROM {shelf}_text t JOIN passage p ON p.id = t.rowid
                     JOIN file f ON f.content_id = p.content_id JOIN source s ON s.id = f.source_id
                     WHERE {shelf}_text MATCH ?1 AND {FINDABLE} ORDER BY f.path"
                ))
                .unwrap()
                .query_map([word], |row| row.get(0))
                .unwrap()
                .map(|path| (path.unwrap(), shelf))
                .collect::<Vec<_>>()
            })
            .collect()
    }

    fn states(&self) -> BTreeMap<State, u64> {
        let mut states = BTreeMap::new();
        for source in self.knowledge.status().unwrap() {
            for count in source.counts {
                *states.entry(count.state).or_default() += count.files;
            }
        }
        states
    }

    pub(crate) fn number_of(&self, path: &str) -> i64 {
        self.count(&format!("SELECT id FROM file WHERE path = '{path}'"))
    }
}

/// How often `word` stands in the files in `dir`.
pub(crate) fn bytes_with(dir: &Path, word: &str) -> usize {
    let word = word.as_bytes();
    fs::read_dir(dir)
        .unwrap()
        .map(|file| fs::read(file.unwrap().path()).unwrap_or_default())
        .map(|bytes| {
            bytes
                .windows(word.len())
                .filter(|part| *part == word)
                .count()
        })
        .sum()
}

#[test]
fn a_look_counts_and_opens_nothing() {
    let lab = Lab::new();
    lab.write("Briefe/Vertrag.txt", "Strom");
    lab.write("Bilder/a.jpg", "jpg");
    lab.write("Bilder/@Recycle/b.txt", "geloescht");
    lab.write("Briefe/~$Vertrag.docx", "sperre");
    let report = lab.look(lab.add());
    assert_eq!((report.files, report.new, report.folders), (2, 2, 3));
    assert_eq!(report.held, None);
    let states = [(State::Waiting, 1), (State::Later, 1)];
    assert_eq!(lab.states(), BTreeMap::from(states));
    assert_eq!(lab.watched.opened.load(Ordering::SeqCst), 0);
    let status = lab.knowledge.status().unwrap();
    assert!(status[0].source.looked_at.is_some());
    assert!(status[0]
        .counts
        .iter()
        .any(|c| c.kind == Kind::Photo && c.bytes == 3));
}

#[test]
fn a_page_that_asks_never_waits_for_a_job_that_writes() {
    let lab = Lab::new();
    lab.write("a.txt", "Strom");
    let id = lab.add();
    lab.look(id);
    lab.read();
    let file = u32::try_from(lab.number_of("a.txt")).unwrap();
    let (answered, answer) = channel();
    let batch = lab.knowledge.writer();
    batch.execute_batch("BEGIN IMMEDIATE").unwrap();
    let knowledge = lab.knowledge.clone();
    std::thread::spawn(move || {
        let sources = knowledge.sources().unwrap().len();
        let counts = knowledge.status().unwrap()[0].counts.len();
        let path = knowledge.file(file).unwrap().path;
        let unread = knowledge.unread(id).unwrap().len();
        answered.send((sources, counts, path, unread)).unwrap();
    });
    let answer = answer.recv_timeout(Duration::from_secs(20));
    assert_eq!(answer, Ok((1, 1, "a.txt".into(), 0)));
    batch.execute_batch("ROLLBACK").unwrap();
}

#[test]
fn an_unchanged_file_is_not_read_again_and_a_changed_one_is() {
    let lab = Lab::new();
    lab.write("a.txt", "Zaunkoenig");
    lab.write("b.txt", "Rotkehlchen");
    let id = lab.add();
    lab.look(id);
    assert_eq!(lab.read(), 2);
    assert_eq!(lab.look(id).changed, 0);
    assert_eq!(lab.read(), 0);
    lab.write("a.txt", "Nachtigallen singen");
    let number = lab.number_of("a.txt");
    assert_eq!(lab.look(id).changed, 1);
    assert!(lab.find("Zaunkoenig").is_empty());
    assert_eq!(lab.read(), 1);
    assert_eq!(lab.find("Nachtigallen"), [("a.txt".into(), "paper")]);
    assert_eq!(lab.number_of("a.txt"), number);
}

#[test]
fn an_empty_tree_cannot_empty_the_index() {
    let lab = Lab::new();
    lab.write("a.txt", "Strom");
    let id = lab.add();
    lab.look(id);
    lab.read();
    fs::remove_file(lab.tree().join("a.txt")).unwrap();
    let report = lab.look(id);
    assert_eq!((report.missing, report.held), (1, Some(Held::NothingFound)));
    assert_eq!(lab.find("Strom").len(), 1);
    let held = &lab.knowledge.sources().unwrap()[0].held;
    assert_eq!(*held, Some(Held::NothingFound));
    let forget = lab.knowledge.look(id, Missing::Forget, &Control::default());
    assert_eq!(forget.unwrap().held, None);
    assert!(lab.find("Strom").is_empty());
    lab.knowledge.settle(&Control::default()).unwrap();
    assert_eq!(lab.count("SELECT count(*) FROM content"), 0);
}

#[test]
fn an_unreachable_folder_is_an_error_and_changes_nothing() {
    let lab = Lab::new();
    lab.write("a.txt", "Strom");
    let id = lab.add();
    lab.look(id);
    lab.read();
    fs::rename(lab.tree(), lab.dir.path().join("away")).unwrap();
    for order in [Missing::Ask, Missing::Forget] {
        let failed = lab.knowledge.look(id, order, &Control::default());
        assert!(matches!(failed, Err(KnowledgeError::SourceMissing(_))));
    }
    assert_eq!(lab.find("Strom").len(), 1);
}

#[test]
fn a_stopped_walk_forgets_nothing() {
    let lab = Lab::new();
    lab.write("a.txt", "Strom");
    lab.write("b.txt", "Wasser");
    let id = lab.add();
    lab.look(id);
    lab.read();
    fs::remove_file(lab.tree().join("a.txt")).unwrap();
    let control = Control::default();
    control.stop();
    let report = lab.knowledge.look(id, Missing::Forget, &control).unwrap();
    assert_eq!(report.held, Some(Held::Stopped));
    assert_eq!(lab.find("Strom").len(), 1);
}

#[test]
fn a_folder_that_will_not_open_keeps_only_its_own_files() {
    let lab = Lab::new();
    for path in ["offen/a.txt", "offen/b.txt", "zu/tief/c.txt"] {
        lab.write(path, &format!("Inhalt {path}"));
    }
    let id = lab.add();
    lab.look(id);
    lab.read();
    fs::remove_file(lab.tree().join("offen/a.txt")).unwrap();
    lab.watched
        .refused
        .lock()
        .unwrap()
        .push(lab.tree().join("zu"));
    let report = lab.look(id);
    assert_eq!(
        (report.missing, report.unreadable_count, report.held),
        (1, 1, None)
    );
    assert!(report.unreadable[0].starts_with("zu: "));
    let left: Vec<String> = lab
        .find("Inhalt")
        .into_iter()
        .map(|(path, _)| path)
        .collect();
    assert_eq!(left, ["offen/b.txt", "zu/tief/c.txt"]);
}

#[test]
fn a_walk_that_misses_a_fifth_asks_first() {
    let lab = Lab::with(Limits {
        missing_unasked: 5,
        ..Limits::default()
    });
    for i in 0..20 {
        lab.write(&format!("{i}.txt"), &format!("Brief {i}"));
    }
    let id = lab.add();
    lab.look(id);
    lab.read();
    let remove = |from: i32, to: i32| {
        (from..to).for_each(|i| fs::remove_file(lab.tree().join(format!("{i}.txt"))).unwrap());
    };
    // Four of twenty are tidying up; six more of the sixteen left are not.
    remove(0, 4);
    assert_eq!(lab.look(id).held, None);
    remove(4, 10);
    let held = Held::ManyMissing {
        missing: 6,
        known: 16,
    };
    assert_eq!(lab.look(id).held, Some(held.clone()));
    // The next start of the app still knows what to ask.
    let doubt = || lab.knowledge.sources().unwrap()[0].held.clone();
    assert_eq!(doubt(), Some(held));
    assert_eq!(lab.find("Brief").len(), 16);
    lab.knowledge
        .look(id, Missing::Forget, &Control::default())
        .unwrap();
    assert_eq!(doubt(), None);
    assert_eq!(lab.find("Brief").len(), 10);
}

#[test]
fn one_missing_source_leaves_the_other() {
    let lab = Lab::new();
    lab.write("eins/a.txt", "Strom eins");
    lab.write("zwei/b.txt", "Strom zwei");
    let ids = ["eins", "zwei"].map(|name| {
        let source = NewSource {
            root: lab.tree().join(name).to_str().unwrap().into(),
            approved: true,
            ..NewSource::default()
        };
        lab.knowledge.put_source(&source).unwrap()
    });
    for id in ids {
        lab.look(id);
    }
    lab.read();
    fs::remove_file(lab.tree().join("eins/a.txt")).unwrap();
    assert_eq!(lab.look(ids[0]).held, Some(Held::NothingFound));
    assert_eq!(lab.look(ids[1]).held, None);
    assert_eq!(lab.find("Strom").len(), 2);
    lab.knowledge.remove_source(ids[0]).unwrap();
    assert_eq!(lab.find("Strom"), [("b.txt".into(), "paper")]);
    let names: Vec<String> = lab
        .knowledge
        .sources()
        .unwrap()
        .into_iter()
        .map(|s| s.name)
        .collect();
    assert_eq!(names, ["zwei"]);
}

#[test]
fn a_new_skip_folder_hides_its_files_before_any_walk() {
    let lab = Lab::new();
    lab.write("privat/a.txt", "Geheimnis");
    lab.write("privates/b.txt", "Geheimnis im Nachbarn");
    let id = lab.add();
    lab.look(id);
    lab.read();
    // The share is off: hiding must not need it.
    fs::rename(lab.tree(), lab.dir.path().join("away")).unwrap();
    let number = u32::try_from(lab.number_of("privat/a.txt")).unwrap();
    let source = NewSource {
        id: Some(id),
        skip: vec!["privat".into()],
        ..lab.source()
    };
    lab.knowledge.put_source(&source).unwrap();
    assert_eq!(lab.find("Geheimnis"), [("privates/b.txt".into(), "paper")]);
    assert_eq!(
        lab.knowledge.file(number),
        Err(KnowledgeError::NoSuchFile(number))
    );
    fs::rename(lab.dir.path().join("away"), lab.tree()).unwrap();
    assert_eq!(lab.look(id).files, 1);
    assert_eq!(lab.count("SELECT count(*) FROM file_name"), 1);
}

#[test]
fn a_forgotten_word_is_in_no_byte_of_the_files() {
    let lab = Lab::new();
    let page = |i: usize| format!("{i} Merkwortzebra steht auf Seite {i}. ").repeat(60);
    lab.write(
        "Merkwortzebra/buch.txt",
        &(0..120).map(page).collect::<Vec<_>>().join("\n"),
    );
    lab.write("bleibt.txt", "Dieser Text bleibt.");
    let id = lab.add();
    lab.look(id);
    lab.read();
    lab.knowledge.settle(&Control::default()).unwrap();
    let index = lab.knowledge.dir().to_path_buf();
    assert!(bytes_with(&index, "Merkwortzebra") > 100);
    let source = NewSource {
        id: Some(id),
        skip: vec!["Merkwortzebra".into()],
        ..lab.source()
    };
    lab.knowledge.put_source(&source).unwrap();
    let report = lab.knowledge.settle(&Control::default()).unwrap();
    assert_eq!((report.files_erased, report.texts_erased), (1, 1));
    assert!(report.side_file_emptied);
    // The folder's name stays in the settings, which the user wrote; every letter of the text is gone.
    assert_eq!(bytes_with(&index, "Merkwortzebra steht"), 0);
    assert_eq!(bytes_with(&index, "merkwortzebra"), 0);
    assert_eq!(lab.find("bleibt").len(), 1);
}

#[test]
fn a_copy_and_a_rename_store_no_second_text() {
    let lab = Lab::new();
    lab.write("alt/a.txt", "Kaufvertrag Haus");
    lab.write("alt/b.txt", "Kaufvertrag Haus und Hof");
    let id = lab.add();
    lab.look(id);
    assert_eq!(lab.read(), 2);
    lab.write("kopie.txt", "Kaufvertrag Haus");
    lab.look(id);
    assert_eq!(lab.read(), 0);
    assert_eq!(lab.find("Hof").len(), 1);
    let number = lab.number_of("alt/b.txt");
    fs::rename(lab.tree().join("alt"), lab.tree().join("neu")).unwrap();
    let report = lab.look(id);
    assert_eq!((report.moved, report.new, report.missing), (2, 0, 0));
    assert_eq!(lab.find("Hof"), [("neu/b.txt".into(), "paper")]);
    assert_eq!(lab.number_of("neu/b.txt"), number);
    assert_eq!(
        lab.count("SELECT count(*) FROM file_name WHERE file_name MATCH 'folder:neu'"),
        2
    );
    assert_eq!(
        lab.count("SELECT count(*) FROM file_name WHERE file_name MATCH 'folder:alt'"),
        0
    );
}

#[test]
fn a_moved_file_nobody_could_pair_keeps_its_text_until_all_is_read() {
    let lab = Lab::new();
    lab.write("alt/a.txt", "Nordlicht");
    let id = lab.add();
    lab.look(id);
    lab.read();
    // Another program wrote the copy, so its date is new and the pair is not seen.
    fs::remove_file(lab.tree().join("alt/a.txt")).unwrap();
    lab.write("neu/b.txt", "Nordlicht");
    let later = fs::File::options()
        .write(true)
        .open(lab.tree().join("neu/b.txt"))
        .unwrap();
    later.set_modified(std::time::UNIX_EPOCH).unwrap();
    lab.look(id);
    assert!(lab.find("Nordlicht").is_empty());
    assert_eq!(lab.read(), 0, "the text was kept, so it is only linked");
    assert_eq!(lab.find("Nordlicht"), [("neu/b.txt".into(), "paper")]);
    lab.knowledge.settle(&Control::default()).unwrap();
    assert_eq!(lab.count("SELECT count(*) FROM file"), 1);
}

#[test]
fn a_letter_copied_out_of_a_mass_folder_becomes_a_paper_and_back() {
    let lab = Lab::new();
    lab.write("massen/a.txt", "Mietvertrag Garage");
    let source = NewSource {
        apart: vec!["massen".into()],
        ..lab.source()
    };
    let id = lab.knowledge.put_source(&source).unwrap();
    lab.look(id);
    lab.read();
    assert_eq!(lab.find("Garage"), [("massen/a.txt".into(), "library")]);
    lab.write("vertraege/a.txt", "Mietvertrag Garage");
    lab.look(id);
    lab.read();
    assert!(lab
        .find("Garage")
        .iter()
        .all(|(_, shelf)| *shelf == "paper"));
    fs::remove_file(lab.tree().join("vertraege/a.txt")).unwrap();
    lab.look(id);
    assert_eq!(lab.find("Garage"), [("massen/a.txt".into(), "library")]);
    let together = NewSource {
        id: Some(id),
        ..lab.source()
    };
    lab.knowledge.put_source(&together).unwrap();
    assert_eq!(
        lab.knowledge
            .settle(&Control::default())
            .unwrap()
            .texts_moved,
        1
    );
    assert_eq!(lab.find("Garage"), [("massen/a.txt".into(), "paper")]);
}

#[test]
fn books_and_tables_stand_in_the_library() {
    let lab = Lab::new();
    // A text without pages counts by its pieces of 2,400 letters.
    lab.write("buch.txt", &"Kapitel ".repeat(300 * 40 + 1));
    lab.write("heft.txt", &"Blaetter".repeat(300 * 40));
    lab.write("messung.csv", "Tabelle;1;2");
    lab.look(lab.add());
    lab.read();
    let shelf_of = |path: &str| {
        let content = format!("SELECT content_id FROM file WHERE path = '{path}'");
        lab.count(&format!(
            "SELECT shelf = 'paper' FROM content WHERE id = ({content})"
        ))
    };
    assert_eq!(
        ["buch.txt", "heft.txt", "messung.csv"].map(shelf_of),
        [0, 1, 0]
    );
    assert_eq!(lab.find("Tabelle")[0].1, "library");
}

#[test]
fn a_changed_root_keeps_every_file_number() {
    let lab = Lab::new();
    lab.write("a.txt", "Strom");
    let id = lab.add();
    lab.look(id);
    lab.read();
    let number = lab.number_of("a.txt");
    let moved = lab.dir.path().join("anderswo");
    fs::rename(lab.tree(), &moved).unwrap();
    let source = NewSource {
        id: Some(id),
        root: moved.to_str().unwrap().into(),
        ..lab.source()
    };
    assert_eq!(lab.knowledge.put_source(&source).unwrap(), id);
    let report = lab.look(id);
    assert_eq!((report.new, report.changed, report.missing), (0, 0, 0));
    let file = lab.knowledge.file(u32::try_from(number).unwrap()).unwrap();
    assert_eq!((file.path.as_str(), file.may_open), ("a.txt", true));
    assert!(file.full_path.is_file());
}

#[test]
fn a_file_number_is_never_used_twice() {
    let lab = Lab::new();
    lab.write("a.txt", "Strom");
    lab.write("b.txt", "Wasser");
    let id = lab.add();
    lab.look(id);
    lab.read();
    let last = lab.number_of("a.txt").max(lab.number_of("b.txt"));
    for path in ["a.txt", "b.txt"] {
        fs::remove_file(lab.tree().join(path)).unwrap();
    }
    lab.knowledge
        .look(id, Missing::Forget, &Control::default())
        .unwrap();
    lab.knowledge.settle(&Control::default()).unwrap();
    assert_eq!(lab.count("SELECT count(*) FROM file"), 0);
    lab.write("c.txt", "Gas");
    lab.look(id);
    assert!(lab.number_of("c.txt") > last);
}

#[test]
fn a_link_out_of_the_tree_is_not_followed() {
    let lab = Lab::new();
    lab.write("a.txt", "Strom");
    let outside = lab.dir.path().join("draussen");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("fremd.txt"), "fremd").unwrap();
    let link = lab.tree().join("link");
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside, &link).unwrap();
    // A junction needs no administrator, unlike a symbolic link.
    #[cfg(windows)]
    assert!(std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .args([&link, &outside])
        .output()
        .unwrap()
        .status
        .success());
    let report = lab.look(lab.add());
    assert_eq!((report.files, report.not_followed), (1, 1));
}

#[cfg(target_os = "linux")]
#[test]
fn a_name_no_answer_could_show_is_counted() {
    use std::os::unix::ffi::OsStrExt;
    let lab = Lab::new();
    lab.write("a.txt", "Strom");
    let name = std::ffi::OsStr::from_bytes(b"\xff.txt");
    fs::write(lab.tree().join(name), "x").unwrap();
    let report = lab.look(lab.add());
    assert_eq!((report.files, report.bad_names), (1, 1));
}

#[test]
fn a_tree_is_never_written() {
    let lab = Lab::new();
    lab.write("a/b.txt", "Strom");
    let picture = |lab: &Lab| -> Vec<Entry> {
        let mut all = Disk.list(&lab.tree()).unwrap();
        all.extend(Disk.list(&lab.tree().join("a")).unwrap());
        // Windows writes a folder's own date into the listing late.
        let folders = all.iter_mut().filter(|e| e.kind == EntryKind::Folder);
        folders.for_each(|folder| folder.mtime_ns = 0);
        all
    };
    let before = picture(&lab);
    let id = lab.add();
    lab.look(id);
    lab.read();
    lab.knowledge.remove_source(id).unwrap();
    lab.knowledge.settle(&Control::default()).unwrap();
    assert_eq!(picture(&lab), before);
    assert_eq!(lab.count("SELECT count(*) FROM source"), 0);
}

#[test]
fn a_second_program_is_refused_by_name_but_may_add_a_folder() {
    let lab = Lab::new();
    lab.write("a.txt", "Strom");
    let id = lab.add();
    let job = lab.knowledge.job().unwrap();
    let second = Knowledge::open(lab.knowledge.dir()).unwrap();
    let refused = second.look(id, Missing::Ask, &Control::default());
    assert_eq!(refused, Err(KnowledgeError::IndexBusy));
    assert_eq!(
        second.settle(&Control::default()),
        Err(KnowledgeError::IndexBusy)
    );
    let other = lab.dir.path().join("zweiter");
    fs::create_dir(&other).unwrap();
    let source = NewSource {
        root: other.to_str().unwrap().into(),
        ..NewSource::default()
    };
    second.put_source(&source).unwrap();
    assert_eq!(lab.knowledge.sources().unwrap().len(), 2);
    drop(job);
    assert_eq!(
        second
            .look(id, Missing::Ask, &Control::default())
            .unwrap()
            .files,
        1
    );
}

#[test]
fn a_job_and_a_change_wait_while_another_program_writes() {
    let lab = Lab::new();
    lab.write("a/a.txt", "Strom");
    let id = lab.add();
    let index = lab.knowledge.dir().join(store::INDEX_FILE);
    let another_writes = move || {
        let other = store::open(&index).unwrap();
        let writes = "BEGIN IMMEDIATE; UPDATE source SET note = note";
        other.execute_batch(writes).unwrap();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            other.execute_batch("COMMIT").unwrap();
        });
    };
    let writes = another_writes.clone();
    let hook: Hook = Box::new(move |folder| {
        if folder.ends_with("a") {
            writes();
        }
    });
    assert!(lab.watched.on_list.set(hook).is_ok());
    let looked = lab.knowledge.look(id, Missing::Ask, &Control::default());
    assert_eq!(looked.map(|report| report.files), Ok(1));
    another_writes();
    assert_eq!(lab.knowledge.remove_source(id), Ok(()));
}

#[test]
fn a_walk_stops_when_its_source_changes() {
    let lab = Lab::new();
    lab.write("privat/a.txt", "Geheimnis");
    lab.write("b.txt", "Strom");
    let id = lab.add();
    let (knowledge, privat) = (Arc::downgrade(&lab.knowledge), lab.tree().join("privat"));
    let source = NewSource {
        id: Some(id),
        skip: vec!["privat".into()],
        ..lab.source()
    };
    let hook: Hook = Box::new(move |folder| {
        if folder == privat {
            knowledge.upgrade().unwrap().put_source(&source).unwrap();
        }
    });
    assert!(lab.watched.on_list.set(hook).is_ok());
    let stopped = lab.knowledge.look(id, Missing::Ask, &Control::default());
    assert_eq!(stopped, Err(KnowledgeError::SourceChanged));
    assert_eq!(lab.look(id).files, 1);
}

#[test]
fn a_walk_whose_lister_falls_over_ends() {
    let lab = Lab::new();
    lab.write("a/a.txt", "Strom");
    let id = lab.add();
    let hook: Hook = Box::new(|folder| assert!(!folder.ends_with("a"), "on purpose"));
    assert!(lab.watched.on_list.set(hook).is_ok());
    let (knowledge, (ended, end)) = (lab.knowledge.clone(), channel());
    let walk = std::thread::spawn(move || {
        let _ended = ended;
        knowledge.look(id, Missing::Ask, &Control::default())
    });
    let end: Result<(), _> = end.recv_timeout(Duration::from_secs(60));
    assert_eq!(end, Err(RecvTimeoutError::Disconnected));
    assert!(walk.join().is_err());
}

#[test]
fn a_folder_that_cannot_be_a_source_is_refused_by_its_reason() {
    let lab = Lab::new();
    lab.write("sub/a.txt", "Strom");
    lab.add();
    let put = |root: PathBuf, name: &str| {
        let source = NewSource {
            name: name.into(),
            root: root.to_str().unwrap().into(),
            ..NewSource::default()
        };
        lab.knowledge.put_source(&source)
    };
    let haus = || "Haus".to_string();
    assert_eq!(
        put(lab.tree().join("sub"), "x"),
        Err(KnowledgeError::SourceOverlaps(haus()))
    );
    let missing = put(lab.dir.path().join("nichts"), "x");
    assert!(matches!(missing, Err(KnowledgeError::SourceMissing(_))));
    let index = lab.knowledge.dir().to_path_buf();
    assert_eq!(put(index, "x"), Err(KnowledgeError::IndexInsideSource));
    let other = lab.dir.path().join("anders");
    fs::create_dir(&other).unwrap();
    assert_eq!(
        put(other.clone(), "Haus"),
        Err(KnowledgeError::NameTaken(haus()))
    );
    put(other, "").unwrap();
    assert_eq!(lab.knowledge.sources().unwrap()[1].name, "anders");
    assert_eq!(
        lab.knowledge.remove_source(99),
        Err(KnowledgeError::NoSuchSource(99))
    );
}

#[test]
fn the_same_folder_a_second_time_names_the_one_that_is_there() {
    let lab = Lab::new();
    lab.write("sub/a.txt", "Strom");
    let id = lab.add();
    let put = |root: PathBuf, name: &str| {
        let source = NewSource {
            name: name.into(),
            root: root.to_str().unwrap().into(),
            ..NewSource::default()
        };
        lab.knowledge.put_source(&source)
    };
    let known = lab.knowledge.sources().unwrap();
    let mut spellings = vec![lab.tree(), lab.tree().join(""), lab.tree().join("sub/..")];
    if cfg!(windows) {
        spellings.push(lab.tree().to_str().unwrap().to_uppercase().into());
    }
    for root in spellings {
        // The name says nothing about the folder, not even when it is the same one.
        for name in ["", "x", "Haus"] {
            let there = Err(KnowledgeError::SourceOverlaps("Haus".into()));
            assert_eq!(put(root.clone(), name), there, "{root:?} as {name:?}");
        }
    }
    assert_eq!(lab.knowledge.sources().unwrap(), known);
    // Once it was taken out it may come back at once, before anything is erased.
    lab.knowledge.remove_source(id).unwrap();
    let again = put(lab.tree(), "").unwrap();
    assert!(again > id);
    lab.knowledge.settle(&Control::default()).unwrap();
    let left = lab.knowledge.sources().unwrap();
    assert_eq!((left.len(), left[0].id), (1, again));
}

#[test]
fn a_file_over_the_limit_waits_once_the_limit_allows_it() {
    let small = Limits {
        max_file_bytes: 3,
        ..Limits::default()
    };
    let lab = Lab::with(small);
    lab.write("a.txt", "Strom");
    let id = lab.add();
    lab.look(id);
    assert_eq!(lab.states(), BTreeMap::from([(State::TooLarge, 1)]));
    let wider = Knowledge::open(lab.knowledge.dir()).unwrap();
    wider.look(id, Missing::Ask, &Control::default()).unwrap();
    assert_eq!(lab.states(), BTreeMap::from([(State::Waiting, 1)]));
}

#[test]
fn a_file_an_older_version_could_not_read_is_read_although_it_never_changed() {
    let lab = Lab::new();
    lab.write("brief.rtf", r"{\rtf1 Stromvertrag f\'fcr das Haus}");
    lab.write("post.pst", "bleibt liegen");
    let id = lab.add();
    lab.look(id);
    // As a version left them that knew neither of the two formats.
    let older = "UPDATE file SET state = 'unsupported', kind = 'other'";
    lab.knowledge.writer().execute_batch(older).unwrap();
    assert_eq!(lab.read(), 0);
    let report = lab.look(id);
    assert_eq!((report.new, report.changed), (0, 0));
    assert_eq!(lab.read(), 1);
    assert_eq!(lab.find("Stromvertrag"), [("brief.rtf".into(), "paper")]);
    let kinds = "SELECT count(*) FROM file WHERE (path, kind) IN (VALUES ('brief.rtf', 'office'), ('post.pst', 'mail'))";
    assert_eq!(lab.count(kinds), 2);
    assert_eq!(
        lab.states(),
        BTreeMap::from([(State::Read, 1), (State::Unsupported, 1)])
    );
}

#[test]
fn only_our_own_database_is_opened() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(store::INDEX_FILE);
    let refused = || match Knowledge::open(dir.path()) {
        Err(KnowledgeError::IndexUnusable(why)) => why,
        other => panic!("{:?}", other.map(|_| ())),
    };
    fs::write(
        &path,
        "This is no database, only a text of some length.".repeat(40),
    )
    .unwrap();
    refused();
    fs::remove_file(&path).unwrap();
    let foreign = rusqlite::Connection::open(&path).unwrap();
    foreign.execute_batch("CREATE TABLE other(x)").unwrap();
    drop(foreign);
    assert!(refused().contains("another program"));
    fs::remove_file(&path).unwrap();
    drop(Knowledge::open(dir.path()).unwrap());
    let newer = rusqlite::Connection::open(&path).unwrap();
    newer.pragma_update(None, "user_version", 99).unwrap();
    drop(newer);
    assert!(refused().contains("99"));
}

#[test]
fn no_everyday_step_scans_a_whole_table() {
    let lab = Lab::new();
    let db = lab.knowledge.writer();
    for sql in [
        "SELECT 1 FROM file WHERE content_id = 1",
        "SELECT id FROM passage WHERE content_id = 1",
        "SELECT id FROM file WHERE source_id = 1 AND state = 'gone'",
        "SELECT id FROM file WHERE source_id = 1 AND path = 'a'",
        "SELECT id FROM content WHERE due = 1 LIMIT 200",
        "SELECT id FROM meaning WHERE passage_id = 1",
        "SELECT source_id, state FROM file WHERE content_id IS NOT NULL",
        "SELECT count(*), sum(size) FROM file WHERE source_id = 1 GROUP BY state, kind",
    ] {
        let plan: Vec<String> = db
            .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
            .unwrap()
            .query_map([], |row| row.get(3))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        let scans = plan
            .iter()
            .any(|step| step.starts_with("SCAN") && !step.contains("content_due"));
        assert!(!scans, "{sql}: {plan:?}");
    }
}
