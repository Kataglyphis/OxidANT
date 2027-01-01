//! A model for meaning inside this program: nobody has to set up a server, and no text leaves the program. Its files lie
//! in one folder, and the ONNX Runtime the program has anyway runs them on the processor.

use std::cmp::Reverse;
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::ScopedJoinHandle;
use std::time::{Duration, Instant};

use kataglyphis_ort::device::Device;
use kataglyphis_ort::session::{Input, ModelSession, Settings};
use kataglyphis_text::download::{read_lock, LockedModel};
use kataglyphis_text::{unit_length, TextError};
use sha2::{Digest, Sha256};
use tokenizers::{EncodeOptions, Tokenizer};

use crate::gate::{be_modest, Gate};
use crate::patience::{spawn, unless};
use crate::KnowledgeError;

/// A model nobody asked for so long gives its memory back; the model that answers does so after the same time.
const IDLE: Duration = Duration::from_secs(600);
/// Of a wait for its end the thread sleeps so many parts.
const LOOKS: u32 = 20;

/// The bytes of a file in one step of its check.
const READ_AT_ONCE: usize = 1 << 20;

const GRAPH: &str = "model.onnx";
const TOKENIZER: &str = "tokenizer.json";
/// The graph's names, the usual ones for a model of sentences.
const IDS: &str = "input_ids";
const MASK: &str = "attention_mask";
const POINT: &str = "sentence_embedding";

/// A file of its publisher that must be there byte by byte.
pub(crate) struct Part {
    pub(crate) name: &'static str,
    pub(crate) bytes: u64,
    pub(crate) sha256: &'static str,
}

/// A model this program can run.
pub(crate) struct Recipe {
    /// The folder its archive unpacks to, which is its name in the catalog too.
    pub(crate) folder: &'static str,
    /// The same model on a server: the points of both fit together, so an index may be used by either.
    pub(crate) name: &'static str,
    /// The numbers of a point.
    pub(crate) numbers: usize,
    /// The longest text it takes, in tokens with the two marks around it.
    pub(crate) longest: usize,
    /// The mark at the end of every text.
    pub(crate) end: u32,
    /// The graph is not among them: its bytes depend on the program that wrote it, and it does not load when it is broken.
    pub(crate) parts: &'static [Part],
}

/// `embeddinggemma-2` in 8 bits against its server's file in 16: the same first file for 255 of 255 questions, and no
/// point turned further than a cosine of 0.9993 (ModelANT's `embeddinggemma_2`).
static RECIPES: [Recipe; 1] = [Recipe {
    folder: "embeddinggemma_2-cpu",
    name: "embeddinggemma-2",
    numbers: 768,
    longest: 8_192,
    end: 1,
    parts: &[
        Part {
            name: "model_quantized.onnx_data",
            bytes: 313_724_928,
            sha256: "278a7ff1248c3618e4bd11a607fc54f7bdc7778854230f3956d3f86bd9db4f3b",
        },
        Part {
            name: TOKENIZER,
            bytes: 32_170_510,
            sha256: "4d777ef5bdc1aa36227abdfb77c3e49e7b9c892d16e1b6bda41c393504828be4",
        },
    ],
}];

/// The models this build can fetch and run for the search by meaning. They give points and no answers, so they are not
/// among `kataglyphis_text::download::catalog`. A row nobody has a recipe for is left out.
pub fn meaning_catalog() -> Vec<LockedModel> {
    const LOCK: &str = include_str!("../../../resources/models/meaning.lock");
    // A broken lock fails this crate's tests, so the empty fallback never ships.
    let rows = read_lock(LOCK).unwrap_or_default().into_iter();
    rows.filter(|row| recipe_of(row.name().unwrap_or_default()).is_some())
        .collect()
}

fn recipe_of(name: &str) -> Option<&'static Recipe> {
    RECIPES.iter().find(|recipe| recipe.folder == name)
}

