//! A throwaway leaf certificate for `localhost` and 127.0.0.1, made per run by the image's `openssl`, so no private
//! key is ever committed.

use std::path::PathBuf;

pub struct TestPair {
    _dir: tempfile::TempDir,
    pub cert: PathBuf,
    pub key: PathBuf,
}

pub fn test_pair() -> TestPair {
    let dir = tempfile::tempdir().unwrap();
    let (cert, key) = (dir.path().join("cert.pem"), dir.path().join("key.pem"));
    // `req` needs a config file, and a Windows build of openssl may ship without one it can find.
    let config = dir.path().join("openssl.cnf");
    std::fs::write(
        &config,
        "[req]\ndistinguished_name = dn\nprompt = no\n[dn]\nCN = localhost\n",
    )
    .unwrap();
    let output = std::process::Command::new("openssl")
        .arg("req")
        .arg("-config")
        .arg(&config)
        .args([
            "-x509",
            "-newkey",
            "ec",
            "-pkeyopt",
            "ec_paramgen_curve:P-256",
            "-nodes",
            "-days",
            "1",
        ])
        .args([
            "-subj",
            "/CN=localhost",
            "-addext",
            "subjectAltName=DNS:localhost,IP:127.0.0.1",
        ])
        .args(["-addext", "basicConstraints=critical,CA:FALSE", "-keyout"])
        .arg(&key)
        .arg("-out")
        .arg(&cert)
        .output()
        .expect("openssl, which the family image carries, makes the test certificate");
    assert!(
        output.status.success(),
        "openssl req failed: {}: {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    TestPair {
        _dir: dir,
        cert,
        key,
    }
}
