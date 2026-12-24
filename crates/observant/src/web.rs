//! The built-in web server: the Flutter web build, `/healthz`, and `/webrtc-ws` forwarded to the
//! signalling server, so one origin serves the page and its WebSocket and no nginx is needed.

use std::convert::Infallible;
use std::net::IpAddr;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context as TaskContext, Poll};
use std::time::Duration;

use anyhow::{bail, Context as _};
use bytes::Bytes;
use http_body_util::combinators::UnsyncBoxBody;
use http_body_util::{BodyExt as _, Full, Limited};
use hyper::body::{Frame, Incoming};
use hyper::header::{self, HeaderMap, HeaderValue};
use hyper::{Method, Request, Response, StatusCode};
use hyper_util::rt::{TokioIo, TokioTimer};
use kataglyphis_inference::person_detection::DeviceProbe;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
use tokio::net::{TcpListener, TcpStream};

use crate::ask::{self, Assistant};
use crate::static_files::{static_file, GzipCache};
use crate::status::{Settings, Status, Viewer};

/// What the web client's host-relative `signalingServerUrl` resolves to.
pub const SIGNALLING_PATH: &str = "/webrtc-ws";

/// What the ObservANT runs and what it saw, as JSON.
pub const HEALTHZ_PATH: &str = "/healthz";

/// The latest annotated frame as a JPEG.
pub const SNAPSHOT_PATH: &str = "/snapshot.jpg";

/// The frame the last cat arrival was confirmed on, as a JPEG.
pub const ARRIVAL_PATH: &str = "/arrival.jpg";
/// The last arrival as an H.264 clip, from a few seconds before it.
pub const CLIP_PATH: &str = "/arrival.mp4";
/// `GET` the settings the page can change; `POST` any of them as JSON, e.g. `{"rotate": 90}`.
pub const SETTINGS_PATH: &str = "/settings";

/// The devices the model can run on, probed with one kernel each, once and only when asked: seconds with a GPU stack.
pub const DEVICES_PATH: &str = "/devices";

/// The visits of the last 30 days, for the page's statistics; kept out of `/healthz`, which is polled.
pub const VISITS_PATH: &str = "/visits";

/// How long the signalling server may take to answer the WebSocket handshake.
const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);

/// Connections served at once; a flood beyond it is closed at once instead of using up the process's files.
const MAX_CONNECTIONS: usize = 128;

/// A client must send its request head within this, so idle or trickling sockets cannot hold a slot.
const HEADER_READ_TIMEOUT: Duration = Duration::from_secs(10);

/// And its body within this: the head's limit ends with the head.
const BODY_READ_TIMEOUT: Duration = Duration::from_secs(if cfg!(test) { 1 } else { 10 });

/// Every reply's body: most are whole, `/ask`'s stream is fed from a channel.
pub(crate) type Body = UnsyncBoxBody<Bytes, Infallible>;

/// A whole body.
pub(crate) fn full(bytes: impl Into<Bytes>) -> Body {
    Full::new(bytes.into()).boxed_unsync()
}

/// A body sent chunk by chunk as a channel delivers it; hyper drops it when the client leaves, which closes the channel.
pub(crate) struct ChannelBody(pub(crate) tokio::sync::mpsc::Receiver<Bytes>);

impl hyper::body::Body for ChannelBody {
    type Data = Bytes;
    type Error = Infallible;

    fn poll_frame(
        mut self: Pin<&mut Self>,
        cx: &mut TaskContext<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Infallible>>> {
        self.0
            .poll_recv(cx)
            .map(|chunk| chunk.map(|bytes| Ok(Frame::data(bytes))))
    }
}

/// A request body of at most `limit` bytes, read within [`BODY_READ_TIMEOUT`]; else the refusal to answer with.
pub(crate) async fn read_limited(
    body: Incoming,
    limit: usize,
) -> Result<Bytes, Box<Response<Body>>> {
    match tokio::time::timeout(BODY_READ_TIMEOUT, Limited::new(body, limit).collect()).await {
        Ok(Ok(body)) => Ok(body.to_bytes()),
        Ok(Err(_)) => Err(Box::new(plain(
            StatusCode::BAD_REQUEST,
            "body too large or unreadable",
        ))),
        Err(_) => Err(Box::new(plain(
            StatusCode::REQUEST_TIMEOUT,
            "the body took too long",
        ))),
    }
}

pub struct Site {
    pub web_root: Option<PathBuf>,
    /// Where `/webrtc-ws` goes: the signalling server's host and port.
    pub signalling: (String, u16),
    pub status: Arc<Status>,
    pub gzip: GzipCache,
    /// Host names besides IPs and local names that may open the stream and change settings.
    pub allowed_hosts: Vec<String>,
    /// Browser tabs on the stream at once; 0 means no limit.
    pub max_viewers: usize,
    /// The other ObservANT cameras' origins, whose pages may read this one's status and pictures.
    pub peers: Vec<String>,
    /// Origins that may read status, visits and pictures, but are no cameras.
    pub read_origins: Vec<String>,
    /// The language model behind `/ask` and `/summary`; `None` leaves their POSTs answering 503.
    pub assistant: Option<Arc<Assistant>>,
    /// The probe behind `/devices`; it runs off the async threads and keeps its answer.
    pub devices: fn() -> &'static [DeviceProbe],
}

/// `origin` when it is one of `peers`: a page another ObservANT serves, for the overview.
fn peer_origin<'a>(origin: Option<&'a HeaderValue>, peers: &[String]) -> Option<&'a HeaderValue> {
    let text = origin?.to_str().ok()?;
    peers
        .iter()
        .any(|peer| peer.trim_end_matches('/').eq_ignore_ascii_case(text))
        .then_some(origin?)
}

/// Names that only resolve inside a home network; a browser that reached the ObservANT under a public
/// name was sent there by DNS rebinding.
const LOCAL_SUFFIXES: [&str; 6] = [
    ".local",
    ".lan",
    ".home",
    ".internal",
    ".home.arpa",
    ".fritz.box",
];

/// `Ok` when the request names this ObservANT by a local name; every request is checked, since a page
/// that DNS rebinding pointed here would otherwise read the pictures as its own.
pub(crate) fn own_host(headers: &HeaderMap, allowed_hosts: &[String]) -> Result<(), &'static str> {
    let Some(host) = headers.get(header::HOST).and_then(|v| v.to_str().ok()) else {
        return Ok(());
    };
    let name = host_name(host);
    let local = name.parse::<IpAddr>().is_ok()
        || !name.contains('.')
        || LOCAL_SUFFIXES.iter().any(|suffix| name.ends_with(suffix))
        || allowed_hosts.iter().any(|a| a.eq_ignore_ascii_case(&name));
    if local {
        return Ok(());
    }
    Err("this host name is not the ObservANT's own; add it to allowed_hosts")
}

/// `Ok` when a request that acts, the signalling socket or a settings change, comes from this cat
/// cam's own page; a tool such as curl sends no `Origin` and passes.
pub(crate) fn own_page(headers: &HeaderMap, allowed_hosts: &[String]) -> Result<(), &'static str> {
    own_host(headers, allowed_hosts)?;
    let host = headers.get(header::HOST).and_then(|v| v.to_str().ok());
    if let Some(origin) = headers.get(header::ORIGIN) {
        let origin = origin.to_str().unwrap_or_default();
        let authority = origin.split_once("://").map_or("", |(_, rest)| rest);
        if host.is_none_or(|host| !authority.eq_ignore_ascii_case(host)) {
            return Err("cross-site request refused");
        }
    }
    Ok(())
}

/// `host` without its port, lowercase; `[::1]:8080` is `::1`.
fn host_name(host: &str) -> String {
    let name = match host.strip_prefix('[') {
        Some(rest) => rest.split(']').next().unwrap_or_default(),
        None => host.rsplit_once(':').map_or(host, |(name, _)| name),
    };
    name.to_ascii_lowercase()
}

/// Serves connections until the runtime shuts down.
/// A browser that vanished without closing, a laptop asleep or a Wi-Fi gone, is noticed within
/// about 2.5 minutes, so its viewer place and its signalling socket free.
fn keep_alive(stream: &TcpStream) {
    let probes = socket2::TcpKeepalive::new()
        .with_time(Duration::from_secs(60))
        .with_interval(Duration::from_secs(10));
    if let Err(err) = socket2::SockRef::from(stream).set_tcp_keepalive(&probes) {
        log::debug!("keepalive: {err}");
    }
}

pub async fn serve(listener: TcpListener, site: Arc<Site>, tls: Option<tokio_rustls::TlsAcceptor>) {
    let slots = Arc::new(tokio::sync::Semaphore::new(MAX_CONNECTIONS));
    let mut last_refusal: Option<std::time::Instant> = None;
    loop {
        let (stream, peer) = match listener.accept().await {
            Ok(connection) => connection,
            Err(err) => {
                log::warn!("web server accept failed: {err}");
                tokio::time::sleep(Duration::from_millis(200)).await;
                continue;
            }
        };
        let Ok(slot) = slots.clone().try_acquire_owned() else {
            // Once a minute at most: a flood would otherwise write a line per connection.
            if last_refusal.is_none_or(|at| at.elapsed() >= Duration::from_secs(60)) {
                log::warn!(
                    "{MAX_CONNECTIONS} connections open already; closing new ones, as {peer}'s"
                );
                last_refusal = Some(std::time::Instant::now());
            }
            drop(stream);
            continue;
        };
        keep_alive(&stream);
        let site = site.clone();
        let tls = tls.clone();
        tokio::spawn(async move {
            let _slot = slot;
            let Some(tls) = tls else {
                return serve_one(stream, peer, site).await;
            };
            // The handshake has the header's deadline, so a silent client frees its place as a slow one does.
            match tokio::time::timeout(HEADER_READ_TIMEOUT, tls.accept(stream)).await {
                Ok(Ok(stream)) => serve_one(stream, peer, site).await,
                Ok(Err(err)) => log::debug!("TLS from {peer}: {err}"),
                Err(_) => log::debug!("TLS from {peer}: no handshake in time"),
            }
        });
    }
}

/// One connection, plain or TLS, until it closes.
async fn serve_one<S>(stream: S, peer: std::net::SocketAddr, site: Arc<Site>)
where
    S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Unpin + Send + 'static,
{
    let service = hyper::service::service_fn(move |req| handle(req, site.clone()));
    let connection = hyper::server::conn::http1::Builder::new()
        .timer(TokioTimer::new())
        .header_read_timeout(HEADER_READ_TIMEOUT)
        .serve_connection(TokioIo::new(stream), service)
        .with_upgrades();
    if let Err(err) = connection.await {
        log::debug!("connection from {peer}: {err}");
    }
}

/// A POST here changes something or spends the board's CPU, so only the page itself may send it.
fn acting_post(path: &str) -> bool {
    [
        SETTINGS_PATH,
        ask::ASK_PATH,
        ask::ASK_APPROVE_PATH,
        ask::SUMMARY_PATH,
    ]
    .contains(&path)
}

async fn handle(req: Request<Incoming>, site: Arc<Site>) -> Result<Response<Body>, Infallible> {
    let path = req.uri().path().to_owned();
    let origin = req.headers().get(header::ORIGIN).cloned();
    let reads = [
        HEALTHZ_PATH,
        VISITS_PATH,
        SNAPSHOT_PATH,
        ARRIVAL_PATH,
        CLIP_PATH,
    ]
    .contains(&path.as_str());
    let acts = path == SIGNALLING_PATH || (req.method() == Method::POST && acting_post(&path));
    let refused = if acts {
        own_page(req.headers(), &site.allowed_hosts).err()
    } else {
        own_host(req.headers(), &site.allowed_hosts).err()
    };
    let mut response = if let Some(why) = refused {
        log::warn!("{path}: {why}");
        plain(StatusCode::FORBIDDEN, why)
    } else if path == SIGNALLING_PATH {
        signalling(req, &site).await
    } else if path == SETTINGS_PATH {
        settings(req, &site.status).await
    } else if path == ask::ASK_PATH {
        ask::ask(req, site.assistant.clone(), site.status.clone()).await
    } else if path == ask::ASK_APPROVE_PATH {
        ask::approve(req, site.assistant.clone()).await
    } else if path == ask::SUMMARY_PATH {
        ask::summary(req, site.assistant.clone(), site.status.clone()).await
    } else if req.method() != Method::GET && req.method() != Method::HEAD {
        plain(StatusCode::METHOD_NOT_ALLOWED, "GET or HEAD only")
    } else if path == HEALTHZ_PATH {
        json_response(site.status.to_json())
    } else if path == VISITS_PATH {
        json_response(site.status.visits_json())
    } else if path == DEVICES_PATH {
        devices(site.devices).await
    } else if path == SNAPSHOT_PATH {
        snapshot(site.status.clone()).await
    } else if path == ARRIVAL_PATH {
        arrival(&req, &site.status)
    } else if path == CLIP_PATH {
        clip(&req, &site.status)
    } else {
        static_file(&req, site.web_root.as_deref(), &site.gzip).await
    };
    add_page_headers(
        response.headers_mut(),
        origin.as_ref(),
        &[&site.peers, &site.read_origins],
        reads,
    );
    Ok(response)
}