/// A loaded model: one text at a time for each thread, and as many threads as like.
pub(crate) trait Points: Send + Sync {
    fn point(&self, text: &str) -> Result<Vec<f32>, TextError>;
}

type Load = dyn Fn() -> Result<Arc<dyn Points>, TextError> + Send + Sync;

#[derive(Default)]
struct Slot {
    loaded: Option<Arc<dyn Points>>,
    used: Option<Instant>,
}

/// The model, loaded for the first text and let go after a while without one.
pub(crate) struct Inside {
    pub(crate) name: &'static str,
    load: Box<Load>,
    idle: Duration,
    slot: Mutex<Slot>,
}

impl Inside {
    pub(crate) fn new(name: &str, folder: &Path) -> Result<Self, KnowledgeError> {
        let recipe = recipe_of(name).ok_or_else(|| {
            let known = RECIPES.iter().map(|recipe| recipe.folder);
            let known = known.collect::<Vec<_>>().join(", ");
            not_loaded(format!(
                "{name:?} is no model for meaning, which is {known}"
            ))
        })?;
        let folder: PathBuf = folder.into();
        let load = move || Ok(Arc::new(Model::load(recipe, &folder)?) as Arc<dyn Points>);
        Ok(Self::with(recipe.name, Box::new(load), IDLE))
    }

    pub(crate) fn with(name: &'static str, load: Box<Load>, idle: Duration) -> Self {
        Self {
            name,
            load,
            idle,
            slot: Mutex::default(),
        }
    }

    fn slot(&self) -> MutexGuard<'_, Slot> {
        self.slot.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The model for one text. Whoever comes while it is loaded waits for it: a second one would need the memory twice.
    fn loaded(self: &Arc<Self>) -> Result<Arc<dyn Points>, TextError> {
        let mut slot = self.slot();
        let loaded = match &slot.loaded {
            Some(loaded) => loaded.clone(),
            None => {
                let loaded = (self.load)()?;
                self.rest_when_idle();
                slot.loaded.insert(loaded).clone()
            }
        };
        slot.used = Some(Instant::now());
        Ok(loaded)
    }

    /// Lets the model go once nobody has asked for `idle`. The thread ends with it, or with the last owner of the model.
    fn rest_when_idle(self: &Arc<Self>) {
        let (model, look_again) = (Arc::downgrade(self), self.idle / LOOKS);
        let watch = move || loop {
            std::thread::sleep(look_again);
            let Some(model) = model.upgrade() else {
                return;
            };
            let mut slot = model.slot();
            if slot.used.is_none_or(|used| used.elapsed() >= model.idle) {
                slot.loaded = None;
                return;
            }
        };
        // Without a thread for it the model stays, which costs memory and no answer.
        let _ = spawn("knowledge-idle", watch);
    }

    /// The points of a few texts, or an error after `limit`; a model that is still loading then is there for the next.
    pub(crate) fn embed(
        self: &Arc<Self>,
        texts: &[String],
        limit: Option<Duration>,
    ) -> Result<Vec<Vec<f32>>, TextError> {
        let embed = |model: &Arc<Self>, texts: &[String]| {
            let points = texts.iter().map(|text| model.loaded()?.point(text));
            points.collect()
        };
        let Some(limit) = limit else {
            return embed(self, texts);
        };
        let (model, texts, start) = (self.clone(), texts.to_vec(), Instant::now());
        let points = unless(
            || start.elapsed() >= limit,
            move || embed(&model, texts.as_slice()),
        );
        let late = "timeout: the model in this program takes too long";
        points
            .map_err(|e| TextError::GenerationFailed(e.to_string()))?
            .unwrap_or_else(|| Err(TextError::EndpointTimedOut(late.into())))
    }

