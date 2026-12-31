//! The models of `resources/models/llm.lock` in an app's directory: SHA-256 checked before unpacking, unpacked by one
//! rename, with the hub `fetch-data-lock.py`'s lock rules and stamp. See docs/text.md#downloading-a-model.

use std::fmt;
use std::fs::{self, File};
use std::io::{self, BufReader, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sha2::{Digest, Sha256};

/// The lock the app's catalog is compiled from.
pub const LLM_LOCK: &str = include_str!("../../../resources/models/llm.lock");
/// The hub fetcher's stamp: `<sha256> <file count>`.
pub const STAMP: &str = ".assetant-sha256";
const ARCHIVE_SUFFIXES: [&str; 3] = [".tar.xz", ".tar.gz", ".tgz"];
const CHUNK: usize = 1 << 16;
/// Progress is reported per MiB, so a 270 MB model sends a few hundred events, not thousands.
const PROGRESS_STEP: u64 = 1 << 20;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
const READ_TIMEOUT: Duration = Duration::from_secs(60);

/// One row of a lock: the archive's SHA-256, its file name and where it is fetched from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockedModel {
    pub sha256: String,
    pub file: String,
    pub url: String,
}

impl LockedModel {
    /// The directory the archive unpacks to: its file name without `.tar.xz`, `.tar.gz` or `.tgz`.
    pub fn name(&self) -> Option<&str> {
        ARCHIVE_SUFFIXES
            .iter()
            .find_map(|suffix| self.file.strip_suffix(suffix))
            .filter(|name| !name.is_empty())
    }

    /// Whether this target runs the model: a `-dml` directory needs DirectML, which only Windows has (owner,
    /// 2026-12-01); `scripts/linux/fetch-models.sh` leaves it out the same way.
    pub fn runs_here(&self) -> bool {
        runs_on(self.name(), cfg!(windows))
    }
}

fn runs_on(name: Option<&str>, windows: bool) -> bool {
    name.is_some_and(|name| windows || !name.ends_with("-dml"))
}

/// Why a model is not on disk; the kind is what an app words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DownloadError {
    /// A lock line breaks the format, or names no archive.
    Lock(String),
    /// No connection, an unsupported scheme or a missing local file.
    Unreachable(String),
    HttpStatus(u16, String),
    /// The body ended or failed before its announced length.
    Truncated(String),
    HashMismatch {
        url: String,
        expected: String,
        actual: String,
    },
    /// Unreadable, or an entry outside `<name>/` or neither file nor directory.
    Archive(String),
    Storage(String),
    Cancelled,
}

impl DownloadError {
    /// The kind's name, snake case as `TextError::kind`; a host words each.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Lock(_) => "lock",
            Self::Unreachable(_) => "unreachable",
            Self::HttpStatus(..) => "http_status",
            Self::Truncated(_) => "truncated",
            Self::HashMismatch { .. } => "hash_mismatch",
            Self::Archive(_) => "archive",
            Self::Storage(_) => "storage",
            Self::Cancelled => "cancelled",
        }
    }
}

impl fmt::Display for DownloadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Lock(m) => write!(f, "the model lock is invalid: {m}"),
            Self::Unreachable(m) => write!(f, "the model could not be fetched: {m}"),
            Self::HttpStatus(status, url) => write!(f, "{url} answered HTTP {status}"),
            Self::Truncated(m) => write!(f, "the download ended early: {m}"),
            Self::HashMismatch {
                url,
                expected,
                actual,
            } => write!(f, "{url}: sha256 {actual}, the lock says {expected}"),
            Self::Archive(m) => write!(f, "the model archive was refused: {m}"),
            Self::Storage(m) => write!(f, "the model could not be stored: {m}"),
            Self::Cancelled => write!(f, "the download was cancelled"),
        }
    }
}

impl std::error::Error for DownloadError {}

