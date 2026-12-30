use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::thread::JoinHandle;

use super::*;

const MODEL: &str = "tiny";

/// A tar stream whose names are written raw, so a test can plant `..` that `tar::Builder` refuses.
fn tar_of(entries: &[(&str, tar::EntryType, &[u8])]) -> Vec<u8> {
    let mut builder = tar::Builder::new(Vec::new());
    for (name, kind, data) in entries {
        let mut header = tar::Header::new_gnu();
        let raw = &mut header.as_gnu_mut().expect("gnu header").name;
        raw[..name.len()].copy_from_slice(name.as_bytes());
        header.set_entry_type(*kind);
        header.set_mode(0o644);
        header.set_size(data.len() as u64);
        if *kind == tar::EntryType::Symlink {
            header.set_link_name("target").expect("link name");
        }
        header.set_cksum();
        builder.append(&header, *data).expect("append");
    }
    builder.into_inner().expect("tar")
}

fn model_tar() -> Vec<u8> {
    tar_of(&[
        ("tiny/", tar::EntryType::Directory, b""),
        ("tiny/genai_config.json", tar::EntryType::Regular, b"{}"),
        (
            "./tiny/sub/tokenizer.json",
            tar::EntryType::Regular,
            b"{\"t\":1}",
        ),
    ])
}

fn xz(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = liblzma::write::XzEncoder::new(Vec::new(), 1);
    encoder.write_all(bytes).expect("xz");
    encoder.finish().expect("xz")
}

fn gz(bytes: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    encoder.write_all(bytes).expect("gz");
    encoder.finish().expect("gz")
}