/// The signalling socket, once a viewer place is free.
async fn signalling(req: Request<Incoming>, site: &Site) -> Response<Body> {
    match site.status.viewer(site.max_viewers) {
        None => {
            log::warn!(
                "{SIGNALLING_PATH}: {} viewers already, refused one",
                site.max_viewers
            );
            plain(
                StatusCode::SERVICE_UNAVAILABLE,
                "too many viewers: close another tab, or raise max_viewers",
            )
        }
        Some(viewer) => match forward_upgrade(req, &site.signalling, viewer).await {
            Ok(response) => response,
            Err(err) => {
                log::warn!("{SIGNALLING_PATH}: {err:#}");
                plain(StatusCode::BAD_GATEWAY, "signalling server unreachable")
            }
        },
    }
}

fn json_response(json: String) -> Response<Body> {
    let mut response = Response::new(full(json));
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    response
}

/// ?t= names the arrival, so a notification's picture is never a later, false visit's.
fn arrival(req: &Request<Incoming>, status: &Status) -> Response<Body> {
    let at = query_u64(req.uri().query(), "t");
    match (status.arrival_jpeg(at), at) {
        (Some(jpeg), _) => jpeg_response(jpeg),
        (None, None) => plain(StatusCode::NOT_FOUND, "no cat has arrived yet"),
        (None, Some(_)) => plain(
            StatusCode::NOT_FOUND,
            "that arrival's picture is no longer kept",
        ),
    }
}

/// ?t= names the arrival, so a link in an older notification never plays a newer visit.
fn clip(req: &Request<Incoming>, status: &Status) -> Response<Body> {
    let at = query_u64(req.uri().query(), "t");
    match (status.clip_mp4(at), at) {
        (Some(mp4), _) => mp4_response(req.headers(), mp4),
        (None, None) => plain(StatusCode::NOT_FOUND, "no arrival clip yet"),
        (None, Some(_)) => plain(
            StatusCode::NOT_FOUND,
            "that arrival's clip is no longer kept",
        ),
    }
}

/// The headers every response carries, and the CORS pair a read from a listed origin gets.
fn add_page_headers(
    headers: &mut HeaderMap,
    origin: Option<&HeaderValue>,
    readers: &[&[String]],
    reads: bool,
) {
    let listed = readers.iter().find_map(|list| peer_origin(origin, list));
    if let Some(peer) = listed.filter(|_| reads) {
        // Another ObservANT's page reads this one for its overview; under COEP its pictures need CORP too.
        headers.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, peer.clone());
        headers.insert(
            header::HeaderName::from_static("cross-origin-resource-policy"),
            HeaderValue::from_static("cross-origin"),
        );
    }
    if reads {
        headers.append(header::VARY, HeaderValue::from_static("origin"));
    }
    // Isolation lets Firefox and Safari load the Rust core's shared-memory wasm; the stream needs neither.
    headers.insert(
        "cross-origin-opener-policy",
        HeaderValue::from_static("same-origin"),
    );
    headers.insert(
        "cross-origin-embedder-policy",
        HeaderValue::from_static("require-corp"),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
}

/// The settings page's endpoint. A change is JSON only: another site's form cannot send it, and a
/// script needs a CORS preflight this server never grants.
async fn settings(req: Request<Incoming>, status: &Status) -> Response<Body> {
    if req.method() == Method::POST {
        let json = req
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.starts_with("application/json"));
        if !json {
            return plain(StatusCode::UNSUPPORTED_MEDIA_TYPE, "application/json only");
        }
        let body = match read_limited(req.into_body(), 1024).await {
            Ok(body) => body,
            Err(refusal) => return *refusal,
        };
        let applied = serde_json::from_slice::<Settings>(&body)
            .map_err(anyhow::Error::from)
            .and_then(|update| status.apply(update));
        if let Err(err) = applied {
            log::warn!("{SETTINGS_PATH}: {err:#}");
            let mut response = Response::new(full(Bytes::from(format!("{err:#}"))));
            *response.status_mut() = StatusCode::BAD_REQUEST;
            return response;
        }
    } else if req.method() != Method::GET && req.method() != Method::HEAD {
        return plain(StatusCode::METHOD_NOT_ALLOWED, "GET or POST only");
    }
    let mut response = Response::new(full(Bytes::from(status.settings_json())));
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    response
}

pub(crate) fn plain(status: StatusCode, text: &'static str) -> Response<Body> {
    let mut response = Response::new(full(Bytes::from_static(text.as_bytes())));
    *response.status_mut() = status;
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/plain; charset=utf-8"),
    );
    response
}

/// Off the runtime's two workers, as the probe loads each device's driver.
async fn devices(probe: fn() -> &'static [DeviceProbe]) -> Response<Body> {
    match tokio::task::spawn_blocking(move || crate::device::devices_json(probe())).await {
        Ok(json) => json_response(json),
        Err(_) => plain(StatusCode::INTERNAL_SERVER_ERROR, "the device probe failed"),
    }
}

async fn snapshot(status: Arc<Status>) -> Response<Body> {
    // Off the runtime's two workers, so a snapshot cannot stall a signalling connection.
    let jpeg = match tokio::task::spawn_blocking(move || status.snapshot_jpeg()).await {
        Ok(Ok(Some(jpeg))) => jpeg,
        Ok(Ok(None)) => return plain(StatusCode::SERVICE_UNAVAILABLE, "no frame yet"),
        Ok(Err(err)) => {
            log::warn!("{SNAPSHOT_PATH}: {err:#}");
            return plain(StatusCode::INTERNAL_SERVER_ERROR, "snapshot failed");
        }
        Err(_) => return plain(StatusCode::INTERNAL_SERVER_ERROR, "snapshot failed"),
    };
    jpeg_response(jpeg)
}

/// The clip, whole or the byte range asked for: Safari plays a `<video>` only from a server that answers ranges.
fn mp4_response(headers: &HeaderMap, mp4: Bytes) -> Response<Body> {
    let len = mp4.len() as u64;
    let range = headers
        .get(header::RANGE)
        .and_then(|v| v.to_str().ok())
        .map(|v| byte_range(v, len));
    let mut response = match range {
        None | Some(Range::Ignored) => Response::new(full(mp4)),
        Some(Range::Satisfiable(start, end)) => {
            let mut partial = Response::new(full(mp4.slice(start as usize..=end as usize)));
            *partial.status_mut() = StatusCode::PARTIAL_CONTENT;
            if let Ok(value) = HeaderValue::from_str(&format!("bytes {start}-{end}/{len}")) {
                partial.headers_mut().insert(header::CONTENT_RANGE, value);
            }
            partial
        }
        Some(Range::Unsatisfiable) => {
            let mut refused = Response::new(full(Bytes::new()));
            *refused.status_mut() = StatusCode::RANGE_NOT_SATISFIABLE;
            if let Ok(value) = HeaderValue::from_str(&format!("bytes */{len}")) {
                refused.headers_mut().insert(header::CONTENT_RANGE, value);
            }
            refused
        }
    };
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("video/mp4"));
    headers.insert(header::ACCEPT_RANGES, HeaderValue::from_static("bytes"));
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// The number `key=` carries in a query string, if any.
fn query_u64(query: Option<&str>, key: &str) -> Option<u64> {
    query?
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find(|(k, _)| *k == key)
        .and_then(|(_, v)| v.parse().ok())
}

#[derive(Debug, PartialEq)]
enum Range {
    /// The whole file goes out: not a single `bytes=` range this server serves.
    Ignored,
    /// Inclusive first and last byte.
    Satisfiable(u64, u64),
    Unsatisfiable,
}

/// One `bytes=a-b`, `bytes=a-` or `bytes=-n` range against `len` bytes; several ranges get the whole file.
fn byte_range(value: &str, len: u64) -> Range {
    let Some(spec) = value.trim().strip_prefix("bytes=") else {
        return Range::Ignored;
    };
    if spec.contains(',') {
        return Range::Ignored;
    }
    let Some((first, last)) = spec.split_once('-') else {
        return Range::Ignored;
    };
    let (first, last) = (first.trim(), last.trim());
    let parsed = match (first.is_empty(), last.is_empty()) {
        (true, true) => return Range::Ignored,
        (true, false) => match last.parse::<u64>() {
            Ok(0) => return Range::Unsatisfiable,
            Ok(n) => Some((len.saturating_sub(n), len.saturating_sub(1))),
            Err(_) => None,
        },
        (false, _) => match (
            first.parse::<u64>(),
            if last.is_empty() {
                Ok(u64::MAX)
            } else {
                last.parse::<u64>()
            },
        ) {
            (Ok(a), Ok(b)) if a <= b => Some((a, b.min(len.saturating_sub(1)))),
            _ => None,
        },
    };
    match parsed {
        None => Range::Ignored,
        Some((a, _)) if len == 0 || a >= len => Range::Unsatisfiable,
        Some((a, b)) => Range::Satisfiable(a, b),
    }
}

fn jpeg_response(jpeg: impl Into<Bytes>) -> Response<Body> {
    let mut response = Response::new(full(jpeg.into()));
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static("image/jpeg"));
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// Forwards a WebSocket upgrade byte for byte: the signalling server does the handshake itself.
async fn forward_upgrade(
    req: Request<Incoming>,
    (host, port): &(String, u16),
    viewer: Viewer,
) -> anyhow::Result<Response<Body>> {
    let mut upstream = TcpStream::connect((host.as_str(), *port))
        .await
        .with_context(|| format!("connect to {host}:{port}"))?;
    let target = req
        .uri()
        .path_and_query()
        .map_or(SIGNALLING_PATH, |pq| pq.as_str());
    let mut head = format!(
        "{} {target} HTTP/1.1\r\nhost: {host}:{port}\r\n",
        req.method()
    );
    for (name, value) in req.headers() {
        if name == header::HOST {
            continue;
        }
        if let Ok(value) = value.to_str() {
            head.push_str(name.as_str());
            head.push_str(": ");
            head.push_str(value);
            head.push_str("\r\n");
        }
    }
    head.push_str("\r\n");
    upstream.write_all(head.as_bytes()).await?;

    let (status, headers, leftover) =
        tokio::time::timeout(HANDSHAKE_TIMEOUT, read_response_head(&mut upstream))
            .await
            .context("signalling handshake timed out")??;
    let mut builder = Response::builder().status(status);
    for (name, value) in &headers {
        let hop = name.eq_ignore_ascii_case("content-length")
            || name.eq_ignore_ascii_case("transfer-encoding");
        if status != StatusCode::SWITCHING_PROTOCOLS && hop {
            continue;
        }
        builder = builder.header(name.as_str(), value.as_slice());
    }
    if status != StatusCode::SWITCHING_PROTOCOLS {
        return Ok(builder.body(full(Bytes::from(leftover)))?);
    }
    tokio::spawn(async move {
        // Held while the tab stays connected.
        let _viewer = viewer;
        match hyper::upgrade::on(req).await {
            Ok(upgraded) => {
                let mut client = TokioIo::new(upgraded);
                if !leftover.is_empty() && client.write_all(&leftover).await.is_err() {
                    return;
                }
                if let Err(err) = tokio::io::copy_bidirectional(&mut client, &mut upstream).await {
                    log::debug!("{SIGNALLING_PATH} closed: {err}");
                }
            }
            Err(err) => log::warn!("{SIGNALLING_PATH} upgrade failed: {err}"),
        }
    });
    Ok(builder.body(full(Bytes::new()))?)
}