/// The lock's rows; blank lines and `#` comments are skipped, as by the hub's `read_lock`.
pub fn read_lock(text: &str) -> Result<Vec<LockedModel>, DownloadError> {
    let mut rows: Vec<LockedModel> = Vec::new();
    for (number, line) in text.lines().enumerate() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.first().is_none_or(|first| first.starts_with('#')) {
            continue;
        }
        let line_no = number + 1;
        let [sha, file, url] = fields[..] else {
            return Err(DownloadError::Lock(format!(
                "line {line_no}: expected 'sha256 file url', got {line:?}"
            )));
        };
        let sha = sha.to_ascii_lowercase();
        if sha.len() != 64 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(DownloadError::Lock(format!(
                "line {line_no}: {sha:?} is no sha256"
            )));
        }
        if file.contains(['/', '\\']) || file == "." || file == ".." {
            return Err(DownloadError::Lock(format!(
                "line {line_no}: {file:?} is not a plain file name"
            )));
        }
        if rows.iter().any(|row| row.file == file) {
            return Err(DownloadError::Lock(format!(
                "line {line_no}: a second line for {file}"
            )));
        }
        rows.push(LockedModel {
            sha256: sha,
            file: file.into(),
            url: url.into(),
        });
    }
    Ok(rows)
}

/// The archive rows of the compiled lock this target runs: the models an app offers.
pub fn catalog() -> Vec<LockedModel> {
    // A broken lock fails this crate's tests, so the empty fallback never ships.
    read_lock(LLM_LOCK)
        .unwrap_or_default()
        .into_iter()
        .filter(LockedModel::runs_here)
        .collect()
}

/// The unpacked directory, when its stamp names this archive and the number of files it unpacked.
pub fn installed(model: &LockedModel, root: &Path) -> Option<PathBuf> {
    let target = root.join(model.name()?);
    let stamp = fs::read_to_string(target.join(STAMP)).ok()?;
    // The count catches a file deleted under a kept stamp.
    (stamp.trim() == format!("{} {}", model.sha256, file_count(&target))).then_some(target)
}

/// Asks the server for the archive's size without fetching it; `None` when it does not say.
pub fn remote_size(url: &str) -> Result<Option<u64>, DownloadError> {
    if let Some(path) = local_path(url) {
        return fs::metadata(&path)
            .map(|m| Some(m.len()))
            .map_err(|e| DownloadError::Unreachable(format!("{url}: {e}")));
    }
    let response = request(ureq::head(web_url(url)?))
        .call()
        .map_err(|e| DownloadError::Unreachable(format!("{url}: {e}")))?;
    checked_status(response.status().as_u16(), url)?;
    Ok(response
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse().ok()))
}

/// The model's directory under `root`, reused or fetched, checked and unpacked; `progress` gets bytes and total.
pub fn ensure(
    model: &LockedModel,
    root: &Path,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<PathBuf, DownloadError> {
    let name = model
        .name()
        .ok_or_else(|| DownloadError::Lock(format!("{} is no archive", model.file)))?;
    if let Some(dir) = installed(model, root) {
        return Ok(dir);
    }
    fs::create_dir_all(root).map_err(storage(root))?;
    let part = root.join(format!(".{}.part", model.file));
    let result = fetch(&model.url, &part, cancel, progress)
        .and_then(|actual| checked(model, actual))
        .and_then(|()| unpack(&part, model, name, root));
    let _ = fs::remove_file(&part);
    result
}

/// Whether each of `files` stands in `dir`, where [`ensure_files`] gives a file its name only after the check.
pub fn files_here(files: &[LockedModel], dir: &Path) -> bool {
    files.iter().all(|model| dir.join(&model.file).is_file())
}

/// Plain files, as a lock names them, in `dir`: what is missing is fetched and checked; `progress` counts over all of them.
pub fn ensure_files(
    files: &[LockedModel],
    dir: &Path,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64),
) -> Result<(), DownloadError> {
    fs::create_dir_all(dir).map_err(storage(dir))?;
    let mut before = 0;
    for model in files {
        let target = dir.join(&model.file);
        if target.is_file() {
            continue;
        }
        let part = dir.join(format!(".{}.part", model.file));
        let mut done = 0;
        let result = fetch(&model.url, &part, cancel, &mut |bytes, _| {
            done = bytes;
            progress(before + bytes);
        })
        .and_then(|actual| checked(model, actual))
        .and_then(|()| fs::rename(&part, &target).map_err(storage(&target)));
        if result.is_err() {
            let _ = fs::remove_file(&part);
        }
        result?;
        before += done;
    }
    Ok(())
}