fn sha(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

fn http(status: &str, body: &[u8], claimed: usize) -> Vec<u8> {
    let mut reply =
        format!("HTTP/1.1 {status}\r\nContent-Length: {claimed}\r\nConnection: close\r\n\r\n")
            .into_bytes();
    reply.extend_from_slice(body);
    reply
}

/// Answers one connection per reply, then stops listening; returns the base URL and the request lines.
fn serve(replies: Vec<Vec<u8>>) -> (String, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let handle = std::thread::spawn(move || {
        let mut lines = Vec::new();
        for reply in replies {
            let (mut stream, _) = listener.accept().expect("accept");
            let mut reader = BufReader::new(stream.try_clone().expect("clone"));
            let mut line = String::new();
            reader.read_line(&mut line).expect("request line");
            lines.push(line.trim().to_owned());
            loop {
                let mut header = String::new();
                if reader.read_line(&mut header).expect("header") <= 2 {
                    break;
                }
            }
            let _ = stream.write_all(&reply);
            let _ = stream.shutdown(std::net::Shutdown::Both);
        }
        lines
    });
    (base, handle)
}

fn locked(file: &str, bytes: &[u8], url: String) -> LockedModel {
    LockedModel {
        sha256: sha(bytes),
        file: file.into(),
        url,
    }
}

/// Each progress report: the bytes so far and the announced total.
type Seen = Vec<(u64, Option<u64>)>;

fn run(model: &LockedModel, root: &Path) -> (Result<PathBuf, DownloadError>, Seen) {
    let mut seen = Vec::new();
    let result = ensure(model, root, &AtomicBool::new(false), &mut |done, total| {
        seen.push((done, total));
    });
    (result, seen)
}

/// Nothing a failed download leaves: no part file, no scratch directory, no model.
fn assert_empty(root: &Path) {
    let left: Vec<_> = fs::read_dir(root)
        .map(|entries| entries.flatten().map(|e| e.file_name()).collect())
        .unwrap_or_default();
    assert!(left.is_empty(), "left behind: {left:?}");
}

#[test]
fn the_compiled_lock_offers_smollm2() {
    let models = catalog();
    let here = read_lock(LLM_LOCK)
        .expect("lock")
        .into_iter()
        .filter(LockedModel::runs_here)
        .count();
    assert_eq!(models.len(), here);
    let smol = models.first().expect("a model");
    assert_eq!(smol.name(), Some("smollm2_135m_instruct-cpu"));
    assert!(smol
        .url
        .starts_with("https://github.com/Kataglyphis/ModelANT/releases/download/"));
}

#[test]
fn a_directml_model_runs_only_on_windows() {
    assert!(!runs_on(Some("qwen3_0_6b-dml"), false));
    assert!(runs_on(Some("qwen3_0_6b-dml"), true));
    assert!(runs_on(Some("qwen3_0_6b-cpu"), false));
    assert!(!runs_on(None, true), "a row that is no archive is no model");
    let offered: Vec<_> = catalog()
        .into_iter()
        .filter_map(|m| m.name().map(str::to_owned))
        .collect();
    assert_eq!(
        offered.iter().any(|name| name.ends_with("-dml")),
        cfg!(windows) && LLM_LOCK.contains("-dml.tar"),
        "{offered:?}"
    );
}

#[test]
fn a_lock_follows_the_hub_rules() {
    let good = format!("# c\n\n{}  a.tar.xz  https://x/a\n", "AB".repeat(32));
    let rows = read_lock(&good).expect("good lock");
    assert_eq!(rows[0].sha256, "ab".repeat(32));
    let bad = [
        "abc a.tar.xz".to_owned(),
        "xyz a.tar.xz https://x".to_owned(),
        format!("{} ../a.tar.xz https://x", "a".repeat(64)),
        format!("{} .. https://x", "a".repeat(64)),
        format!("{0} a.tgz https://x\n{0} a.tgz https://y", "a".repeat(64)),
    ];
    for lock in bad {
        assert!(
            matches!(read_lock(&lock), Err(DownloadError::Lock(_))),
            "{lock}"
        );
    }
}

#[test]
fn only_archives_name_a_directory() {
    let named = |file: &str| {
        LockedModel {
            sha256: String::new(),
            file: file.into(),
            url: String::new(),
        }
        .name()
        .map(str::to_owned)
    };
    assert_eq!(named("m.tar.xz").as_deref(), Some("m"));
    assert_eq!(named("m.tar.gz").as_deref(), Some("m"));
    assert_eq!(named("m.tgz").as_deref(), Some("m"));
    assert_eq!(named(".tar.xz"), None);
    assert_eq!(named("m.LICENSE"), None);
    let root = tempfile::tempdir().expect("tmp");
    let licence = LockedModel {
        sha256: "a".repeat(64),
        file: "m.LICENSE".into(),
        url: "https://x".into(),
    };
    assert!(matches!(
        run(&licence, root.path()).0,
        Err(DownloadError::Lock(_))
    ));
}

#[test]
fn a_checked_download_unpacks_stamps_and_is_reused() {
    let archive = xz(&model_tar());
    let (base, server) = serve(vec![http("200 OK", &archive, archive.len())]);
    let model = locked("tiny.tar.xz", &archive, format!("{base}/tiny.tar.xz"));
    let root = tempfile::tempdir().expect("tmp");
    let (result, seen) = run(&model, root.path());
    let dir = result.expect("downloaded");
    assert_eq!(dir, root.path().join(MODEL));
    assert_eq!(
        fs::read(dir.join("sub/tokenizer.json")).expect("file"),
        b"{\"t\":1}"
    );
    let stamp = fs::read_to_string(dir.join(STAMP)).expect("stamp");
    assert_eq!(stamp, format!("{} 2\n", model.sha256));
    let size = archive.len() as u64;
    assert_eq!(seen.first(), Some(&(0, Some(size))));
    assert_eq!(seen.last(), Some(&(size, Some(size))));
    assert_eq!(
        server.join().expect("server"),
        ["GET /tiny.tar.xz HTTP/1.1"]
    );
    // The server is gone: a second download would fail, so this one reads the stamp only.
    assert_eq!(run(&model, root.path()).0.expect("reused"), dir);
    assert_eq!(installed(&model, root.path()), Some(dir.clone()));
    fs::remove_file(dir.join("genai_config.json")).expect("remove");
    assert_eq!(installed(&model, root.path()), None);
}

#[test]
fn a_gzip_archive_from_a_file_url_replaces_a_stale_directory() {
    let archive = gz(&model_tar());
    let root = tempfile::tempdir().expect("tmp");
    let source = root.path().join("src");
    fs::create_dir(&source).expect("src");
    fs::write(source.join("tiny.tgz"), &archive).expect("write");
    let models = root.path().join("models");
    fs::create_dir_all(models.join(MODEL)).expect("stale");
    fs::write(models.join(MODEL).join("junk"), b"old").expect("junk");
    let url = format!("file://{}", source.join("tiny.tgz").display());
    let model = locked("tiny.tgz", &archive, url);
    let dir = run(&model, &models).0.expect("downloaded");
    assert!(dir.join("genai_config.json").is_file());
    assert!(!dir.join("junk").exists());
}

#[test]
fn a_changed_byte_fails_the_check_and_leaves_nothing() {
    let archive = xz(&model_tar());
    let mut changed = archive.clone();
    changed[archive.len() / 2] ^= 1;
    let (base, server) = serve(vec![http("200 OK", &changed, changed.len())]);
    let model = locked("tiny.tar.xz", &archive, format!("{base}/tiny.tar.xz"));
    let root = tempfile::tempdir().expect("tmp");
    let err = run(&model, root.path()).0.expect_err("mismatch");
    let DownloadError::HashMismatch {
        expected, actual, ..
    } = &err
    else {
        panic!("{err}");
    };
    assert_eq!((expected, actual), (&model.sha256, &sha(&changed)));
    assert!(err.to_string().contains("the lock says"));
    server.join().expect("server");
    assert_empty(root.path());
}

#[test]
fn a_cut_body_is_truncated_and_leaves_nothing() {
    let archive = xz(&model_tar());
    let half = &archive[..archive.len() / 2];
    let (base, server) = serve(vec![http("200 OK", half, archive.len())]);
    let model = locked("tiny.tar.xz", &archive, format!("{base}/tiny.tar.xz"));
    let root = tempfile::tempdir().expect("tmp");
    let err = run(&model, root.path()).0.expect_err("truncated");
    assert!(matches!(err, DownloadError::Truncated(_)), "{err}");
    server.join().expect("server");
    assert_empty(root.path());
}

fn refused(entries: &[(&str, tar::EntryType, &[u8])]) -> (DownloadError, tempfile::TempDir) {
    let archive = gz(&tar_of(entries));
    let root = tempfile::tempdir().expect("tmp");
    let path = root.path().join("tiny.tar.gz");
    fs::write(&path, &archive).expect("write");
    let models = root.path().join("models");
    let model = locked(
        "tiny.tar.gz",
        &archive,
        format!("file://{}", path.display()),
    );
    let err = run(&model, &models).0.expect_err("refused");
    assert_empty(&models);
    (err, root)
}

#[test]
fn an_entry_outside_the_model_directory_is_refused() {
    let file = tar::EntryType::Regular;
    for name in ["tiny/../../evil", "/tiny/evil", "other/evil"] {
        let (err, root) = refused(&[("tiny/a", file, b"a"), (name, file, b"evil")]);
        assert!(
            matches!(&err, DownloadError::Archive(m) if m.contains("outside")),
            "{name}: {err}"
        );
        assert!(!root.path().join("evil").exists());
    }
}

#[test]
fn links_and_empty_or_broken_archives_are_refused() {
    let (err, _root) = refused(&[("tiny/link", tar::EntryType::Symlink, b"")]);
    assert!(
        matches!(&err, DownloadError::Archive(m) if m.contains("Symlink")),
        "{err}"
    );
    let (err, _root) = refused(&[]);
    assert!(
        matches!(&err, DownloadError::Archive(m) if m.contains("holds no tiny/")),
        "{err}"
    );
    let root = tempfile::tempdir().expect("tmp");
    let junk = b"not an xz stream".to_vec();
    let path = root.path().join("junk");
    fs::write(&path, &junk).expect("write");
    let models = root.path().join("models");
    let model = locked("tiny.tar.xz", &junk, format!("file://{}", path.display()));
    let err = run(&model, &models).0.expect_err("broken");
    assert!(matches!(err, DownloadError::Archive(_)), "{err}");
    assert_empty(&models);
}

#[test]
fn a_global_pax_header_is_skipped() {
    let archive = gz(&tar_of(&[
        ("pax_global_header", tar::EntryType::XGlobalHeader, b""),
        ("tiny/genai_config.json", tar::EntryType::Regular, b"{}"),
    ]));
    let root = tempfile::tempdir().expect("tmp");
    let path = root.path().join("tiny.tgz");
    fs::write(&path, &archive).expect("write");
    let model = locked("tiny.tgz", &archive, format!("file://{}", path.display()));
    let dir = run(&model, &root.path().join("m")).0.expect("unpacked");
    assert!(dir.join("genai_config.json").is_file());
}

#[test]
fn unreachable_sources_and_statuses_are_typed() {
    let root = tempfile::tempdir().expect("tmp");
    let (base, server) = serve(vec![http("404 Not Found", b"", 0)]);
    let model = locked("tiny.tar.xz", b"", format!("{base}/missing"));
    let err = run(&model, root.path()).0.expect_err("404");
    assert_eq!(err, DownloadError::HttpStatus(404, model.url.clone()));
    assert!(err.to_string().contains("HTTP 404"));
    server.join().expect("server");
    for url in [
        "ftp://x/tiny.tar.xz",
        "file:///no/such/tiny.tar.xz",
        base.as_str(),
    ] {
        let model = locked("tiny.tar.xz", b"", url.to_owned());
        let err = run(&model, root.path()).0.expect_err("unreachable");
        assert!(matches!(err, DownloadError::Unreachable(_)), "{url}: {err}");
    }
    assert_empty(root.path());
}

#[test]
fn a_cancel_ends_the_download_and_leaves_nothing() {
    let archive = xz(&model_tar());
    let root = tempfile::tempdir().expect("tmp");
    let path = root.path().join("tiny.tar.xz");
    fs::write(&path, &archive).expect("write");
    let models = root.path().join("models");
    let model = locked(
        "tiny.tar.xz",
        &archive,
        format!("file://{}", path.display()),
    );
    let err =
        ensure(&model, &models, &AtomicBool::new(true), &mut |_, _| {}).expect_err("cancelled");
    assert_eq!(err, DownloadError::Cancelled);
    assert_eq!(err.to_string(), "the download was cancelled");
    assert_empty(&models);
}

/// Two plain files on this disk, as a lock names them, and the directory they are fetched into.
fn two_files(root: &Path) -> (Vec<LockedModel>, PathBuf) {
    let files = [("a.json", b"{}".as_slice()), ("weights", b"12345")]
        .map(|(name, bytes)| {
            fs::write(root.join(name), bytes).expect("write");
            locked(name, bytes, format!("file://{}", root.join(name).display()))
        })
        .to_vec();
    (files, root.join("model"))
}

#[test]
fn plain_files_are_checked_counted_together_and_kept() {
    let root = tempfile::tempdir().expect("tmp");
    let (files, dir) = two_files(root.path());
    assert!(!files_here(&files, &dir));
    let mut seen = Vec::new();
    let idle = AtomicBool::new(false);
    ensure_files(&files, &dir, &idle, &mut |bytes| seen.push(bytes)).expect("fetched");
    assert_eq!(seen, [0, 2, 2, 7]);
    assert!(files_here(&files, &dir));
    assert_eq!(fs::read(dir.join("weights")).expect("file"), b"12345");
    // Without their sources a second fetch would fail, so this one takes what is there.
    fs::remove_file(root.path().join("a.json")).expect("remove");
    fs::remove_file(root.path().join("weights")).expect("remove");
    ensure_files(&files, &dir, &idle, &mut |_| {}).expect("kept");
    assert_eq!(fs::read_dir(&dir).expect("dir").count(), 2);
}

#[test]
fn a_changed_or_cancelled_plain_file_never_gets_its_name() {
    let root = tempfile::tempdir().expect("tmp");
    let (files, dir) = two_files(root.path());
    fs::write(root.path().join("weights"), b"12344").expect("change");
    let err = ensure_files(&files, &dir, &AtomicBool::new(false), &mut |_| {}).expect_err("hash");
    assert!(matches!(err, DownloadError::HashMismatch { .. }), "{err}");
    assert!(!files_here(&files, &dir));
    let left = fs::read_dir(&dir).expect("dir").flatten();
    assert_eq!(left.map(|e| e.file_name()).collect::<Vec<_>>(), ["a.json"]);
    let err = ensure_files(&files, &dir, &AtomicBool::new(true), &mut |_| {}).expect_err("cancel");
    assert_eq!(err, DownloadError::Cancelled);
    assert!(!files_here(&files, &dir));
}

#[test]
fn the_remote_size_comes_from_a_head_request_or_the_file() {
    let (base, server) = serve(vec![http("200 OK", b"", 1234), http("500 Oops", b"", 0)]);
    assert_eq!(remote_size(&format!("{base}/a")), Ok(Some(1234)));
    assert_eq!(
        remote_size(&format!("{base}/b")),
        Err(DownloadError::HttpStatus(500, format!("{base}/b")))
    );
    assert_eq!(
        server.join().expect("server"),
        ["HEAD /a HTTP/1.1", "HEAD /b HTTP/1.1"]
    );
    let root = tempfile::tempdir().expect("tmp");
    let path = root.path().join("f");
    fs::write(&path, b"12345").expect("write");
    assert_eq!(
        remote_size(&format!("file://{}", path.display())),
        Ok(Some(5))
    );
    for url in ["ftp://x", "file:///no/such/file", base.as_str()] {
        assert!(
            matches!(remote_size(url), Err(DownloadError::Unreachable(_))),
            "{url}"
        );
    }
}

#[test]
fn an_https_url_reaches_tls_over_aws_lc() {
    // ureq 3.6 panics on https without a provider; the server's plain HTTP reply fails the handshake instead.
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("https://{}/a", listener.local_addr().expect("addr"));
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let _ = stream.write_all(&http("200 OK", b"", 0));
    });
    let err = remote_size(&url).expect_err("no TLS server");
    assert!(matches!(err, DownloadError::Unreachable(_)), "{err}");
    server.join().expect("server");
}

