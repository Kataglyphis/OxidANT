//! Writes the made-up household that `questions.jsonl` asks about: `household FOLDER`, and after the reading
//! `household FOLDER late`. See docs/knowledge.md.

#[path = "files/mod.rs"]
mod files;

use std::path::PathBuf;

use anyhow::{bail, Result};
use sha2::{Digest, Sha256};

/// Changes with any byte, name or date, for then two measurements are not of the same files.
fn fingerprint(files: &[files::File]) -> String {
    let mut hash = Sha256::new();
    for file in files {
        hash.update(format!(
            "{}\n{}\n{}\n",
            file.path,
            file.day.short(),
            file.bytes.len()
        ));
        hash.update(&file.bytes);
    }
    let hash = hash.finalize();
    hash.iter()
        .take(4)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (folder, files) = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        [folder] => (folder, files::files()),
        [folder, "late"] => (folder, files::late_files()),
        _ => bail!("usage: household FOLDER [late]"),
    };
    files::write(&PathBuf::from(folder), &files)?;
    println!("{} files, household {}", files.len(), fingerprint(&files));
    println!("the mass folder is {}", files::MASS_FOLDER);
    Ok(())
}