fn checked(model: &LockedModel, actual: String) -> Result<(), DownloadError> {
    if actual == model.sha256 {
        return Ok(());
    }
    Err(DownloadError::HashMismatch {
        url: model.url.clone(),
        expected: model.sha256.clone(),
        actual,
    })
}

fn storage(path: &Path) -> impl Fn(io::Error) -> DownloadError + '_ {
    move |e| DownloadError::Storage(format!("{}: {e}", path.display()))
}

fn checked_status(status: u16, url: &str) -> Result<(), DownloadError> {
    if (200..300).contains(&status) {
        Ok(())
    } else {
        Err(DownloadError::HttpStatus(status, url.into()))
    }
}

/// The path a `file://` URL names; `file:///C:/x` is `C:/x` on Windows.
fn local_path(url: &str) -> Option<PathBuf> {
    let path = url.strip_prefix("file://")?;
    let bytes = path.as_bytes();
    let drive = bytes.len() > 2 && bytes[0] == b'/' && bytes[2] == b':';
    Some(PathBuf::from(if cfg!(windows) && drive {
        &path[1..]
    } else {
        path
    }))
}

fn web_url(url: &str) -> Result<&str, DownloadError> {
    if url.starts_with("https://") || url.starts_with("http://") {
        Ok(url)
    } else {
        Err(DownloadError::Unreachable(format!(
            "{url}: only https, http and file URLs are fetched"
        )))
    }
}

fn request(
    builder: ureq::RequestBuilder<ureq::typestate::WithoutBody>,
) -> ureq::RequestBuilder<ureq::typestate::WithoutBody> {
    builder
        .config()
        .http_status_as_error(false)
        .timeout_connect(Some(CONNECT_TIMEOUT))
        .timeout_per_read(Some(READ_TIMEOUT))
        .build()
}

/// The body to read and its announced length.
fn open(url: &str) -> Result<(Box<dyn Read>, Option<u64>), DownloadError> {
    if let Some(path) = local_path(url) {
        let file =
            File::open(&path).map_err(|e| DownloadError::Unreachable(format!("{url}: {e}")))?;
        let size = file.metadata().ok().map(|m| m.len());
        return Ok((Box::new(file), size));
    }
    let response = request(ureq::get(web_url(url)?))
        .call()
        .map_err(|e| DownloadError::Unreachable(format!("{url}: {e}")))?;
    checked_status(response.status().as_u16(), url)?;
    let body = response.into_body();
    let size = body.content_length();
    Ok((Box::new(body.into_reader()), size))
}

/// The body into `part`, hashed on the way; the SHA-256 as lowercase hex.
fn fetch(
    url: &str,
    part: &Path,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(u64, Option<u64>),
) -> Result<String, DownloadError> {
    let (mut body, total) = open(url)?;
    let mut out = File::create(part).map_err(storage(part))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; CHUNK];
    let (mut done, mut shown) = (0u64, 0u64);
    progress(0, total);
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err(DownloadError::Cancelled);
        }
        let read = match body.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => read,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => {
                return Err(DownloadError::Truncated(format!(
                    "{url}: {e} after {done} bytes"
                )))
            }
        };
        hasher.update(&buffer[..read]);
        out.write_all(&buffer[..read]).map_err(storage(part))?;
        done += read as u64;
        if done - shown >= PROGRESS_STEP {
            progress(done, total);
            shown = done;
        }
    }
    out.sync_all().map_err(storage(part))?;
    progress(done, total);
    match total {
        Some(total) if total != done => Err(DownloadError::Truncated(format!(
            "{url}: {done} of {total} bytes"
        ))),
        _ => Ok(hex(&hasher.finalize())),
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn file_count(dir: &Path) -> usize {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    entries
        .flatten()
        .map(|entry| match entry.file_type() {
            Ok(kind) if kind.is_dir() => file_count(&entry.path()),
            Ok(kind) if kind.is_file() && entry.file_name() != STAMP => 1,
            _ => 0,
        })
        .sum()
}

/// A directory beside the target that no other download names, so a cut-off unpack never looks installed.
fn scratch_dir(root: &Path, name: &str) -> Result<PathBuf, DownloadError> {
    static SERIAL: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.subsec_nanos());
    let serial = SERIAL.fetch_add(1, Ordering::Relaxed);
    let dir = root.join(format!(".{name}.{}.{nanos}.{serial}", std::process::id()));
    fs::create_dir(&dir).map_err(storage(&dir))?;
    Ok(dir)
}