/// The status, headers and any bytes past the head of the upstream's response.
async fn read_response_head(
    stream: &mut TcpStream,
) -> anyhow::Result<(StatusCode, Vec<(String, Vec<u8>)>, Vec<u8>)> {
    let mut buf = Vec::with_capacity(1024);
    let mut chunk = [0u8; 1024];
    loop {
        let n = stream.read(&mut chunk).await?;
        if n == 0 {
            bail!("signalling server closed the connection during the handshake");
        }
        buf.extend_from_slice(&chunk[..n]);
        let mut headers = [httparse::EMPTY_HEADER; 32];
        let mut response = httparse::Response::new(&mut headers);
        if let httparse::Status::Complete(len) = response.parse(&buf)? {
            let status = StatusCode::from_u16(response.code.unwrap_or(502))?;
            let headers = response
                .headers
                .iter()
                .map(|h| (h.name.to_owned(), h.value.to_vec()))
                .collect();
            return Ok((status, headers, buf[len..].to_vec()));
        }
        if buf.len() > 16 * 1024 {
            bail!("signalling response head larger than 16 KiB");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::SystemTime;

    #[test]
    fn only_a_listed_peer_gets_its_origin_echoed() {
        let peers = vec!["http://192.168.1.20:8080/".to_owned()];
        let origin = |v: &str| HeaderValue::from_str(v).unwrap();
        let listed = origin("HTTP://192.168.1.20:8080");
        assert_eq!(peer_origin(Some(&listed), &peers), Some(&listed));
        assert_eq!(
            peer_origin(Some(&origin("http://192.168.1.21:8080")), &peers),
            None
        );
        assert_eq!(
            peer_origin(Some(&origin("http://192.168.1.20:8081")), &peers),
            None
        );
        assert_eq!(peer_origin(None, &peers), None);
        assert_eq!(peer_origin(Some(&listed), &[]), None);
    }

    #[test]
    fn the_arrival_time_comes_from_the_query_and_nothing_else() {
        assert_eq!(query_u64(Some("t=1791763273"), "t"), Some(1_791_763_273));
        assert_eq!(query_u64(Some("visit=3&t=42"), "t"), Some(42));
        assert_eq!(query_u64(Some("visit=3"), "t"), None);
        assert_eq!(query_u64(Some("t=soon"), "t"), None);
        assert_eq!(query_u64(Some("at=5"), "t"), None);
        assert_eq!(query_u64(None, "t"), None);
    }

    #[test]
    fn a_byte_range_is_served_as_asked_and_clamped_to_the_clip() {
        assert_eq!(byte_range("bytes=0-1", 100), Range::Satisfiable(0, 1));
        assert_eq!(byte_range("bytes=0-", 100), Range::Satisfiable(0, 99));
        assert_eq!(byte_range("bytes=90-500", 100), Range::Satisfiable(90, 99));
        assert_eq!(byte_range("bytes=-10", 100), Range::Satisfiable(90, 99));
        assert_eq!(byte_range("bytes=-500", 100), Range::Satisfiable(0, 99));
    }

    #[test]
    fn a_range_past_the_end_is_refused_and_anything_else_gets_the_whole_clip() {
        assert_eq!(byte_range("bytes=100-", 100), Range::Unsatisfiable);
        assert_eq!(byte_range("bytes=-0", 100), Range::Unsatisfiable);
        assert_eq!(byte_range("bytes=0-1,5-6", 100), Range::Ignored);
        assert_eq!(byte_range("bytes=5-2", 100), Range::Ignored);
        assert_eq!(byte_range("items=0-1", 100), Range::Ignored);
        assert_eq!(byte_range("bytes=x-1", 100), Range::Ignored);
        assert_eq!(byte_range("bytes=5", 100), Range::Ignored);
        assert_eq!(byte_range("bytes=-", 100), Range::Ignored);
        assert_eq!(byte_range("bytes=-x", 100), Range::Ignored);
    }

    #[test]
    fn the_clip_answers_a_range_with_206_and_says_it_takes_ranges() {
        let mp4 = Bytes::from_static(b"0123456789");
        let mut headers = HeaderMap::new();
        let whole = mp4_response(&headers, mp4.clone());
        assert_eq!(whole.status(), StatusCode::OK);
        assert_eq!(whole.headers()[header::ACCEPT_RANGES], "bytes");
        assert_eq!(whole.headers()[header::CONTENT_TYPE], "video/mp4");
        headers.insert(header::RANGE, HeaderValue::from_static("bytes=2-4"));
        let part = mp4_response(&headers, mp4.clone());
        assert_eq!(part.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(part.headers()[header::CONTENT_RANGE], "bytes 2-4/10");
        headers.insert(header::RANGE, HeaderValue::from_static("bytes=10-"));
        let refused = mp4_response(&headers, mp4);
        assert_eq!(refused.status(), StatusCode::RANGE_NOT_SATISFIABLE);
        assert_eq!(refused.headers()[header::CONTENT_RANGE], "bytes */10");
    }

    /// One raw HTTP/1.1 exchange; returns the whole response as text.
    async fn get(addr: std::net::SocketAddr, path: &str, extra: &str) -> String {
        let mut stream = TcpStream::connect(addr).await.unwrap();
        let request =
            format!("GET {path} HTTP/1.1\r\nhost: cat.local\r\nconnection: close\r\n{extra}\r\n");
        stream.write_all(request.as_bytes()).await.unwrap();
        let mut response = Vec::new();
        stream.read_to_end(&mut response).await.unwrap();
        String::from_utf8_lossy(&response).into_owned()
    }

    /// [`get`] under another `host`, as a page that DNS rebinding pointed here asks.
    async fn get_as(addr: std::net::SocketAddr, path: &str, host: &str) -> String {
        let mut stream = TcpStream::connect(addr).await.unwrap();
        let request = format!("GET {path} HTTP/1.1\r\nhost: {host}\r\nconnection: close\r\n\r\n");
        stream.write_all(request.as_bytes()).await.unwrap();
        let mut response = Vec::new();
        stream.read_to_end(&mut response).await.unwrap();
        String::from_utf8_lossy(&response).into_owned()
    }

    static PROBES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    /// A desktop with a broken second card; it notes the thread it is probed on.
    fn two_devices() -> &'static [DeviceProbe] {
        use kataglyphis_inference::person_detection::DeviceKind;
        static PROBED: std::sync::OnceLock<Vec<DeviceProbe>> = std::sync::OnceLock::new();
        PROBES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        PROBED.get_or_init(|| {
            let device =
                |name: &str, kind, adapter: Option<&str>, error: Option<&str>| DeviceProbe {
                    name: name.into(),
                    kind,
                    adapter: adapter.map(str::to_owned),
                    error: error.map(str::to_owned),
                };
            vec![
                device("cpu", DeviceKind::Cpu, None, None),
                device("directml", DeviceKind::Gpu, Some("Fake GPU 1"), None),
                device(
                    "directml:1",
                    DeviceKind::Gpu,
                    Some("Fake GPU 2"),
                    Some("no driver"),
                ),
            ]
        })
    }

    async fn start(web_root: Option<PathBuf>, signalling_port: u16) -> std::net::SocketAddr {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let site = Arc::new(Site {
            web_root,
            signalling: ("127.0.0.1".into(), signalling_port),
            status: Arc::new(Status::new("Test Cam", false, 16, 8)),
            gzip: GzipCache::default(),
            allowed_hosts: Vec::new(),
            max_viewers: 0,
            peers: Vec::new(),
            read_origins: Vec::new(),
            assistant: None,
            devices: two_devices,
        });
        tokio::spawn(serve(listener, site, None));
        addr
    }

    fn web_build() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("index.html"), "<html>ObservANT</html>").unwrap();
        std::fs::write(dir.path().join("main.dart.wasm"), b"\0asm").unwrap();
        std::fs::create_dir(dir.path().join("pkg")).unwrap();
        std::fs::write(dir.path().join("pkg").join("oxidant.js"), "export {}").unwrap();
        dir
    }

    #[tokio::test]
    async fn serves_the_build_with_isolation_headers_and_the_right_types() {
        let build = web_build();
        let addr = start(Some(build.path().to_path_buf()), 9).await;

        let index = get(addr, "/", "").await;
        assert!(index.starts_with("HTTP/1.1 200"), "{index}");
        assert!(index.contains("cross-origin-opener-policy: same-origin"));
        assert!(index.contains("cross-origin-embedder-policy: require-corp"));
        assert!(index.contains("content-type: text/html"));
        assert!(index.ends_with("<html>ObservANT</html>"));

        let wasm = get(addr, "/main.dart.wasm", "").await;
        assert!(wasm.contains("content-type: application/wasm"), "{wasm}");
        let module = get(addr, "/pkg/oxidant.js", "").await;
        assert!(module.contains("content-type: text/javascript"), "{module}");
    }

    #[tokio::test]
    async fn app_routes_fall_back_to_the_app_and_missing_assets_do_not() {
        let build = web_build();
        let addr = start(Some(build.path().to_path_buf()), 9).await;
        assert!(get(addr, "/stream", "")
            .await
            .ends_with("<html>ObservANT</html>"));
        assert!(get(addr, "/missing.js", "")
            .await
            .starts_with("HTTP/1.1 404"));
        assert!(get(addr, "/../secret", "")
            .await
            .starts_with("HTTP/1.1 400"));
    }

    /// One raw HTTP/1.1 exchange; returns the response head as text and the body as bytes.
    async fn get_raw(addr: std::net::SocketAddr, path: &str, extra: &str) -> (String, Vec<u8>) {
        let mut stream = TcpStream::connect(addr).await.unwrap();
        let request =
            format!("GET {path} HTTP/1.1\r\nhost: cat.local\r\nconnection: close\r\n{extra}\r\n");
        stream.write_all(request.as_bytes()).await.unwrap();
        let mut response = Vec::new();
        stream.read_to_end(&mut response).await.unwrap();
        let split = response.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
        let head = String::from_utf8_lossy(&response[..split]).into_owned();
        (head, response[split + 4..].to_vec())
    }

    async fn post(
        addr: std::net::SocketAddr,
        path: &str,
        content_type: &str,
        body: &str,
    ) -> String {
        let mut stream = TcpStream::connect(addr).await.unwrap();
        let request = format!(
            "POST {path} HTTP/1.1\r\nhost: cat.local\r\nconnection: close\r\ncontent-type: {content_type}\r\ncontent-length: {}\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(request.as_bytes()).await.unwrap();
        let mut response = Vec::new();
        stream.read_to_end(&mut response).await.unwrap();
        String::from_utf8_lossy(&response).into_owned()
    }

    fn body_json(response: &str) -> serde_json::Value {
        serde_json::from_str(&response[response.find("\r\n\r\n").unwrap() + 4..]).unwrap()
    }

    #[tokio::test]
    async fn the_settings_page_reads_and_changes_name_rotation_and_score() {
        let addr = start(None, 9).await;
        let before = body_json(&get(addr, "/settings", "").await);
        assert_eq!(before["rotate"], 0);
        assert_eq!(before["name"], "Test Cam");
        // Only what the post names changes.
        let reply = post(
            addr,
            "/settings",
            "application/json",
            r#"{"rotate": 270, "score": 0.5}"#,
        )
        .await;
        assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
        let after = body_json(&reply);
        assert_eq!(
            (after["rotate"].clone(), after["score"].clone()),
            (270.into(), 0.5.into())
        );
        assert_eq!(after["name"], "Test Cam");
        post(
            addr,
            "/settings",
            "application/json",
            r#"{"name": "  Futtertrog  "}"#,
        )
        .await;
        let health = body_json(&get(addr, "/healthz", "").await);
        assert_eq!(health["name"], "Futtertrog");
        assert_eq!(health["rotate"], 270);
        assert_eq!(health["score"], 0.5);
    }

    #[tokio::test]
    async fn settings_take_only_json_and_a_bad_value_changes_nothing() {
        let addr = start(None, 9).await;
        // A form post is what another site could send without a preflight.
        let form = post(
            addr,
            "/settings",
            "application/x-www-form-urlencoded",
            "rotate=90",
        )
        .await;
        assert!(form.starts_with("HTTP/1.1 415"), "{form}");
        // One bad value refuses the whole post, the good one beside it included.
        let mixed = post(
            addr,
            "/settings",
            "application/json",
            r#"{"rotate": 90, "score": 2}"#,
        )
        .await;
        assert!(
            mixed.starts_with("HTTP/1.1 400") && mixed.contains("score"),
            "{mixed}"
        );
        for bad in [
            r#"{"rotate": 45}"#,
            r#"{"name": "   "}"#,
            r#"{"colour": "red"}"#,
            "turn it",
        ] {
            let reply = post(addr, "/settings", "application/json", bad).await;
            assert!(reply.starts_with("HTTP/1.1 400"), "{bad}: {reply}");
        }
        assert!(post(addr, "/settings", "application/json", r#"{}"#)
            .await
            .starts_with("HTTP/1.1 200"));
        let now = body_json(&get(addr, "/settings", "").await);
        assert_eq!(
            (now["rotate"].clone(), now["name"].clone()),
            (0.into(), "Test Cam".into())
        );
    }

    fn etag_of(head: &str) -> String {
        head.lines()
            .find_map(|l| l.strip_prefix("etag: "))
            .expect("etag header")
            .to_owned()
    }

    #[tokio::test]
    async fn big_assets_go_out_gzipped_to_a_client_that_asks_and_plain_to_one_that_does_not() {
        use std::io::Read as _;
        let build = web_build();
        let script = "let cat = 'Thundy';\n".repeat(4000);
        std::fs::write(build.path().join("main.dart.js"), &script).unwrap();
        let addr = start(Some(build.path().to_path_buf()), 9).await;

        let (head, body) = get_raw(
            addr,
            "/main.dart.js",
            "accept-encoding: gzip, deflate, br\r\n",
        )
        .await;
        assert!(head.contains("content-encoding: gzip"), "{head}");
        assert!(head.contains("vary: accept-encoding"), "{head}");
        assert!(etag_of(&head).ends_with("-gz\""), "{head}");
        assert!(body.len() < script.len() / 10, "{} bytes", body.len());
        let mut unzipped = String::new();
        flate2::read::GzDecoder::new(&body[..])
            .read_to_string(&mut unzipped)
            .unwrap();
        assert_eq!(unzipped, script);

        let (head, body) = get_raw(addr, "/main.dart.js", "").await;
        assert!(!head.contains("content-encoding"), "{head}");
        assert_eq!(body, script.as_bytes());
        let (head, _) = get_raw(addr, "/index.html", "accept-encoding: gzip\r\n").await;
        assert!(
            !head.contains("content-encoding"),
            "a 20-byte page went out gzipped: {head}"
        );
    }

    #[tokio::test]
    async fn a_packaged_gz_beside_a_file_is_sent_unless_the_file_is_newer() {
        let build = web_build();
        let script = build.path().join("main.dart.js");
        std::fs::write(&script, "1;".repeat(2000)).unwrap();
        // Not a real gzip of the file: the body proves which one went out.
        std::fs::write(build.path().join("main.dart.js.gz"), b"packaged").unwrap();
        let addr = start(Some(build.path().to_path_buf()), 9).await;
        let gzip = "accept-encoding: gzip\r\n";

        let (head, body) = get_raw(addr, "/main.dart.js", gzip).await;
        assert!(head.contains("content-encoding: gzip"), "{head}");
        assert_eq!(body, b"packaged");
        let (_, body) = get_raw(addr, "/main.dart.js", "").await;
        assert_eq!(body, "1;".repeat(2000).as_bytes());

        // A file edited after packaging is compressed here again rather than sent stale.
        let later = SystemTime::now() + Duration::from_secs(60);
        std::fs::File::options()
            .write(true)
            .open(&script)
            .unwrap()
            .set_modified(later)
            .unwrap();
        let (_, body) = get_raw(addr, "/main.dart.js", gzip).await;
        assert_ne!(body, b"packaged");
        assert!(body.starts_with(&[0x1f, 0x8b]), "not gzip: {body:?}");
    }

    #[tokio::test]
    async fn a_gzipped_file_revalidates_against_its_own_etag() {
        let build = web_build();
        std::fs::write(build.path().join("main.dart.js"), "1;".repeat(2000)).unwrap();
        let addr = start(Some(build.path().to_path_buf()), 9).await;
        let gzip = "accept-encoding: gzip\r\n";
        let gz_tag = etag_of(&get_raw(addr, "/main.dart.js", gzip).await.0);
        let plain_tag = etag_of(&get_raw(addr, "/main.dart.js", "").await.0);
        assert_ne!(gz_tag, plain_tag);
        let revalidate = |tag: &str| format!("{gzip}if-none-match: {tag}\r\n");
        let (head, body) = get_raw(addr, "/main.dart.js", &revalidate(&gz_tag)).await;
        assert!(head.starts_with("HTTP/1.1 304"), "{head}");
        assert!(body.is_empty());
        let (head, _) = get_raw(addr, "/main.dart.js", &revalidate(&plain_tag)).await;
        assert!(head.starts_with("HTTP/1.1 200"), "{head}");
    }

    #[tokio::test]
    async fn an_unchanged_file_revalidates_as_304() {
        let build = web_build();
        let addr = start(Some(build.path().to_path_buf()), 9).await;
        let first = get(addr, "/index.html", "").await;
        let etag = first
            .lines()
            .find_map(|l| l.strip_prefix("etag: "))
            .expect("etag header")
            .to_owned();
        let again = get(addr, "/index.html", &format!("if-none-match: {etag}\r\n")).await;
        assert!(again.starts_with("HTTP/1.1 304"), "{again}");
    }

    #[tokio::test]
    async fn the_snapshot_waits_for_a_frame_then_serves_a_jpeg() {
        gstreamer::init().unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let status = Arc::new(Status::new("Test Cam", false, 16, 8));
        let site = Arc::new(Site {
            web_root: None,
            signalling: ("127.0.0.1".into(), 9),
            status: status.clone(),
            gzip: GzipCache::default(),
            allowed_hosts: Vec::new(),
            max_viewers: 0,
            peers: Vec::new(),
            read_origins: Vec::new(),
            assistant: None,
            devices: two_devices,
        });
        tokio::spawn(serve(listener, site, None));
        assert!(get(addr, SNAPSHOT_PATH, "")
            .await
            .starts_with("HTTP/1.1 503"));
        status.set_frame(&gstreamer::Buffer::from_mut_slice(vec![
            90u8;
            crate::frame::size(
                16, 8
            )
        ]));
        let jpeg = get(addr, SNAPSHOT_PATH, "").await;
        assert!(jpeg.starts_with("HTTP/1.1 200"), "{jpeg}");
        assert!(jpeg.contains("content-type: image/jpeg"), "{jpeg}");
        assert!(jpeg.contains("cache-control: no-store"), "{jpeg}");
    }

    #[tokio::test]
    async fn the_arrival_is_a_404_until_a_cat_came_then_its_jpeg() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let status = Arc::new(Status::new("Test Cam", false, 16, 8));
        let site = Arc::new(Site {
            web_root: None,
            signalling: ("127.0.0.1".into(), 9),
            status: status.clone(),
            gzip: GzipCache::default(),
            allowed_hosts: Vec::new(),
            max_viewers: 0,
            peers: Vec::new(),
            read_origins: Vec::new(),
            assistant: None,
            devices: two_devices,
        });
        tokio::spawn(serve(listener, site, None));
        assert!(get(addr, ARRIVAL_PATH, "")
            .await
            .starts_with("HTTP/1.1 404"));
        status.set_arrival(vec![0xFF, 0xD8, 0xFF, 0xD9], 1000);
        status.set_arrival(vec![0xFF, 0xD8, 0x01, 0xFF, 0xD9], 2000);
        // Each arrival keeps its own picture: a later, false visit does not replace the one a notification names.
        let (_, first) = get_raw(addr, &format!("{ARRIVAL_PATH}?t=1000"), "").await;
        assert_eq!(first, [0xFF, 0xD8, 0xFF, 0xD9]);
        assert!(get(addr, &format!("{ARRIVAL_PATH}?t=5000"), "")
            .await
            .starts_with("HTTP/1.1 404"));
        status.set_arrival(vec![0xFF, 0xD8, 0xFF, 0xD9], 3000);
        let (head, body) = get_raw(addr, ARRIVAL_PATH, "").await;
        assert!(head.starts_with("HTTP/1.1 200"), "{head}");
        assert!(head.contains("content-type: image/jpeg"), "{head}");
        assert_eq!(body, [0xFF, 0xD8, 0xFF, 0xD9]);
        // The Stream page keys the picture by visit (`?visit=3`); the route must match the path alone.
        let (head, body) = get_raw(addr, &format!("{ARRIVAL_PATH}?visit=3"), "").await;
        assert!(head.starts_with("HTTP/1.1 200"), "{head}");
        assert_eq!(body, [0xFF, 0xD8, 0xFF, 0xD9]);
    }

    #[tokio::test]
    async fn healthz_reports_the_status() {
        let addr = start(None, 9).await;
        let health = get(addr, "/healthz", "").await;
        assert!(health.contains("application/json"), "{health}");
        assert!(health.contains("\"name\":\"Test Cam\""), "{health}");
    }

    #[tokio::test]
    async fn the_signalling_path_is_forwarded_as_a_raw_upgrade() {
        // A stand-in signalling server: answers 101, then echoes whatever arrives.
        let backend = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let backend_port = backend.local_addr().unwrap().port();
        tokio::spawn(async move {
            let (mut stream, _) = backend.accept().await.unwrap();
            let mut seen = Vec::new();
            let mut chunk = [0u8; 512];
            while !seen.windows(4).any(|w| w == b"\r\n\r\n") {
                let n = stream.read(&mut chunk).await.unwrap();
                seen.extend_from_slice(&chunk[..n]);
            }
            let head = String::from_utf8_lossy(&seen).to_lowercase();
            assert!(head.starts_with("get /webrtc-ws http/1.1"), "{head}");
            assert!(head.contains("upgrade: websocket"), "{head}");
            stream
                .write_all(b"HTTP/1.1 101 Switching Protocols\r\nupgrade: websocket\r\nconnection: Upgrade\r\nsec-websocket-accept: test\r\n\r\n")
                .await
                .unwrap();
            let n = stream.read(&mut chunk).await.unwrap();
            stream.write_all(&chunk[..n]).await.unwrap();
        });

        let addr = start(None, backend_port).await;
        let mut client = TcpStream::connect(addr).await.unwrap();
        client
            .write_all(b"GET /webrtc-ws HTTP/1.1\r\nhost: cat.local\r\nupgrade: websocket\r\nconnection: Upgrade\r\nsec-websocket-key: not-a-secret\r\nsec-websocket-version: 13\r\n\r\n")
            .await
            .unwrap();
        let mut head = Vec::new();
        let mut chunk = [0u8; 512];
        while !head.windows(4).any(|w| w == b"\r\n\r\n") {
            let n = client.read(&mut chunk).await.unwrap();
            head.extend_from_slice(&chunk[..n]);
        }
        let head = String::from_utf8_lossy(&head).to_lowercase();
        assert!(head.starts_with("http/1.1 101"), "{head}");
        assert!(head.contains("sec-websocket-accept: test"), "{head}");

        client.write_all(b"welcome?").await.unwrap();
        let mut echo = [0u8; 8];
        client.read_exact(&mut echo).await.unwrap();
        assert_eq!(&echo, b"welcome?");
    }

    #[tokio::test]
    async fn an_unreachable_signalling_server_is_a_502() {
        let unused = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = unused.local_addr().unwrap().port();
        drop(unused);
        let addr = start(None, port).await;
        let response = get(addr, "/webrtc-ws", "upgrade: websocket\r\n").await;
        assert!(response.starts_with("HTTP/1.1 502"), "{response}");
    }

    /// A stand-in signalling server that reads one request head, then answers with `reply` and hangs up.
    async fn one_shot_backend(reply: &'static [u8]) -> u16 {
        let backend = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = backend.local_addr().unwrap().port();
        tokio::spawn(async move {
            let (mut stream, _) = backend.accept().await.unwrap();
            let mut seen = Vec::new();
            let mut chunk = [0u8; 512];
            while !seen.windows(4).any(|w| w == b"\r\n\r\n") {
                let n = stream.read(&mut chunk).await.unwrap();
                seen.extend_from_slice(&chunk[..n]);
            }
            stream.write_all(reply).await.unwrap();
        });
        port
    }

    #[tokio::test]
    async fn a_signalling_server_that_refuses_the_upgrade_is_passed_through() {
        let port = one_shot_backend(
            b"HTTP/1.1 404 Not Found\r\nContent-Length: 4\r\nX-Reason: room\r\n\r\nnope",
        )
        .await;
        let addr = start(None, port).await;
        let response = get(addr, "/webrtc-ws", "upgrade: websocket\r\n").await;
        assert!(response.starts_with("HTTP/1.1 404"), "{response}");
        assert!(
            response.to_lowercase().contains("x-reason: room"),
            "{response}"
        );
        assert!(response.ends_with("nope"), "{response}");
    }

    /// A stand-in signalling server that reads one request head, then writes `parts` 50 ms apart and keeps the line open.
    async fn scripted_backend(parts: Vec<Vec<u8>>) -> u16 {
        let backend = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = backend.local_addr().unwrap().port();
        tokio::spawn(async move {
            let (mut stream, _) = backend.accept().await.unwrap();
            let mut seen = Vec::new();
            let mut chunk = [0u8; 512];
            while !seen.windows(4).any(|w| w == b"\r\n\r\n") {
                let n = stream.read(&mut chunk).await.unwrap();
                seen.extend_from_slice(&chunk[..n]);
            }
            for part in parts {
                if stream.write_all(&part).await.is_err() {
                    return;
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            tokio::time::sleep(Duration::from_secs(30)).await;
        });
        port
    }

    #[tokio::test]
    async fn bytes_the_signalling_server_sends_with_its_101_reach_the_tab() {
        let port = scripted_backend(vec![
            b"HTTP/1.1 101 Switching Protocols\r\nupgrade: websocket\r\nconnection: Upgrade\r\n\r\nhello".to_vec(),
        ])
        .await;
        let addr = start(None, port).await;
        let mut client = TcpStream::connect(addr).await.unwrap();
        client
            .write_all(b"GET /webrtc-ws HTTP/1.1\r\nhost: cat.local\r\nupgrade: websocket\r\nconnection: Upgrade\r\nsec-websocket-key: k\r\nsec-websocket-version: 13\r\n\r\n")
            .await
            .unwrap();
        let mut seen = Vec::new();
        let mut chunk = [0u8; 512];
        while !seen.ends_with(b"hello") {
            let n = tokio::time::timeout(Duration::from_secs(5), client.read(&mut chunk))
                .await
                .expect("the bytes after the 101 never arrived")
                .unwrap();
            assert!(n > 0, "closed after {:?}", String::from_utf8_lossy(&seen));
            seen.extend_from_slice(&chunk[..n]);
        }
        assert!(
            seen.starts_with(b"HTTP/1.1 101"),
            "{}",
            String::from_utf8_lossy(&seen)
        );
    }

    #[tokio::test]
    async fn a_response_head_split_over_packets_is_put_back_together() {
        // 4 KiB of header in two writes: more than one read, well under the 16 KiB limit.
        let pad = "p".repeat(4096);
        let head = format!("HTTP/1.1 403 Forbidden\r\nX-Pad: {pad}\r\nContent-Length: 2\r\n\r\nno");
        let (first, rest) = head.as_bytes().split_at(2000);
        let addr = start(
            None,
            scripted_backend(vec![first.to_vec(), rest.to_vec()]).await,
        )
        .await;
        let response = get(addr, "/webrtc-ws", "upgrade: websocket\r\n").await;
        assert!(
            response.starts_with("HTTP/1.1 403"),
            "{}",
            &response[..response.len().min(80)]
        );
        assert!(response.contains(&pad), "the padded header was cut");
        assert!(response.ends_with("no"));
    }

    #[tokio::test]
    async fn a_response_head_that_never_ends_is_cut_off_at_16_kib() {
        // 100 bytes first, so the reads never land on exactly 16 KiB.
        let parts = vec![
            b"HTTP/1.1 200 OK\r\nX-Long: ".to_vec(),
            vec![b'x'; 100],
            vec![b'x'; 20 * 1024],
        ];
        let addr = start(None, scripted_backend(parts).await).await;
        let started = std::time::Instant::now();
        let response = get(addr, "/webrtc-ws", "upgrade: websocket\r\n").await;
        assert!(
            response.starts_with("HTTP/1.1 502"),
            "{}",
            &response[..response.len().min(80)]
        );
        // The limit, not the 10 s handshake timeout, ends it.
        assert!(
            started.elapsed() < Duration::from_secs(5),
            "took {:?}",
            started.elapsed()
        );
    }

    #[tokio::test]
    async fn a_refusal_is_framed_anew_without_the_upstreams_transfer_encoding() {
        let port = scripted_backend(vec![
            b"HTTP/1.1 404 Not Found\r\nTransfer-Encoding: chunked\r\nX-Reason: room\r\n\r\n"
                .to_vec(),
        ])
        .await;
        let addr = start(None, port).await;
        let response = get(addr, "/webrtc-ws", "upgrade: websocket\r\n")
            .await
            .to_lowercase();
        assert!(response.starts_with("http/1.1 404"), "{response}");
        assert!(response.contains("x-reason: room"), "{response}");
        // Its body travels as a whole here, so its own framing would be a second, wrong one.
        assert!(!response.contains("transfer-encoding"), "{response}");
    }

    #[tokio::test]
    async fn a_signalling_server_that_hangs_up_mid_handshake_is_a_502() {
        let addr = start(None, one_shot_backend(b"").await).await;
        let response = get(addr, "/webrtc-ws", "upgrade: websocket\r\n").await;
        assert!(response.starts_with("HTTP/1.1 502"), "{response}");
    }

    #[tokio::test]
    async fn the_page_picks_a_device_and_an_unknown_one_is_refused_by_name() {
        let addr = start(None, 9).await;
        let before = body_json(&get(addr, "/settings", "").await);
        assert_eq!(before["device"], "auto");
        assert_eq!(before["device_error"], serde_json::Value::Null);
        let json = "application/json";
        let picked = post(addr, "/settings", json, r#"{"device": "cpu"}"#).await;
        assert_eq!(body_json(&picked)["device"], "cpu");
        let refused = post(addr, "/settings", json, r#"{"device": "hailo"}"#).await;
        assert!(refused.starts_with("HTTP/1.1 400"), "{refused}");
        assert!(refused.contains("no device \"hailo\""), "{refused}");
        let after = body_json(&get(addr, "/settings", "").await);
        assert_eq!(after["device"], "cpu");
    }

    #[tokio::test]
    async fn the_devices_are_probed_only_when_asked_and_only_for_the_page() {
        let peer = "http://cat.local:8080";
        let addr = start_with(site(4, vec![peer.into()], 9)).await;
        let origin = format!("Origin: {peer}\r\n");
        // What another camera's overview may read, and this route is not among it.
        assert!(get(addr, "/healthz", &origin)
            .await
            .contains("access-control-allow-origin"));
        let reply = get(addr, "/devices", &origin).await;
        assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
        assert!(!reply.contains("access-control-allow-origin"), "{reply}");
        assert_eq!(body_json(&reply)["devices"][2]["reason"], "no driver");
        assert!(PROBES.load(std::sync::atomic::Ordering::Relaxed) > 0);
        let post = post(addr, "/devices", "application/json", "{}").await;
        assert!(post.starts_with("HTTP/1.1 405"), "{post}");
    }

    #[tokio::test]
    async fn only_settings_take_a_post_and_no_clip_is_a_404() {
        let addr = start(None, 9).await;
        let post = post(addr, "/healthz", "application/json", "{}").await;
        assert!(post.starts_with("HTTP/1.1 405"), "{post}");
        let clip = get(addr, "/arrival.mp4", "").await;
        assert!(
            clip.starts_with("HTTP/1.1 404") && clip.ends_with("no arrival clip yet"),
            "{clip}"
        );
        // An arrival's own clip that is not (or no longer) kept is a 404 too, never a newer one.
        assert!(get(addr, "/arrival.mp4?t=1791763273", "")
            .await
            .starts_with("HTTP/1.1 404"));
    }

    #[tokio::test]
    async fn without_a_web_build_the_page_says_so_and_the_api_still_answers() {
        let addr = start(None, 9).await;
        let page = get(addr, "/", "").await;
        assert!(
            page.starts_with("HTTP/1.1 404") && page.contains("no web build configured"),
            "{page}"
        );
        assert!(get(addr, "/healthz", "").await.starts_with("HTTP/1.1 200"));
    }

    fn headers(list: &[(&'static str, &str)]) -> HeaderMap {
        let mut map = HeaderMap::new();
        for (name, value) in list {
            map.insert(*name, HeaderValue::from_str(value).unwrap());
        }
        map
    }

    #[test]
    fn only_the_cat_cams_own_page_may_act() {
        let none: &[String] = &[];
        // The page itself, under an IP, a bare name or a local suffix, port and all.
        for host in [
            "192.168.1.98:8080",
            "catcam:8080",
            "catcam.lan:8080",
            "[fd46::1]:8080",
            "cat.local",
        ] {
            let page = headers(&[("host", host), ("origin", &format!("http://{host}"))]);
            assert_eq!(own_page(&page, none), Ok(()), "{host}");
        }
        // A tool without a browser sends no Origin.
        assert_eq!(
            own_page(&headers(&[("host", "192.168.1.98:8080")]), none),
            Ok(())
        );
        // Another site's page, a sandboxed one and DNS rebinding under a public name are refused.
        let foreign = headers(&[
            ("host", "192.168.1.98:8080"),
            ("origin", "https://evil.example"),
        ]);
        assert!(own_page(&foreign, none).is_err());
        let sandboxed = headers(&[("host", "192.168.1.98:8080"), ("origin", "null")]);
        assert!(own_page(&sandboxed, none).is_err());
        let rebound = headers(&[
            ("host", "cat.evil.example:8080"),
            ("origin", "http://cat.evil.example:8080"),
        ]);
        assert!(own_page(&rebound, none).is_err());
        // Unless that name is the owner's own reverse proxy.
        assert_eq!(own_page(&rebound, &["Cat.Evil.Example".to_owned()]), Ok(()));
    }

    async fn post_with(addr: std::net::SocketAddr, path: &str, extra: &str, body: &str) -> String {
        let mut stream = TcpStream::connect(addr).await.unwrap();
        let request = format!(
            "POST {path} HTTP/1.1\r\nhost: cat.local\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n{extra}\r\n{body}",
            body.len()
        );
        stream.write_all(request.as_bytes()).await.unwrap();
        let mut response = Vec::new();
        stream.read_to_end(&mut response).await.unwrap();
        String::from_utf8_lossy(&response).into_owned()
    }

    #[tokio::test]
    async fn under_a_public_host_name_not_even_a_read_is_served() {
        let addr = start(None, 9).await;
        // The rebinding page asks under its own name; served, the pictures would be its own to read.
        for path in [
            HEALTHZ_PATH,
            VISITS_PATH,
            SNAPSHOT_PATH,
            ARRIVAL_PATH,
            SETTINGS_PATH,
            DEVICES_PATH,
            "/",
        ] {
            let reply = get_as(addr, path, "rebind.evil.example").await;
            assert!(reply.starts_with("HTTP/1.1 403"), "{path}: {reply}");
        }
        for host in ["cat.local", "192.168.1.98:8080", "catcam"] {
            assert!(
                get_as(addr, HEALTHZ_PATH, host)
                    .await
                    .starts_with("HTTP/1.1 200"),
                "{host}"
            );
        }
    }

    #[tokio::test]
    async fn a_flood_of_idle_connections_is_cut_off_and_a_freed_slot_serves_again() {
        let addr = start(None, 9).await;
        let mut idle = Vec::new();
        for _ in 0..MAX_CONNECTIONS {
            idle.push(TcpStream::connect(addr).await.unwrap());
        }
        // Accepted in order, so this one is over the limit and closed unanswered.
        let mut over = TcpStream::connect(addr).await.unwrap();
        let _ = over
            .write_all(b"GET /healthz HTTP/1.1\r\nhost: cat.local\r\nconnection: close\r\n\r\n")
            .await;
        let mut reply = Vec::new();
        let _ = tokio::time::timeout(Duration::from_secs(5), over.read_to_end(&mut reply)).await;
        assert!(reply.is_empty(), "{}", String::from_utf8_lossy(&reply));
        drop(idle);
        for _ in 0..50 {
            if get(addr, HEALTHZ_PATH, "")
                .await
                .starts_with("HTTP/1.1 200")
            {
                return;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        panic!("the freed slots never served again");
    }

    #[tokio::test]
    async fn another_sites_page_can_neither_change_settings_nor_open_the_stream() {
        let addr = start(None, 9).await;
        let foreign = post_with(
            addr,
            "/settings",
            "origin: https://evil.example\r\n",
            r#"{"rotate": 90}"#,
        )
        .await;
        assert!(foreign.starts_with("HTTP/1.1 403"), "{foreign}");
        let own = post_with(
            addr,
            "/settings",
            "origin: http://cat.local\r\n",
            r#"{"rotate": 90}"#,
        )
        .await;
        assert!(own.starts_with("HTTP/1.1 200"), "{own}");
        // Reading stays open to anyone on the LAN; only acting is guarded.
        assert!(get(addr, "/settings", "origin: https://evil.example\r\n")
            .await
            .starts_with("HTTP/1.1 200"));
        let socket = get(
            addr,
            SIGNALLING_PATH,
            "origin: https://evil.example\r\nupgrade: websocket\r\n",
        )
        .await;
        assert!(socket.starts_with("HTTP/1.1 403"), "{socket}");
    }

    async fn start_with(site: Site) -> std::net::SocketAddr {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(serve(listener, Arc::new(site), None));
        addr
    }

    fn site(max_viewers: usize, peers: Vec<String>, signalling_port: u16) -> Site {
        Site {
            web_root: None,
            signalling: ("127.0.0.1".into(), signalling_port),
            status: Arc::new(Status::new("Cam", false, 4, 4)),
            gzip: GzipCache::default(),
            allowed_hosts: Vec::new(),
            max_viewers,
            peers,
            read_origins: Vec::new(),
            assistant: None,
            devices: two_devices,
        }
    }

    fn arrive_and_leave(status: &Status) {
        let arrived = crate::presence::Change::Arrived {
            count: 1,
            best: 0.8,
            class: 15,
        };
        status.set_detection(true, Some(0.8), Some(&arrived));
        let left = crate::presence::Change::Left {
            stayed: Duration::from_secs(42),
        };
        status.set_detection(false, None, Some(&left));
    }

    fn body_text(reply: &str) -> &str {
        &reply[reply.find("\r\n\r\n").unwrap() + 4..]
    }

    #[tokio::test]
    async fn ask_without_a_language_model_says_how_to_set_one() {
        let addr = start_with(site(4, Vec::new(), 9)).await;
        for (path, body) in [("/ask", r#"{"question":"hi"}"#), ("/summary", "{}")] {
            let reply = post(addr, path, "application/json", body).await;
            assert!(reply.starts_with("HTTP/1.1 503"), "{path}: {reply}");
            assert!(
                body_text(&reply).contains("llm_model_dir"),
                "{path}: {reply}"
            );
        }
    }

    /// Wall-clock values replaced by fixed ones: the app's parsers read the keys and their types.
    fn steady(path: &str, mut json: serde_json::Value) -> serde_json::Value {
        const NOON: u64 = 1_767_268_800;
        // get_mut, not indexing: a mutable index adds the key to an answer that has none.
        if let Some(visits) = json
            .get_mut("visits")
            .and_then(serde_json::Value::as_array_mut)
        {
            // A stay is [arrived, seconds stayed]; only the arrival is wall-clock.
            for stay in visits.iter_mut().filter(|stay| stay.is_array()) {
                stay[0] = NOON.into();
            }
        }
        if path == "/summary" {
            json["day"] = "2026-01-01".into();
            for time in ["first", "last"] {
                if json[time].is_string() {
                    json[time] = "12:00".into();
                }
            }
        }
        if json["facts"].is_string() {
            json["facts"] = "<the facts the model was given>".into();
        }
        json
    }

    /// OmniAccelerANT's parsers read these files; `OBSERVANT_UPDATE_GOLDEN=1` rewrites them.
    #[tokio::test]
    async fn the_api_answers_match_their_goldens() {
        let (assistant, _) = crate::ask::tests::stub_assistant(Ok("Twice.".into()), false);
        let mut with_model = site(4, Vec::new(), 9);
        with_model.assistant = Some(assistant);
        arrive_and_leave(&with_model.status);
        let addr = start_with(with_model).await;
        let ask = r#"{"question":"How often?","tz_offset_min":0}"#;
        let answers = [
            ("settings", get(addr, "/settings", "").await, "/settings"),
            ("devices", get(addr, "/devices", "").await, "/devices"),
            ("visits", get(addr, "/visits", "").await, "/visits"),
            ("summary", get(addr, "/summary", "").await, "/summary"),
            (
                "summary_words",
                post(addr, "/summary", "application/json", "{}").await,
                "/summary",
            ),
            (
                "ask",
                post(addr, "/ask", "application/json", ask).await,
                "/ask",
            ),
        ];
        // Embedded at build time: a cross-built test runs where no checkout sits beside it.
        let goldens = [
            include_str!("../tests/fixtures/api/settings.json"),
            include_str!("../tests/fixtures/api/devices.json"),
            include_str!("../tests/fixtures/api/visits.json"),
            include_str!("../tests/fixtures/api/summary.json"),
            include_str!("../tests/fixtures/api/summary_words.json"),
            include_str!("../tests/fixtures/api/ask.json"),
        ];
        for ((name, reply, path), embedded) in answers.into_iter().zip(goldens) {
            assert!(reply.starts_with("HTTP/1.1 200"), "{name}: {reply}");
            let json = steady(path, body_json(&reply));
            crate::golden::check("api", name, &crate::golden::pretty(&json), embedded);
        }
    }

    #[tokio::test]
    async fn ask_gives_the_model_the_facts_and_the_question() {
        let (assistant, seen) = crate::ask::tests::stub_assistant(Ok("Twice.".into()), false);
        let mut with_model = site(4, Vec::new(), 9);
        with_model.assistant = Some(assistant);
        arrive_and_leave(&with_model.status);
        let addr = start_with(with_model).await;
        let reply = post(
            addr,
            "/ask",
            "application/json",
            r#"{"question":"How often?","tz_offset_min":60,"language":"de"}"#,
        )
        .await;
        assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
        let json = body_json(&reply);
        assert_eq!(json["answer"], "Twice.");
        assert_eq!(json["finish_reason"], "stop");
        assert_eq!(
            (
                json["prompt_tokens"].as_u64(),
                json["completion_tokens"].as_u64()
            ),
            (Some(11), Some(2))
        );
        let facts = json["facts"].as_str().unwrap();
        assert!(
            facts.contains("1 visits") && facts.contains("total stay 42 s"),
            "{facts}"
        );
        assert!(facts.contains("\"Cam\" watches for cat"), "{facts}");
        let sent = seen.lock().unwrap().clone();
        assert_eq!(sent.len(), 2);
        assert_eq!(
            (sent[0].role.as_str(), sent[1].role.as_str()),
            ("system", "user")
        );
        assert!(
            sent[0].content.ends_with("Answer in German."),
            "{}",
            sent[0].content
        );
        // The two messages hold all the reply's facts: the minute and the view with the question, the rest above it.
        let now = sent[1].content.strip_suffix("\n\nHow often?").unwrap();
        assert!(now.starts_with("Now "), "{now}");
        let (camera, days) = facts.split_once(&format!(" {now}\n")).unwrap();
        assert!(
            sent[0]
                .content
                .ends_with(&format!("\n{camera}\n{days}\nAnswer in German.")),
            "{}",
            sent[0].content
        );
    }

    #[tokio::test]
    async fn a_cat_in_view_changes_the_question_and_not_the_system_text() {
        let (assistant, seen) = crate::ask::tests::stub_assistant(Ok("Twice.".into()), false);
        let mut with_model = site(4, Vec::new(), 9);
        with_model.assistant = Some(assistant);
        arrive_and_leave(&with_model.status);
        let status = with_model.status.clone();
        let addr = start_with(with_model).await;
        let mut sent = Vec::new();
        for in_view in [false, true] {
            status.set_detection(in_view, in_view.then_some(0.9), None);
            let question = r#"{"question":"Is the cat there?"}"#;
            let reply = post(addr, "/ask", "application/json", question).await;
            assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
            sent.push(seen.lock().unwrap().clone());
        }
        assert_eq!(sent[0][0].content, sent[1][0].content);
        for (messages, view) in sent.iter().zip(["no", "yes"]) {
            let question = &messages[1].content;
            assert!(
                question.starts_with("Now ")
                    && question.contains(&format!("In view now: {view}."))
                    && question.ends_with("\n\nIs the cat there?"),
                "{question}"
            );
        }
    }

    #[tokio::test]
    async fn a_client_that_leaves_cancels_its_answer() {
        let (assistant, saw_cancel) = crate::ask::tests::held_assistant();
        let mut with_model = site(4, Vec::new(), 9);
        with_model.assistant = Some(assistant);
        let addr = start_with(with_model).await;
        let mut stream = TcpStream::connect(addr).await.unwrap();
        let body = r#"{"question":"hi"}"#;
        let request = format!(
            "POST /ask HTTP/1.1\r\nhost: cat.local\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(request.as_bytes()).await.unwrap();
        // Long enough for the held model to start its answer, far shorter than its 10 s hold.
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        drop(stream);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(1);
        while !saw_cancel.load(std::sync::atomic::Ordering::SeqCst) {
            assert!(
                std::time::Instant::now() < deadline,
                "the model still decodes for a client that left"
            );
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    }

    /// A chunked reply's body without its chunk heads.
    fn dechunked(response: &str) -> String {
        let mut rest = &response[response.find("\r\n\r\n").unwrap() + 4..];
        let mut body = String::new();
        loop {
            let (size, after) = rest.split_once("\r\n").unwrap();
            let size = usize::from_str_radix(size.trim(), 16).unwrap();
            if size == 0 {
                return body;
            }
            body.push_str(&after[..size]);
            rest = &after[size + 2..];
        }
    }

    fn ndjson_lines(response: &str) -> Vec<serde_json::Value> {
        dechunked(response)
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect()
    }

    const STREAMED: &str = "accept: application/x-ndjson\r\n";

    #[tokio::test]
    async fn a_streamed_ask_sends_the_facts_each_piece_and_the_figures() {
        let (assistant, _) = crate::ask::tests::stub_assistant(Ok("Twice a day.".into()), false);
        let mut with_model = site(4, Vec::new(), 9);
        with_model.assistant = Some(assistant);
        arrive_and_leave(&with_model.status);
        let addr = start_with(with_model).await;
        let reply = post_with(addr, "/ask", STREAMED, r#"{"question":"How often?"}"#).await;
        assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
        assert!(
            reply.contains("content-type: application/x-ndjson"),
            "{reply}"
        );
        let lines = ndjson_lines(&reply);
        assert!(
            lines[0]["facts"].as_str().unwrap().contains("1 visits"),
            "{lines:?}"
        );
        assert_eq!(lines[1]["step"]["index"], 0, "{lines:?}");
        let pieces: Vec<&str> = lines[2..lines.len() - 1]
            .iter()
            .map(|line| line["piece"].as_str().unwrap())
            .collect();
        assert_eq!(pieces, ["Twice ", "a ", "day."]);
        let done = &lines[lines.len() - 1]["done"];
        assert_eq!(done["finish_reason"], "stop");
        assert_eq!(done["answered_by"], "local");
        assert_eq!(
            (
                done["prompt_tokens"].as_u64(),
                done["completion_tokens"].as_u64()
            ),
            (Some(11), Some(2))
        );
    }

    #[tokio::test]
    async fn ask_reads_a_tool_and_answers_from_what_it_returned() {
        let (assistant, seen) = crate::ask::tests::calling_assistant(
            &[("day_summary", "{}")],
            "None today.",
            Vec::new(),
        );
        let mut with_model = site(4, Vec::new(), 9);
        with_model.assistant = Some(assistant);
        arrive_and_leave(&with_model.status);
        let addr = start_with(with_model).await;
        let reply = post(addr, "/ask", "application/json", r#"{"question":"Today?"}"#).await;
        assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
        let json = body_json(&reply);
        assert_eq!(
            (json["answer"].as_str(), json["steps"].as_u64()),
            (Some("None today."), Some(2))
        );
        assert_eq!(json["tool_calls"][0]["name"], "day_summary");
        assert_eq!(json["tool_calls"][0]["ok"], true);
        let sent = seen.lock().unwrap().clone();
        let answered = sent
            .iter()
            .find(|m| m.role == "tool")
            .expect("the tool's answer");
        let day: serde_json::Value = serde_json::from_str(&answered.content).unwrap();
        assert_eq!(day["visits"], 1, "{day}");
    }

    /// The act waits: 202 with what to approve, nothing done yet, then `/ask/approve` runs it and the run answers.
    #[tokio::test]
    async fn an_act_waits_for_approve_and_runs_only_then() {
        let (assistant, _) = crate::ask::tests::calling_assistant(
            &[("turn_upside_down", "{}")],
            "Turned.",
            vec![crate::ask::tests::turn_act()],
        );
        let mut with_model = site(4, Vec::new(), 9);
        with_model.assistant = Some(assistant);
        let status = with_model.status.clone();
        let addr = start_with(with_model).await;
        let reply = post(
            addr,
            "/ask",
            "application/json",
            r#"{"question":"Turn it"}"#,
        )
        .await;
        assert!(reply.starts_with("HTTP/1.1 202"), "{reply}");
        let waiting = body_json(&reply)["approval_needed"].clone();
        assert_eq!(waiting["name"], "turn_upside_down");
        assert_eq!(
            status.rotation(),
            0,
            "an act never runs before its approval"
        );
        let approve = serde_json::json!({"run_id": waiting["run_id"], "call_id": waiting["call_id"], "approve": true});
        let reply = post(
            addr,
            "/ask/approve",
            "application/json",
            &approve.to_string(),
        )
        .await;
        assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
        let json = body_json(&reply);
        assert_eq!(json["answer"], "Turned.");
        assert_eq!(json["tool_calls"][0]["ok"], true);
        assert_eq!(status.rotation(), 180);
        let again = post(
            addr,
            "/ask/approve",
            "application/json",
            &approve.to_string(),
        )
        .await;
        assert!(again.starts_with("HTTP/1.1 409"), "{again}");
    }

    /// A summary can hold the model: the yes is refused, but the act still waits for it.
    #[tokio::test]
    async fn a_yes_that_finds_the_model_busy_can_be_given_again() {
        let (assistant, _) = crate::ask::tests::calling_assistant(
            &[("turn_upside_down", "{}")],
            "Turned.",
            vec![crate::ask::tests::turn_act()],
        );
        let mut with_model = site(4, Vec::new(), 9);
        with_model.assistant = Some(assistant.clone());
        let status = with_model.status.clone();
        let addr = start_with(with_model).await;
        let reply = post(
            addr,
            "/ask",
            "application/json",
            r#"{"question":"Turn it"}"#,
        )
        .await;
        let waiting = body_json(&reply)["approval_needed"].clone();
        let approve = serde_json::json!({"run_id": waiting["run_id"], "call_id": waiting["call_id"], "approve": true})
            .to_string();
        let let_go = crate::ask::tests::keep_busy(&assistant);
        for extra in ["", STREAMED] {
            let refused = post_with(addr, "/ask/approve", extra, &approve).await;
            assert!(refused.starts_with("HTTP/1.1 503"), "{refused}");
            assert_eq!(body_text(&refused), "still answering another question");
        }
        assert_eq!(status.rotation(), 0, "a refused yes runs nothing");
        let_go();
        let reply = post(addr, "/ask/approve", "application/json", &approve).await;
        assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
        assert_eq!(body_json(&reply)["answer"], "Turned.");
        assert_eq!(status.rotation(), 180);
    }

    /// The settings act behind the approval: the rotation the model asked for, once approved, as `GET /settings` shows it.
    #[tokio::test]
    async fn the_settings_act_changes_the_camera_only_after_approve() {
        let (assistant, seen) = crate::ask::tests::calling_assistant(
            &[("set_observant_settings", r#"{"rotate":90,"score":0.6}"#)],
            "Turned.",
            vec![crate::ask_tools::settings_act()],
        );
        let mut with_model = site(4, Vec::new(), 9);
        with_model.assistant = Some(assistant);
        let addr = start_with(with_model).await;
        let reply = post(
            addr,
            "/ask",
            "application/json",
            r#"{"question":"Turn it right"}"#,
        )
        .await;
        assert!(reply.starts_with("HTTP/1.1 202"), "{reply}");
        let waiting = body_json(&reply)["approval_needed"].clone();
        assert_eq!(waiting["name"], "set_observant_settings");
        assert_eq!(body_json(&get(addr, "/settings", "").await)["rotate"], 0);
        let approve = serde_json::json!({"run_id": waiting["run_id"], "call_id": waiting["call_id"], "approve": true});
        let reply = post(
            addr,
            "/ask/approve",
            "application/json",
            &approve.to_string(),
        )
        .await;
        assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
        assert_eq!(body_json(&reply)["tool_calls"][0]["ok"], true);
        let now = body_json(&get(addr, "/settings", "").await);
        assert_eq!(
            (now["rotate"].as_u64(), now["score"].as_f64()),
            (Some(90), Some(0.6))
        );
        let sent = seen.lock().unwrap().clone();
        let result = sent
            .iter()
            .find(|m| m.role == "tool")
            .expect("the act's answer");
        assert!(
            result.content.contains("\"rotate\":90"),
            "{}",
            result.content
        );
    }

    #[tokio::test]
    async fn a_denied_act_never_runs_and_the_model_reads_why() {
        let (assistant, seen) = crate::ask::tests::calling_assistant(
            &[("turn_upside_down", "{}")],
            "Left as it is.",
            vec![crate::ask::tests::turn_act()],
        );
        let mut with_model = site(4, Vec::new(), 9);
        with_model.assistant = Some(assistant);
        let status = with_model.status.clone();
        let addr = start_with(with_model).await;
        let reply = post_with(addr, "/ask", STREAMED, r#"{"question":"Turn it"}"#).await;
        let lines = ndjson_lines(&reply);
        let last = &lines[lines.len() - 1];
        let waiting = &last["approval_needed"];
        assert_eq!(waiting["name"], "turn_upside_down", "{lines:?}");
        assert!(
            lines
                .iter()
                .any(|l| l["tool_call"]["needs_approval"] == true),
            "{lines:?}"
        );
        let wrong =
            serde_json::json!({"run_id": "r0", "call_id": waiting["call_id"], "approve": true});
        let refused = post(addr, "/ask/approve", "application/json", &wrong.to_string()).await;
        assert!(refused.starts_with("HTTP/1.1 409"), "{refused}");
        let deny = serde_json::json!({"run_id": waiting["run_id"], "call_id": waiting["call_id"],
            "approve": false, "reason": "keep it"});
        let reply = post_with(addr, "/ask/approve", STREAMED, &deny.to_string()).await;
        let lines = ndjson_lines(&reply);
        let result = lines
            .iter()
            .find(|l| l["tool_result"].is_object())
            .expect("the denial");
        assert_eq!(result["tool_result"]["ok"], false);
        assert_eq!(
            result["tool_result"]["error"],
            "denied by the user: keep it"
        );
        assert_eq!(
            lines[lines.len() - 1]["done"]["answer"],
            "Left as it is.",
            "{lines:?}"
        );
        assert_eq!(status.rotation(), 0);
        let sent = seen.lock().unwrap().clone();
        assert!(sent
            .iter()
            .any(|m| m.role == "tool" && m.content.contains("keep it")));
    }

    #[tokio::test]
    async fn a_new_question_replaces_the_one_that_waits() {
        let (assistant, _) = crate::ask::tests::calling_assistant(
            &[("turn_upside_down", "{}")],
            "Done.",
            vec![crate::ask::tests::turn_act()],
        );
        let mut with_model = site(4, Vec::new(), 9);
        with_model.assistant = Some(assistant);
        let addr = start_with(with_model).await;
        let reply = post(
            addr,
            "/ask",
            "application/json",
            r#"{"question":"Turn it"}"#,
        )
        .await;
        let waiting = body_json(&reply)["approval_needed"].clone();
        let next = post(
            addr,
            "/ask",
            "application/json",
            r#"{"question":"How often?"}"#,
        )
        .await;
        assert!(next.starts_with("HTTP/1.1 200"), "{next}");
        let approve = serde_json::json!({"run_id": waiting["run_id"], "call_id": waiting["call_id"], "approve": true});
        let late = post(
            addr,
            "/ask/approve",
            "application/json",
            &approve.to_string(),
        )
        .await;
        assert!(late.starts_with("HTTP/1.1 409"), "{late}");
    }

    #[tokio::test]
    async fn a_streamed_ask_refused_before_the_model_starts_keeps_its_status() {
        let (assistant, _) = crate::ask::tests::held_assistant();
        let mut with_model = site(4, Vec::new(), 9);
        with_model.assistant = Some(assistant);
        let addr = start_with(with_model).await;
        let first = tokio::spawn(post(
            addr,
            "/ask",
            "application/json",
            r#"{"question":"hi"}"#,
        ));
        // Long enough for the held model to take the lock.
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        let reply = post_with(addr, "/ask", STREAMED, r#"{"question":"hi"}"#).await;
        assert!(reply.starts_with("HTTP/1.1 503"), "{reply}");
        assert_eq!(body_text(&reply), "still answering another question");
        first.abort();
    }

    #[tokio::test]
    async fn a_streamed_answer_without_words_ends_with_an_error_line() {
        let (assistant, _) = crate::ask::tests::stub_assistant(Ok("  ".into()), false);
        let mut with_model = site(4, Vec::new(), 9);
        with_model.assistant = Some(assistant);
        let addr = start_with(with_model).await;
        let reply = post_with(addr, "/ask", STREAMED, r#"{"question":"hi"}"#).await;
        assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
        let lines = ndjson_lines(&reply);
        let last = &lines[lines.len() - 1];
        assert_eq!(last["status"], 502, "{lines:?}");
        assert!(
            last["error"]
                .as_str()
                .unwrap()
                .starts_with("the model gave no answer"),
            "{lines:?}"
        );
    }

    #[tokio::test]
    async fn a_client_that_leaves_a_stream_cancels_its_answer() {
        let (assistant, saw_cancel) = crate::ask::tests::held_assistant();
        let mut with_model = site(4, Vec::new(), 9);
        with_model.assistant = Some(assistant);
        let addr = start_with(with_model).await;
        let mut stream = TcpStream::connect(addr).await.unwrap();
        let body = r#"{"question":"hi"}"#;
        let request = format!(
            "POST /ask HTTP/1.1\r\nhost: cat.local\r\n{STREAMED}content-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(request.as_bytes()).await.unwrap();
        // The held model's one piece arrives before it waits; the client leaves after it.
        let mut seen = Vec::new();
        let mut chunk = [0u8; 1024];
        while !String::from_utf8_lossy(&seen).contains("\"piece\"") {
            let n = stream.read(&mut chunk).await.unwrap();
            assert!(n > 0, "the stream ended before a piece");
            seen.extend_from_slice(&chunk[..n]);
        }
        drop(stream);
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(1);
        while !saw_cancel.load(std::sync::atomic::Ordering::SeqCst) {
            assert!(
                std::time::Instant::now() < deadline,
                "the model still decodes for a client that left its stream"
            );
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    }

    #[tokio::test]
    async fn a_failing_model_is_an_error_with_its_message_never_an_empty_answer() {
        let failure = kataglyphis_text::TextError::GenerationFailed("out of memory".into());
        let (assistant, _) = crate::ask::tests::stub_assistant(Err(failure), false);
        let mut with_model = site(4, Vec::new(), 9);
        with_model.assistant = Some(assistant);
        let addr = start_with(with_model).await;
        let reply = post(addr, "/ask", "application/json", r#"{"question":"hi"}"#).await;
        assert!(reply.starts_with("HTTP/1.1 502"), "{reply}");
        assert!(body_text(&reply).contains("out of memory"), "{reply}");
    }

    /// The caller's mistake, a model that cannot load and a dead endpoint each get their own status and keep the text.
    #[tokio::test]
    async fn each_kind_of_text_failure_has_its_status() {
        use kataglyphis_text::TextError;
        for (failure, status) in [
            (TextError::InvalidOptions("a NUL byte".into()), "400"),
            (
                TextError::ModelLoadFailed("no genai_config.json".into()),
                "503",
            ),
            (
                TextError::EndpointUnreachable("connection refused".into()),
                "502",
            ),
            (
                TextError::EndpointTimedOut("timeout: per read".into()),
                "504",
            ),
        ] {
            let said = failure.to_string();
            let (assistant, _) = crate::ask::tests::stub_assistant(Err(failure), false);
            let mut with_model = site(4, Vec::new(), 9);
            with_model.assistant = Some(assistant);
            let addr = start_with(with_model).await;
            let reply = post(addr, "/ask", "application/json", r#"{"question":"hi"}"#).await;
            assert!(reply.starts_with(&format!("HTTP/1.1 {status}")), "{reply}");
            assert_eq!(body_text(&reply), said, "{reply}");
        }
    }

    #[tokio::test]
    async fn a_model_that_answers_nothing_is_an_error_not_an_empty_answer() {
        for path in ["/ask", "/summary"] {
            let (assistant, _) = crate::ask::tests::stub_assistant(Ok("  ".into()), false);
            let mut with_model = site(4, Vec::new(), 9);
            with_model.assistant = Some(assistant);
            // A visit today, so the summary asks the model at all.
            arrive_and_leave(&with_model.status);
            let addr = start_with(with_model).await;
            let body = if path == "/ask" {
                r#"{"question":"hi"}"#
            } else {
                "{}"
            };
            let reply = post(addr, path, "application/json", body).await;
            assert!(reply.starts_with("HTTP/1.1 502"), "{path}: {reply}");
            assert!(
                body_text(&reply).contains("no answer (finish_reason stop)"),
                "{path}: {reply}"
            );
            assert!(!body_text(&reply).contains("thinking"), "{path}: {reply}");
        }
    }

    #[tokio::test]
    async fn a_model_that_only_thinks_is_an_error_that_names_thinking_and_the_ways_out() {
        for path in ["/ask", "/summary"] {
            let mut with_model = site(4, Vec::new(), 9);
            // A model in process leaves the blank lines after its closed block when the budget ends there.
            with_model.assistant = Some(crate::ask::tests::thinking_assistant("\n\n", 412));
            // A visit today, so the summary asks the model at all.
            arrive_and_leave(&with_model.status);
            let addr = start_with(with_model).await;
            let body = if path == "/ask" {
                r#"{"question":"hi"}"#
            } else {
                "{}"
            };
            let reply = post(addr, path, "application/json", body).await;
            assert!(reply.starts_with("HTTP/1.1 502"), "{path}: {reply}");
            let text = body_text(&reply);
            // The stub's model ends by itself, so the budget is not what was missing.
            assert!(
                text.contains("it only thought (412 characters"),
                "{path}: {reply}"
            );
            assert!(
                text.contains("thinking off") && !text.contains("llm_max_new_tokens"),
                "{path}: {reply}"
            );
        }
    }

    #[tokio::test]
    async fn an_answer_after_thinking_is_given_with_its_thinking_count() {
        let mut with_model = site(4, Vec::new(), 9);
        with_model.assistant = Some(crate::ask::tests::thinking_assistant("Twice.", 412));
        let addr = start_with(with_model).await;
        let reply = post(addr, "/ask", "application/json", r#"{"question":"hi"}"#).await;
        assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
        let json = body_json(&reply);
        assert_eq!(json["answer"], "Twice.");
        assert_eq!(json["thinking_chars"], 412);
    }

    #[tokio::test]
    async fn a_body_that_never_comes_is_refused_and_frees_its_connection() {
        let addr = start_with(site(4, Vec::new(), 9)).await;
        for path in ["/ask", "/settings"] {
            let mut stream = TcpStream::connect(addr).await.unwrap();
            let head = format!(
                "POST {path} HTTP/1.1\r\nhost: cat.local\r\ncontent-type: application/json\r\ncontent-length: 20\r\n\r\n"
            );
            stream.write_all(head.as_bytes()).await.unwrap();
            let mut response = Vec::new();
            let read = stream.read_to_end(&mut response);
            // The head's limit is over once the head arrived; without a limit of its own this read never ends.
            tokio::time::timeout(Duration::from_secs(10), read)
                .await
                .expect("the server gave up on the body")
                .unwrap();
            let reply = String::from_utf8_lossy(&response);
            assert!(reply.starts_with("HTTP/1.1 408"), "{path}: {reply}");
        }
    }

    #[tokio::test]
    async fn ask_refuses_what_is_not_a_question() {
        let (assistant, seen) = crate::ask::tests::stub_assistant(Ok("no".into()), false);
        let mut with_model = site(4, Vec::new(), 9);
        with_model.assistant = Some(assistant);
        let addr = start_with(with_model).await;
        let form = post(
            addr,
            "/ask",
            "application/x-www-form-urlencoded",
            "question=hi",
        )
        .await;
        assert!(form.starts_with("HTTP/1.1 415"), "{form}");
        for body in [
            "{",
            r#"{"question":"  "}"#,
            r#"{"question":"hi","surprise":1}"#,
            r#"{"question":"hi","tz_offset_min":100000}"#,
            r#"{"question":"hi","language":"fr"}"#,
        ] {
            let reply = post(addr, "/ask", "application/json", body).await;
            assert!(reply.starts_with("HTTP/1.1 400"), "{body}: {reply}");
        }
        let long = format!(r#"{{"question":"{}"}}"#, "x".repeat(8000));
        let reply = post(addr, "/ask", "application/json", &long).await;
        assert!(reply.starts_with("HTTP/1.1 400"), "{reply}");
        let reply = get(addr, "/ask", "").await;
        assert!(reply.starts_with("HTTP/1.1 405"), "{reply}");
        assert!(seen.lock().unwrap().is_empty(), "the model ran");
    }

    #[tokio::test]
    async fn only_the_cameras_own_page_may_spend_its_cpu_on_a_model() {
        let (assistant, seen) = crate::ask::tests::stub_assistant(Ok("no".into()), false);
        let mut with_model = site(4, vec!["http://192.168.1.20:8080".into()], 9);
        with_model.assistant = Some(assistant);
        arrive_and_leave(&with_model.status);
        let addr = start_with(with_model).await;
        for path in ["/ask", "/summary"] {
            let mut stream = TcpStream::connect(addr).await.unwrap();
            let body = r#"{"question":"hi"}"#;
            let request = format!(
                "POST {path} HTTP/1.1\r\nhost: cat.local\r\norigin: http://192.168.1.20:8080\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{body}",
                body.len()
            );
            stream.write_all(request.as_bytes()).await.unwrap();
            let mut response = Vec::new();
            stream.read_to_end(&mut response).await.unwrap();
            let reply = String::from_utf8_lossy(&response).into_owned();
            assert!(reply.starts_with("HTTP/1.1 403"), "{path}: {reply}");
            assert!(
                !reply.contains("access-control-allow-origin"),
                "{path}: {reply}"
            );
        }
        assert!(seen.lock().unwrap().is_empty(), "the model ran");
        let figures = get(addr, "/summary", "origin: http://192.168.1.20:8080\r\n").await;
        assert!(
            !figures.contains("access-control-allow-origin"),
            "{figures}"
        );
    }

    #[tokio::test]
    async fn a_summary_reads_figures_for_free_and_asks_the_model_only_for_a_day_with_visits() {
        let (assistant, seen) =
            crate::ask::tests::stub_assistant(Ok("One short visit.".into()), false);
        let mut with_model = site(4, Vec::new(), 9);
        with_model.assistant = Some(assistant);
        arrive_and_leave(&with_model.status);
        let addr = start_with(with_model).await;
        let figures = body_json(&get(addr, "/summary", "").await);
        assert_eq!(
            (figures["visits"].as_u64(), figures["total_stay_s"].as_u64()),
            (Some(1), Some(42))
        );
        assert!(seen.lock().unwrap().is_empty(), "the GET ran the model");
        let empty = post(
            addr,
            "/summary",
            "application/json",
            r#"{"day":"2020-01-01"}"#,
        )
        .await;
        assert!(empty.starts_with("HTTP/1.1 200"), "{empty}");
        let empty = body_json(&empty);
        assert_eq!(empty["visits"], 0);
        assert!(empty["summary"].is_null(), "{empty}");
        assert!(
            seen.lock().unwrap().is_empty(),
            "an empty day ran the model"
        );
        let words = body_json(&post(addr, "/summary", "application/json", "{}").await);
        assert_eq!(words["summary"], "One short visit.");
        assert_eq!(words["visits"], 1);
        let sent = seen.lock().unwrap().clone();
        assert!(
            sent[0].content.contains("total stay 42 s"),
            "{}",
            sent[0].content
        );
        assert!(sent[1].content.contains("Summarise"), "{}", sent[1].content);
        for path in [
            "/summary?day=soon",
            "/summary?tz=east",
            "/summary?tz=100000",
        ] {
            let reply = get(addr, path, "").await;
            assert!(reply.starts_with("HTTP/1.1 400"), "{path}: {reply}");
        }
        let bad = post(addr, "/summary", "application/json", r#"{"day":"soon"}"#).await;
        assert!(bad.starts_with("HTTP/1.1 400"), "{bad}");
    }

    #[tokio::test]
    async fn visits_lists_the_history_as_json_and_a_peer_may_read_it() {
        let site = site(4, vec!["http://192.168.1.20:8080".into()], 9);
        site.status.set_detection(
            true,
            Some(0.8),
            Some(&crate::presence::Change::Arrived {
                count: 1,
                best: 0.8,
                class: 15,
            }),
        );
        let addr = start_with(site).await;
        let reply = get(addr, VISITS_PATH, "origin: http://192.168.1.20:8080\r\n").await;
        assert!(reply.starts_with("HTTP/1.1 200"), "{reply}");
        assert!(reply.contains("content-type: application/json"), "{reply}");
        assert!(
            reply.contains("access-control-allow-origin: http://192.168.1.20:8080"),
            "{reply}"
        );
        let json = body_json(&reply);
        assert_eq!(json["visits"].as_array().unwrap().len(), 1);
        assert!(json["visits"][0][1].is_null(), "still in view: {json}");
    }

    #[tokio::test]
    async fn a_read_origin_reads_status_and_visits_but_is_no_camera_and_gets_no_page() {
        let hosted = "https://kataglyphisinferenceengine.jonasheinle.de";
        let mut site = site(4, Vec::new(), 9);
        site.read_origins = vec![format!("{hosted}/")];
        let addr = start_with(site).await;
        let header = format!(
            "origin: {hosted}
"
        );
        for path in [HEALTHZ_PATH, VISITS_PATH] {
            let reply = get(addr, path, &header).await;
            assert!(reply.starts_with("HTTP/1.1 200"), "{path}: {reply}");
            assert!(
                reply.contains(&format!("access-control-allow-origin: {hosted}")),
                "{path}: {reply}"
            );
        }
        let json = body_json(&get(addr, HEALTHZ_PATH, &header).await);
        assert_eq!(
            json["peers"],
            serde_json::json!([]),
            "a read origin is listed as a camera: {json}"
        );
        let page = get(addr, "/", &header).await;
        assert!(
            !page.contains("access-control-allow-origin"),
            "the page itself is no read: {page}"
        );
        let stranger = get(
            addr,
            HEALTHZ_PATH,
            "origin: https://other.example
",
        )
        .await;
        assert!(
            !stranger.contains("access-control-allow-origin"),
            "{stranger}"
        );
    }

    #[tokio::test]
    async fn a_viewer_past_the_limit_is_refused_until_one_leaves() {
        // A stand-in signalling server that upgrades every socket and keeps it open.
        let upstream = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = upstream.local_addr().unwrap().port();
        tokio::spawn(async move {
            loop {
                let (mut socket, _) = upstream.accept().await.unwrap();
                tokio::spawn(async move {
                    let mut head = [0u8; 1024];
                    let _ = socket.read(&mut head).await;
                    let reply = "HTTP/1.1 101 Switching Protocols\r\nupgrade: websocket\r\nconnection: upgrade\r\n\r\n";
                    socket.write_all(reply.as_bytes()).await.unwrap();
                    let mut rest = [0u8; 16];
                    while socket.read(&mut rest).await.is_ok_and(|n| n > 0) {}
                });
            }
        });
        let status_site = site(1, Vec::new(), port);
        let status = status_site.status.clone();
        let addr = start_with(status_site).await;
        let open = |addr| async move {
            let mut stream = TcpStream::connect(addr).await.unwrap();
            let request = format!("GET {SIGNALLING_PATH} HTTP/1.1\r\nhost: cat.local\r\nupgrade: websocket\r\nconnection: upgrade\r\n\r\n");
            stream.write_all(request.as_bytes()).await.unwrap();
            let mut head = [0u8; 64];
            let n = stream.read(&mut head).await.unwrap();
            (stream, String::from_utf8_lossy(&head[..n]).into_owned())
        };
        let (first, reply) = open(addr).await;
        assert!(reply.starts_with("HTTP/1.1 101"), "{reply}");
        let (_, refused) = open(addr).await;
        assert!(refused.starts_with("HTTP/1.1 503"), "{refused}");
        drop(first);
        // The closed tab frees its place once the proxy notices.
        for _ in 0..50 {
            if status.viewer(1).is_some() {
                return;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        panic!("the closed tab never freed its place");
    }

    #[tokio::test]
    async fn another_cat_cams_page_may_read_this_one_and_no_other_page_may() {
        let addr = start_with(site(0, vec!["http://10.0.0.2:8080/".into()], 9)).await;
        let peer = get(addr, "/healthz", "origin: http://10.0.0.2:8080\r\n").await;
        assert!(
            peer.contains("access-control-allow-origin: http://10.0.0.2:8080"),
            "{peer}"
        );
        assert!(
            peer.contains("cross-origin-resource-policy: cross-origin"),
            "{peer}"
        );
        let stranger = get(addr, "/healthz", "origin: http://10.0.0.3:8080\r\n").await;
        assert!(
            !stranger.contains("access-control-allow-origin"),
            "{stranger}"
        );
        // Only reads: the page itself and the settings stay its own.
        let settings = get(addr, "/settings", "origin: http://10.0.0.2:8080\r\n").await;
        assert!(
            !settings.contains("access-control-allow-origin"),
            "{settings}"
        );
    }

    async fn raw(addr: std::net::SocketAddr, request: &str) -> String {
        let mut stream = TcpStream::connect(addr).await.unwrap();
        stream.write_all(request.as_bytes()).await.unwrap();
        let mut response = Vec::new();
        stream.read_to_end(&mut response).await.unwrap();
        String::from_utf8_lossy(&response).into_owned()
    }

    #[tokio::test]
    async fn before_the_first_frame_and_clip_the_pictures_say_so() {
        let addr = start(None, 9).await;
        let snapshot = get(addr, SNAPSHOT_PATH, "").await;
        assert!(
            snapshot.starts_with("HTTP/1.1 503") && snapshot.ends_with("no frame yet"),
            "{snapshot}"
        );
        let clip = get(addr, CLIP_PATH, "").await;
        assert!(
            clip.starts_with("HTTP/1.1 404") && clip.ends_with("no arrival clip yet"),
            "{clip}"
        );
        let picture = get(addr, ARRIVAL_PATH, "").await;
        assert!(picture.starts_with("HTTP/1.1 404"), "{picture}");
    }

    #[tokio::test]
    async fn settings_take_get_and_a_small_json_post_only() {
        let addr = start(None, 9).await;
        let put = raw(addr, "PUT /settings HTTP/1.1\r\nhost: cat.local\r\nconnection: close\r\ncontent-length: 2\r\n\r\n{}").await;
        assert!(put.starts_with("HTTP/1.1 405"), "{put}");
        // A name of 2000 characters is past the 1 KiB a settings body may be, so it is never parsed.
        let huge = format!(r#"{{"name": "{}"}}"#, "x".repeat(2000));
        let refused = post(addr, SETTINGS_PATH, "application/json", &huge).await;
        assert!(refused.starts_with("HTTP/1.1 400"), "{refused}");
    }

    #[tokio::test]
    async fn a_signalling_server_that_never_ends_its_head_gets_a_502_not_a_hang() {
        let upstream = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = upstream.local_addr().unwrap().port();
        tokio::spawn(async move {
            let (mut socket, _) = upstream.accept().await.unwrap();
            let mut head = [0u8; 1024];
            let _ = socket.read(&mut head).await;
            // A status line and then header bytes forever, never the blank line that ends them.
            socket
                .write_all(b"HTTP/1.1 101 Switching Protocols\r\n")
                .await
                .unwrap();
            let filler = vec![b'x'; 4096];
            while socket.write_all(&filler).await.is_ok() {}
        });
        let addr = start(None, port).await;
        let reply = get(
            addr,
            SIGNALLING_PATH,
            "upgrade: websocket\r\nconnection: upgrade\r\n",
        )
        .await;
        assert!(reply.starts_with("HTTP/1.1 502"), "{reply}");
    }

    #[tokio::test]
    async fn every_connection_probes_a_peer_that_went_quiet() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let _client = TcpStream::connect(addr).await.unwrap();
        let (accepted, _) = listener.accept().await.unwrap();
        let socket = socket2::SockRef::from(&accepted);
        assert!(!socket.keepalive().unwrap());
        keep_alive(&accepted);
        assert!(socket.keepalive().unwrap());
        #[cfg(target_os = "linux")]
        {
            assert_eq!(
                socket.tcp_keepalive_time().unwrap(),
                Duration::from_secs(60)
            );
            assert_eq!(
                socket.tcp_keepalive_interval().unwrap(),
                Duration::from_secs(10)
            );
        }
    }

    /// Rules that hold for every input, checked on random ones: what a request sends is the attacker's choice.
    mod properties {
        use super::*;
        use proptest::prelude::*;

        fn host(value: &str) -> Option<HeaderMap> {
            let mut headers = HeaderMap::new();
            headers.insert(header::HOST, HeaderValue::from_str(value).ok()?);
            Some(headers)
        }

        proptest! {
            #[test]
            fn a_served_range_lies_inside_the_file(value in "\\PC{0,40}", len in 0u64..10_000) {
                if let Range::Satisfiable(a, b) = byte_range(&value, len) {
                    prop_assert!(a <= b && b < len, "{value:?} on {len} bytes gave {a}-{b}");
                }
            }

            #[test]
            fn a_range_header_of_digits_and_dashes_never_overreaches(value in "bytes= ?[0-9]{0,22} ?- ?[0-9]{0,22}", len in 0u64..u64::MAX) {
                if let Range::Satisfiable(a, b) = byte_range(&value, len) {
                    prop_assert!(a <= b && b < len, "{value:?} on {len} bytes gave {a}-{b}");
                }
            }

            #[test]
            fn a_well_formed_range_is_served_as_asked(len in 1u64..1_000_000, a in 0u64..2_000_000, extra in 0u64..2_000_000) {
                let b = a + extra;
                let expected = if a < len { Range::Satisfiable(a, b.min(len - 1)) } else { Range::Unsatisfiable };
                prop_assert_eq!(byte_range(&format!("bytes={a}-{b}"), len), expected);
            }

            #[test]
            fn a_suffix_range_serves_the_last_bytes(len in 1u64..1_000_000, n in 1u64..2_000_000) {
                prop_assert_eq!(byte_range(&format!("bytes=-{n}"), len), Range::Satisfiable(len.saturating_sub(n), len - 1));
            }

            #[test]
            fn the_first_matching_key_wins_among_other_pairs(before in "([a-z]{1,5}=[a-z0-9]{0,5}&){0,4}", n: u64, after in "(&[a-z]{1,5}=[a-z0-9]{0,5}){0,4}") {
                // The key is upper case, which the noise never is.
                let query = format!("{before}T={n}{after}");
                prop_assert_eq!(query_u64(Some(&query), "T"), Some(n));
            }

            #[test]
            fn any_query_is_read_without_panic(query in "\\PC{0,60}", key in "[a-z]{1,3}") {
                let _ = query_u64(Some(&query), &key);
            }

            #[test]
            fn a_public_host_name_is_refused(label in "[a-z][a-z0-9-]{0,20}", tld in "(com|net|org|de|io|cat)", port in proptest::option::of(1u16..)) {
                let value = match port { Some(p) => format!("{label}.{tld}:{p}"), None => format!("{label}.{tld}") };
                let headers = host(&value).unwrap();
                prop_assert!(own_host(&headers, &[]).is_err(), "{value} passed");
                // Unless the owner named it.
                prop_assert!(own_host(&headers, &[format!("{label}.{tld}")]).is_ok(), "allowed {value} refused");
            }

            #[test]
            fn an_address_literal_is_the_board_itself(v4: [u8; 4], v6: [u16; 8], port: u16) {
                let v4 = std::net::Ipv4Addr::from(v4);
                let v6 = std::net::Ipv6Addr::from(v6);
                for value in [format!("{v4}"), format!("{v4}:{port}"), format!("[{v6}]"), format!("[{v6}]:{port}")] {
                    prop_assert!(own_host(&host(&value).unwrap(), &[]).is_ok(), "{value} refused");
                }
            }

            #[test]
            fn any_host_and_origin_are_judged_without_panic(host_value in "\\PC{0,60}", origin in "\\PC{0,60}") {
                let Some(mut headers) = host(&host_value) else { return Ok(()) };
                if let Ok(origin) = HeaderValue::from_str(&origin) {
                    headers.insert(header::ORIGIN, origin);
                }
                let _ = own_page(&headers, &[]);
            }
        }
    }
}