    /// The points of many texts, by as many threads as `gate` allows, each with one text at a time. That is faster than
    /// one text on all threads, and it lets the job stand aside after every text.
    pub(crate) fn embed_modestly(
        self: &Arc<Self>,
        texts: &[String],
        gate: &Gate,
    ) -> Result<Vec<Vec<f32>>, TextError> {
        let mut order: Vec<usize> = (0..texts.len()).collect();
        // The longest first: then no thread is left alone with one at the end.
        order.sort_by_key(|at| Reverse(texts[*at].len()));
        let next = AtomicUsize::new(0);
        let work = || {
            be_modest();
            let mut points = Vec::new();
            while let Some(at) = order.get(next.fetch_add(1, Ordering::Relaxed)) {
                let point = match gate.may_go_on() {
                    true => self.loaded().and_then(|model| model.point(&texts[*at])),
                    false => Err(TextError::GenerationFailed("stopped".into())),
                };
                // One that failed ends the batch, so the others need no point any more.
                let point = point.inspect_err(|_| next.store(texts.len(), Ordering::Relaxed))?;
                points.push((*at, point));
            }
            Ok(points)
        };
        let done: Result<Vec<_>, TextError> = std::thread::scope(|scope| {
            let threads = gate.workers.clamp(1, texts.len().max(1));
            let threads: Vec<_> = (0..threads).map(|_| scope.spawn(work)).collect();
            threads.into_iter().map(end_of).collect()
        });
        let mut points: Vec<_> = done?.into_iter().flatten().collect();
        points.sort_unstable_by_key(|(at, _)| *at);
        Ok(points.into_iter().map(|(_, point)| point).collect())
    }

    #[cfg(test)]
    pub(crate) fn is_loaded(&self) -> bool {
        self.slot().loaded.is_some()
    }
}

/// What a thread gave; its panic goes on in this one.
fn end_of<T>(thread: ScopedJoinHandle<'_, T>) -> T {
    let done = thread.join();
    done.unwrap_or_else(|panic| std::panic::resume_unwind(panic))
}

fn not_loaded(why: String) -> TextError {
    TextError::ModelLoadFailed(why)
}

/// The files of a [`Recipe`], loaded.
pub(crate) struct Model {
    recipe: &'static Recipe,
    tokenizer: Tokenizer,
    session: ModelSession,
    /// Held for a text of more than [`LARGE`] tokens.
    one_large: Mutex<()>,
}

/// A text takes memory with the square of its tokens. Ordinary stretches have up to 800; one without words, as a PDF with
/// broken fonts gives it, has 5,000 and takes 2.5 GB. So such texts go one at a time and give their memory back.
const LARGE: usize = 1_024;

/// Every thread that asks computes its own text, so ONNX Runtime needs no threads. The texts differ in length, so a plan
/// for the memory of one fits no other.
const SETTINGS: Settings = Settings {
    intra_threads: 1,
    inter_threads: Some(1),
    spin: false,
    parallel: false,
    memory_pattern: false,
    profile: None,
};

impl Model {
    pub(crate) fn load(recipe: &'static Recipe, folder: &Path) -> Result<Self, TextError> {
        // First: ONNX Runtime may map the numbers into memory, and then a file that is too short would end the program.
        for part in recipe.parts {
            has_its_length(folder, part)?;
        }
        std::thread::scope(|scope| {
            let checks = recipe.parts.iter();
            let checks = checks.map(|part| scope.spawn(|| is_whole(folder, part)));
            let checks: Vec<_> = checks.collect();
            let tokenizer = scope.spawn(|| read_tokenizer(folder));
            let session = open_graph(recipe, folder);
            let tokenizer = end_of(tokenizer);
            // A damaged file is the better reason than what came of it.
            checks.into_iter().try_for_each(end_of)?;
            Ok(Self {
                recipe,
                tokenizer: tokenizer?,
                session: session?,
                one_large: Mutex::default(),
            })
        })
    }

    pub(crate) fn tokens(&self, text: &str) -> Result<Vec<i64>, TextError> {
        let failed = |e: tokenizers::Error| TextError::EncodeFailed(e.to_string());
        let done = self.tokenizer.encode(text, &EncodeOptions::default());
        let done = done.wait().map_err(failed)?;
        let mut ids = done.first().map_or(&[][..], |text| text.ids()).to_vec();
        if ids.len() > self.recipe.longest {
            ids.truncate(self.recipe.longest - 1);
            ids.push(self.recipe.end);
        }
        Ok(ids.into_iter().map(i64::from).collect())
    }
}