#[test]
fn every_failure_names_itself() {
    let texts = [
        (
            DownloadError::Lock("x".into()),
            "the model lock is invalid: x",
        ),
        (
            DownloadError::Unreachable("x".into()),
            "the model could not be fetched: x",
        ),
        (
            DownloadError::Truncated("x".into()),
            "the download ended early: x",
        ),
        (
            DownloadError::Archive("x".into()),
            "the model archive was refused: x",
        ),
        (
            DownloadError::Storage("x".into()),
            "the model could not be stored: x",
        ),
    ];
    for (err, text) in texts {
        assert_eq!(err.to_string(), text);
    }
}

#[test]
fn a_root_that_is_a_file_is_a_storage_failure() {
    let root = tempfile::tempdir().expect("tmp");
    let file = root.path().join("file");
    fs::write(&file, b"x").expect("write");
    let model = locked("tiny.tar.xz", b"", "https://x/tiny.tar.xz".into());
    let err = run(&model, &file).0.expect_err("storage");
    assert!(matches!(err, DownloadError::Storage(_)), "{err}");
}

#[test]
fn a_file_url_names_a_local_path() {
    assert_eq!(
        local_path("file:///tmp/m.tgz"),
        Some(PathBuf::from("/tmp/m.tgz"))
    );
    assert_eq!(local_path("https://x"), None);
    let drive = local_path("file:///C:/m.tgz").expect("path");
    assert_eq!(
        drive,
        PathBuf::from(if cfg!(windows) {
            "C:/m.tgz"
        } else {
            "/C:/m.tgz"
        })
    );
}
