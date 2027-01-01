//! What the model for meaning keeps of the computer's memory. Alone in its program, for other tests would change the number.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use kataglyphis_knowledge::{Control, Knowledge, LocalEmbedder, Missing, NewSource};
use kataglyphis_ort::ort_runtime::ensure_ort_loaded;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

const MODEL: &str = "embeddinggemma_2-cpu";

/// Where the archive of `meaning.lock` is unpacked, as the other models are.
fn real_model() -> Option<PathBuf> {
    let beside_the_lock = || Path::new(env!("CARGO_MANIFEST_DIR")).join("../../resources/models");
    let models = std::env::var_os("KATAGLYPHIS_LLM_MODELS").filter(|dir| !dir.is_empty());
    let folder = models.map_or_else(beside_the_lock, PathBuf::from);
    let folder = folder.join(MODEL);
    if folder.join("tokenizer.json").is_file() && ensure_ort_loaded().is_ok() {
        return Some(folder);
    }
    // The riscv64 lane emulates its CPU, where this model takes many minutes; it does not fetch it.
    let required = cfg!(not(target_arch = "riscv64"))
        && std::env::var("KATAGLYPHIS_REQUIRE_MODEL").as_deref() == Ok("1");
    assert!(
        !required,
        "no {} (scripts/linux/fetch-models.sh --meaning fetches it) or no ONNX Runtime",
        folder.display()
    );
    eprintln!("SKIP: no {} or no ONNX Runtime", folder.display());
    None
}

/// The megabytes this program holds.
fn held() -> u64 {
    let (pid, mut system) = (Pid::from_u32(std::process::id()), System::new().unwrap());
    system.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        false,
        ProcessRefreshKind::nothing().with_memory(),
    );
    system.process(pid).unwrap().memory() >> 20
}

#[test]
fn a_text_of_very_many_tokens_leaves_no_memory_taken() {
    let Some(model) = real_model() else { return };
    let (index, papers) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    // Of cuneiform the model knows no word, so every letter takes several tokens.
    let signs = (0..5_000).map(|i| char::from_u32(0x12000 + i % 900).unwrap());
    let paper = papers.path().join("Tafel.txt");
    std::fs::write(&paper, signs.collect::<String>()).unwrap();
    // A file somebody may still be writing waits.
    let paper = std::fs::File::options().append(true).open(paper).unwrap();
    let an_hour_ago = SystemTime::now() - Duration::from_secs(3_600);
    paper.set_modified(an_hour_ago).unwrap();
    let embedder = LocalEmbedder::inside(MODEL, &model).unwrap();
    let knowledge = Knowledge::open(index.path()).unwrap();
    let knowledge = knowledge.with_meaning(embedder);
    let source = knowledge.put_source(&NewSource {
        root: papers.path().to_string_lossy().into_owned(),
        approved: true,
        ..NewSource::default()
    });
    let control = Arc::new(Control::default());
    knowledge
        .look(source.unwrap(), Missing::Ask, &control)
        .unwrap();
    knowledge.read(&control).unwrap();
    let before = held();
    let understood = knowledge.understand(&control).unwrap();
    assert!(
        understood.passages > 0 && understood.failed == 0,
        "{understood:?}"
    );
    let taken = held().saturating_sub(before);
    assert!(taken < 1_000, "{taken} MB");
}