/// The checked archive's `<name>/` at `root/<name>`, stamped, by one rename.
fn unpack(
    archive: &Path,
    model: &LockedModel,
    name: &str,
    root: &Path,
) -> Result<PathBuf, DownloadError> {
    let scratch = scratch_dir(root, name)?;
    let result = unpack_into(archive, &model.file, name, &scratch).and_then(|fresh| {
        let stamp = format!("{} {}\n", model.sha256, file_count(&fresh));
        fs::write(fresh.join(STAMP), stamp).map_err(storage(&fresh))?;
        let target = root.join(name);
        if target.exists() {
            fs::remove_dir_all(&target).map_err(storage(&target))?;
        }
        fs::rename(&fresh, &target).map_err(storage(&target))?;
        Ok(target)
    });
    let _ = fs::remove_dir_all(&scratch);
    result
}

fn decoder(archive: &Path, file: &str) -> Result<Box<dyn Read>, DownloadError> {
    let bytes = BufReader::new(File::open(archive).map_err(storage(archive))?);
    Ok(if file.ends_with(".tar.xz") {
        Box::new(liblzma::read::XzDecoder::new(bytes))
    } else {
        Box::new(flate2::read::GzDecoder::new(bytes))
    })
}

/// An entry's path below `<name>/`, refused when it leaves it: `..`, a root, a drive or another first directory.
fn checked_path(path: &Path, name: &str) -> Result<PathBuf, DownloadError> {
    let mut parts = path.components().filter(|c| *c != Component::CurDir);
    let first = parts.next();
    let rest: Option<PathBuf> = parts
        .map(|c| match c {
            Component::Normal(part) => Some(part),
            _ => None,
        })
        .collect();
    match (first, rest) {
        (Some(Component::Normal(top)), Some(rest)) if top == name => Ok(Path::new(name).join(rest)),
        _ => Err(DownloadError::Archive(format!(
            "{} lies outside the {name}/ every archive unpacks to",
            path.display()
        ))),
    }
}

fn unpack_into(
    archive: &Path,
    file: &str,
    name: &str,
    scratch: &Path,
) -> Result<PathBuf, DownloadError> {
    let unreadable = |e: io::Error| DownloadError::Archive(format!("{file}: {e}"));
    let mut tar = tar::Archive::new(decoder(archive, file)?);
    for entry in tar.entries().map_err(unreadable)? {
        let mut entry = entry.map_err(unreadable)?;
        let kind = entry.header().entry_type();
        if kind == tar::EntryType::XGlobalHeader {
            continue;
        }
        let path = entry.path().map_err(unreadable)?.into_owned();
        let dest = scratch.join(checked_path(&path, name)?);
        if kind.is_dir() {
            fs::create_dir_all(&dest).map_err(storage(&dest))?;
        } else if kind.is_file() {
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent).map_err(storage(parent))?;
            }
            let mut out = File::create(&dest).map_err(storage(&dest))?;
            io::copy(&mut entry, &mut out).map_err(unreadable)?;
        } else {
            return Err(DownloadError::Archive(format!(
                "{}: a {kind:?} entry; only files and directories are unpacked",
                path.display()
            )));
        }
    }
    let fresh = scratch.join(name);
    if fresh.is_dir() {
        Ok(fresh)
    } else {
        Err(DownloadError::Archive(format!("{file} holds no {name}/")))
    }
}

#[cfg(test)]
#[path = "download_tests.rs"]
mod tests;
