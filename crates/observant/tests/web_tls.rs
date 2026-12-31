//! The page over HTTPS (TP-W8.10): a client that trusts the test certificate gets `/healthz`, a plain-http request to
//! the TLS port gets no page, and the acceptor refuses an empty chain or a mismatched key.

use std::sync::Arc;

use kataglyphis_observant::static_files::GzipCache;
use kataglyphis_observant::status::Status;
use kataglyphis_observant::web::{serve, Site};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::rustls::pki_types::pem::PemObject as _;
use tokio_rustls::rustls::pki_types::{CertificateDer, ServerName};
use tokio_rustls::rustls::{crypto::aws_lc_rs, ClientConfig, RootCertStore};

#[path = "common_tls/mod.rs"]
mod common_tls;

async fn start_tls(pair: &common_tls::TestPair) -> std::net::SocketAddr {
    let site = Site {
        web_root: None,
        signalling: ("127.0.0.1".into(), 9),
        status: Arc::new(Status::new("Cam", false, 4, 4)),
        gzip: GzipCache::default(),
        allowed_hosts: Vec::new(),
        max_viewers: 1,
        peers: Vec::new(),
        read_origins: Vec::new(),
        assistant: None,
        devices: || &[],
    };
    let tls = kataglyphis_observant::tls::acceptor(&pair.cert, &pair.key).unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(serve(listener, Arc::new(site), Some(tls)));
    addr
}

#[tokio::test]
async fn a_client_trusting_the_certificate_gets_healthz_over_https() {
    let pair = common_tls::test_pair();
    let addr = start_tls(&pair).await;
    let mut roots = RootCertStore::empty();
    roots
        .add(CertificateDer::from_pem_file(&pair.cert).unwrap())
        .unwrap();
    let config = ClientConfig::builder_with_provider(Arc::new(aws_lc_rs::default_provider()))
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_root_certificates(roots)
        .with_no_client_auth();
    let connector = tokio_rustls::TlsConnector::from(Arc::new(config));
    let tcp = TcpStream::connect(addr).await.unwrap();
    let mut stream = connector
        .connect(ServerName::try_from("localhost").unwrap(), tcp)
        .await
        .unwrap();
    stream
        .write_all(b"GET /healthz HTTP/1.1\r\nhost: localhost\r\nconnection: close\r\n\r\n")
        .await
        .unwrap();
    let mut response = Vec::new();
    // rustls reports a peer that closes without close_notify as an error after the bytes; the bytes are what count.
    let _ = stream.read_to_end(&mut response).await;
    let reply = String::from_utf8_lossy(&response);
    assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
}

#[tokio::test]
async fn plain_http_to_the_tls_port_gets_no_page() {
    let pair = common_tls::test_pair();
    let addr = start_tls(&pair).await;
    let mut tcp = TcpStream::connect(addr).await.unwrap();
    tcp.write_all(b"GET /healthz HTTP/1.1\r\nhost: localhost\r\nconnection: close\r\n\r\n")
        .await
        .unwrap();
    let mut response = Vec::new();
    let _ = tcp.read_to_end(&mut response).await;
    assert!(!String::from_utf8_lossy(&response).contains("HTTP/1.1 200"));
}

#[test]
fn a_matching_pair_builds_and_a_mismatch_or_empty_file_is_refused() {
    use kataglyphis_observant::tls::acceptor;
    let pair = common_tls::test_pair();
    assert!(acceptor(&pair.cert, &pair.key).is_ok());
    let empty = tempfile::NamedTempFile::new().unwrap();
    let refused = acceptor(empty.path(), &pair.key)
        .err()
        .expect("an empty chain was taken");
    assert!(
        format!("{refused:#}").contains("holds no certificate"),
        "{refused:#}"
    );
    let refused = acceptor(&pair.cert, &pair.cert)
        .err()
        .expect("a certificate was taken as the key");
    assert!(format!("{refused:#}").contains("web key"), "{refused:#}");
}