impl Points for Model {
    fn point(&self, text: &str) -> Result<Vec<f32>, TextError> {
        let ids = self.tokens(text)?;
        let (mask, shape) = (vec![1_i64; ids.len()], [1, ids.len()]);
        let input = |name, values| Input {
            name,
            values,
            shape: &shape,
        };
        let failed = |why: String| TextError::GenerationFailed(why);
        let inputs = [input(IDS, &ids), input(MASK, &mask)];
        let outputs = if ids.len() > LARGE {
            let _alone = self
                .one_large
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            self.session.run_large(&inputs)
        } else {
            self.session.run(&inputs)
        };
        let outputs = outputs.map_err(|e| failed(format!("{e:?}")))?;
        let names = self.session.output_names();
        let at = names.iter().position(|name| name == POINT);
        let point = at.and_then(|at| outputs.get(at));
        let point = point.map(|(_, point)| point.to_vec());
        let point = point.filter(|point| point.len() == self.recipe.numbers);
        let none = || failed("the model gave no point".into());
        // A search compares directions and takes the length for 1, as a server's points have it.
        point.and_then(unit_length).ok_or_else(none)
    }
}

fn has_its_length(folder: &Path, part: &Part) -> Result<(), TextError> {
    let Part { name, bytes, .. } = part;
    match std::fs::metadata(folder.join(name)) {
        Err(e) => Err(not_loaded(format!("{name}: {e}"))),
        Ok(file) if file.len() != *bytes => {
            let has = file.len();
            Err(not_loaded(format!("{name} has {has} bytes, not {bytes}")))
        }
        Ok(_) => Ok(()),
    }
}

/// A single wrong number would make points nobody sees are wrong, so every load looks at every byte. It takes less time
/// than the tokenizer beside it.
fn is_whole(folder: &Path, part: &Part) -> Result<(), TextError> {
    let Part { name, sha256, .. } = part;
    match hash_of(&folder.join(name)) {
        Err(e) => Err(not_loaded(format!("{name}: {e}"))),
        Ok(hash) if hash != *sha256 => Err(not_loaded(format!("{name} is damaged"))),
        Ok(_) => Ok(()),
    }
}

pub(crate) fn hash_of(file: &Path) -> io::Result<String> {
    let (mut file, mut hash) = (File::open(file)?, Sha256::new());
    let mut bytes = vec![0; READ_AT_ONCE];
    loop {
        match file.read(&mut bytes)? {
            0 => break,
            read => hash.update(&bytes[..read]),
        }
    }
    let hash = hash.finalize();
    Ok(hash.iter().map(|byte| format!("{byte:02x}")).collect())
}

fn read_tokenizer(folder: &Path) -> Result<Tokenizer, TextError> {
    let json = std::fs::read(folder.join(TOKENIZER));
    let json = json.map_err(|e| not_loaded(format!("{TOKENIZER}: {e}")))?;
    tokenizers::from_bytes(json).map_err(|e| not_loaded(format!("{TOKENIZER}: {e}")))
}

fn open_graph(recipe: &Recipe, folder: &Path) -> Result<ModelSession, TextError> {
    let session = ModelSession::load(&folder.join(GRAPH), Device::Cpu, &SETTINGS);
    let session = session.map_err(|e| not_loaded(format!("{GRAPH}: {e}")))?;
    let (inputs, outputs) = (session.input_names(), session.output_names());
    let has = |names: &[String], name: &str| names.iter().any(|known| known == name);
    if inputs.len() == 2 && has(&inputs, IDS) && has(&inputs, MASK) && has(&outputs, POINT) {
        return Ok(session);
    }
    let name = recipe.folder;
    Err(not_loaded(format!("{GRAPH} is not the one of {name}")))
}
