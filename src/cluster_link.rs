//! The encrypted link a loken node with a cluster secret takes its peer calls on.
//!
//! Such a node answers `426` to a peer call in clear.
//! lokpit opens a link to the HTTP port of the node and sends its signed calls on it as HTTP/2.
//! It keeps 1 link per node and opens it again once it closes.
//!
//! | Step | Bytes |
//! |---|---|
//! | to the node | [`MAGIC`], then the byte of the call purpose |
//! | to the node | the first handshake message of [`crate::noise`] |
//! | from the node | the second handshake message, or an empty message when it holds another secret |
//! | both ways | the HTTP/2 connection, cut into sealed messages |
//!
//! Every message is a 2-byte big-endian length followed by the message.
//! The handshake binds [`MAGIC`] and the purpose byte as its prologue.
//! After the handshake, each direction has its own key and its own counter from 0.

use std::collections::HashMap;
use std::future::Future;
use std::io;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::task::{Context, Poll};

use hyper::body::{Body, Bytes, Frame, Incoming, SizeHint};
use hyper::client::conn::http2::SendRequest;
use hyper_util::rt::{TokioExecutor, TokioIo};
use tokio::io::{AsyncReadExt, AsyncWriteExt, DuplexStream};

use crate::noise::{Handshake, Transport, TAG};

/// The first bytes of a link, a version included.
pub const MAGIC: [u8; 8] = *b"LOKENLK1";

/// The purpose byte of a link that carries the calls of its opener.
const CALL: u8 = b'c';

/// The longest message: the most a 2-byte length counts.
const MAX_MESSAGE: usize = u16::MAX as usize;

/// The most plaintext one message carries.
const MAX_PLAINTEXT: usize = MAX_MESSAGE - TAG;

/// The bytes of a key the link takes.
pub const KEY_LEN: usize = 32;

/// The bytes a link opens with, and the prologue its handshake binds.
fn prologue() -> [u8; MAGIC.len() + 1] {
    let mut p = [0u8; MAGIC.len() + 1];
    p[..MAGIC.len()].copy_from_slice(&MAGIC);
    p[MAGIC.len()] = CALL;
    p
}

/// The message of a node that closed the link during its handshake.
const CLOSED: &str = "the peer closed the link during the handshake: \
    it runs a version without the encrypted cluster link, or holds another cluster secret";

/// The message of a node that answered the link with a plain HTTP response.
const IN_CLEAR: &str = "the peer answered in clear HTTP: it runs a version without the \
    encrypted cluster link, or has no cluster secret";

/// The message of a node that refused the handshake.
const OTHER_SECRET: &str = "the peer refused the link: it holds another cluster secret";

/// The message of a node whose answer does not decrypt under the key of this process.
const NOT_HELD: &str = "the peer does not hold the cluster secret";

/// The message of a node whose answer has another length than a handshake message.
const OTHER_VERSION: &str =
    "the peer does not speak this encrypted cluster link: it runs another version";

fn refused(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, why.to_string())
}

fn broken(why: impl std::fmt::Debug) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, format!("{why:?}"))
}

fn invalid(why: impl std::fmt::Display) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, why.to_string())
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// The error of a read that failed during a handshake, with what it means for the node.
fn handshake_error(e: io::Error) -> io::Error {
    match e.kind() {
        io::ErrorKind::UnexpectedEof | io::ErrorKind::ConnectionReset => refused(CLOSED),
        _ => e,
    }
}

/// Append `msg` to `out` behind its 2-byte length.
fn frame(out: &mut Vec<u8>, msg: &[u8]) -> io::Result<()> {
    let len = u16::try_from(msg.len()).map_err(|_| invalid("a message is too long"))?;
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(msg);
    Ok(())
}

/// Connect to `authority` and open a link under `key`.
async fn open(authority: &str, key: [u8; KEY_LEN]) -> io::Result<DuplexStream> {
    let mut tcp = tokio::net::TcpStream::connect(authority).await?;
    tcp.set_nodelay(true)?;
    let mut handshake = Handshake::with_prologue(true, key, rand::random(), &prologue());
    let first = handshake.write_message(&[]).map_err(broken)?;
    let mut hello = prologue().to_vec();
    frame(&mut hello, &first)?;
    tcp.write_all(&hello).await?;
    let mut len = [0u8; 2];
    tcp.read_exact(&mut len).await.map_err(handshake_error)?;
    if &len == b"HT" {
        return Err(refused(IN_CLEAR));
    }
    let n = u16::from_be_bytes(len) as usize;
    if n == 0 {
        return Err(refused(OTHER_SECRET));
    }
    // Both handshake messages carry an ephemeral key and the tag of an empty payload.
    if n != first.len() {
        return Err(refused(OTHER_VERSION));
    }
    let mut second = vec![0u8; n];
    tcp.read_exact(&mut second).await.map_err(handshake_error)?;
    handshake
        .read_message(&second)
        .map_err(|_| refused(NOT_HELD))?;
    let transport = handshake.into_transport().map_err(broken)?;
    Ok(pump(tcp, transport))
}

/// The plaintext end of the link `transport` opened on `tcp`.
/// 2 tasks seal what is written to it and open what arrives.
/// A message that fails its authentication closes the link.
fn pump(tcp: tokio::net::TcpStream, transport: Transport) -> DuplexStream {
    // MEMORY: bounded by one message in each direction.
    let (app, link) = tokio::io::duplex(MAX_MESSAGE);
    let (mut from_net, mut to_net) = tcp.into_split();
    let (mut from_app, mut to_app) = tokio::io::split(link);
    let transport = Arc::new(transport);
    let keys = transport.clone();
    let inbound = tokio::spawn(async move {
        // MEMORY: bounded by one message, whose length is 2 bytes.
        let mut buf = vec![0u8; MAX_MESSAGE];
        let mut len = [0u8; 2];
        // The counter `u64::MAX` is reserved by the framework.
        let mut n = 0u64;
        while n < u64::MAX && from_net.read_exact(&mut len).await.is_ok() {
            let size = u16::from_be_bytes(len) as usize;
            if from_net.read_exact(&mut buf[..size]).await.is_err() {
                break;
            }
            let Ok(plain) = keys.open(n, &buf[..size]) else {
                break;
            };
            n += 1;
            if to_app.write_all(&plain).await.is_err() {
                break;
            }
        }
        let _ = to_app.shutdown().await;
    });
    tokio::spawn(async move {
        // MEMORY: bounded by one message.
        let mut plain = vec![0u8; MAX_PLAINTEXT];
        let mut out = Vec::with_capacity(MAX_MESSAGE + 2);
        let mut n = 0u64;
        while n < u64::MAX {
            let read = match from_app.read(&mut plain).await {
                Ok(0) | Err(_) => break,
                Ok(read) => read,
            };
            out.clear();
            if frame(&mut out, &transport.seal(n, &plain[..read])).is_err()
                || to_net.write_all(&out).await.is_err()
            {
                break;
            }
            n += 1;
        }
        let _ = to_net.shutdown().await;
        inbound.abort();
    });
    app
}

type Sender = SendRequest<reqwest::Body>;

/// An HTTP/2 client on the link `io`.
async fn client(io: DuplexStream) -> io::Result<Sender> {
    let (sender, conn) =
        hyper::client::conn::http2::handshake(TokioExecutor::new(), TokioIo::new(io))
            .await
            .map_err(io::Error::other)?;
    tokio::spawn(conn);
    Ok(sender)
}

/// The `host:port` a URL connects to.
fn authority(url: &reqwest::Url) -> io::Result<String> {
    let host = url
        .host_str()
        .ok_or_else(|| invalid(format!("{url} names no host")))?;
    let port = url
        .port_or_known_default()
        .ok_or_else(|| invalid(format!("{url} names no port")))?;
    Ok(format!("{}:{port}", host.to_ascii_lowercase()))
}

type Pool = Mutex<HashMap<(String, [u8; KEY_LEN]), Sender>>;

/// The open links of this process, by authority and key.
fn pool() -> &'static Pool {
    static POOL: OnceLock<Pool> = OnceLock::new();
    POOL.get_or_init(Default::default)
}

/// Send `http` to `authority`: on the link already open, or on a new one.
/// A request the open link could not take goes on a new link.
async fn exchange(
    authority: &str,
    key: [u8; KEY_LEN],
    http: hyper::Request<reqwest::Body>,
) -> io::Result<hyper::Response<Incoming>> {
    let slot = (authority.to_string(), key);
    let pooled = lock(pool()).get(&slot).cloned();
    let http = match pooled {
        Some(mut sender) if !sender.is_closed() => match sender.try_send_request(http).await {
            Ok(answer) => return Ok(answer),
            Err(mut e) => match e.take_message() {
                Some(http) => http,
                None => return Err(io::Error::other(e.into_error())),
            },
        },
        _ => http,
    };
    let mut sender = client(open(authority, key).await?).await?;
    lock(pool()).insert(slot, sender.clone());
    sender.send_request(http).await.map_err(io::Error::other)
}

fn timed_out(authority: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::TimedOut,
        format!("{authority}: no answer before the deadline of the call"),
    )
}

/// A response body that fails once the deadline of its call passes.
struct Deadline {
    body: Incoming,
    sleep: Option<Pin<Box<tokio::time::Sleep>>>,
}

impl Body for Deadline {
    type Data = Bytes;
    type Error = Box<dyn std::error::Error + Send + Sync>;

    fn poll_frame(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
    ) -> Poll<Option<Result<Frame<Bytes>, Self::Error>>> {
        let this = self.get_mut();
        if let Some(sleep) = this.sleep.as_mut() {
            if sleep.as_mut().poll(cx).is_ready() {
                return Poll::Ready(Some(Err(Box::new(timed_out("the peer")))));
            }
        }
        Pin::new(&mut this.body).poll_frame(cx).map_err(Into::into)
    }

    fn is_end_stream(&self) -> bool {
        self.body.is_end_stream()
    }

    fn size_hint(&self) -> SizeHint {
        self.body.size_hint()
    }
}

/// Send `request` to its node over a link under `key`.
/// The timeout of the request bounds the link, the answer and its body.
pub async fn execute(
    key: &[u8; KEY_LEN],
    request: reqwest::Request,
) -> io::Result<reqwest::Response> {
    let deadline = request.timeout().map(|t| tokio::time::Instant::now() + *t);
    let authority = authority(request.url())?;
    let mut http = hyper::Request::try_from(request).map_err(io::Error::other)?;
    *http.version_mut() = hyper::Version::HTTP_2;
    let sent = exchange(&authority, *key, http);
    let answer = match deadline {
        Some(d) => tokio::time::timeout_at(d, sent)
            .await
            .map_err(|_| timed_out(&authority))??,
        None => sent.await?,
    };
    let (parts, body) = answer.into_parts();
    let body = Deadline {
        body,
        sleep: deadline.map(|d| Box::pin(tokio::time::sleep_until(d))),
    };
    Ok(reqwest::Response::from(hyper::Response::from_parts(
        parts,
        reqwest::Body::wrap(body),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cluster_auth::{send_with, ClusterAuth, Secret, HEADER};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    fn auth(secret: &str) -> ClusterAuth {
        ClusterAuth::new("prod", &Secret::new(secret.to_string()).expect("not empty"))
    }

    /// A node with a secret, on loopback, that takes calls only on the link.
    struct Node {
        url: String,
        /// The links it accepted.
        links: Arc<AtomicUsize>,
        /// The tasks that serve its open links.
        held: Arc<Mutex<Vec<tokio::task::JoinHandle<()>>>>,
    }

    /// Answer the link opened on `tcp` as a node under `key` does.
    async fn answer(
        mut tcp: tokio::net::TcpStream,
        key: [u8; KEY_LEN],
    ) -> io::Result<DuplexStream> {
        let mut head = prologue();
        tcp.read_exact(&mut head).await?;
        assert_eq!(head, prologue(), "a link opens with its magic and purpose");
        let mut len = [0u8; 2];
        tcp.read_exact(&mut len).await?;
        let mut first = vec![0u8; u16::from_be_bytes(len) as usize];
        tcp.read_exact(&mut first).await?;
        let mut handshake = Handshake::with_prologue(false, key, rand::random(), &head);
        if handshake.read_message(&first).is_err() {
            tcp.write_all(&[0, 0]).await?;
            return Err(refused(NOT_HELD));
        }
        let second = handshake.write_message(&[]).map_err(broken)?;
        let mut out = Vec::new();
        frame(&mut out, &second)?;
        tcp.write_all(&out).await?;
        Ok(pump(tcp, handshake.into_transport().map_err(broken)?))
    }

    /// The answer of the node to a call: its state when the call carries a valid signature.
    async fn state(
        request: hyper::Request<Incoming>,
        auth: Arc<ClusterAuth>,
    ) -> Result<hyper::Response<String>, std::convert::Infallible> {
        let signed = request
            .headers()
            .get(HEADER)
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);
        let valid = signed.as_deref().is_some_and(|value| {
            let mut parts = value.split('.');
            let time = parts.next().and_then(|t| t.parse::<u64>().ok());
            let nonce = parts
                .next()
                .and_then(|n| hex::decode(n).ok())
                .and_then(|n| <[u8; 32]>::try_from(n).ok());
            let (Some(time), Some(nonce)) = (time, nonce) else {
                return false;
            };
            let path = request
                .uri()
                .path_and_query()
                .map(|p| p.as_str())
                .unwrap_or("/");
            let method = request.method().as_str();
            auth.sign_with(method, path, "", b"", time, &nonce) == value
        });
        let on_http2 = request.version() == hyper::Version::HTTP_2;
        let (status, body) = match (on_http2, valid) {
            (true, true) => (200, r#"{"node_id":"b"}"#),
            _ => (401, r#"{"error":"unsigned"}"#),
        };
        Ok(hyper::Response::builder()
            .status(status)
            .header("content-type", "application/json")
            .body(body.to_string())
            .expect("a response"))
    }

    async fn node(secret: &str) -> Node {
        let key = *auth(secret).link_key();
        let verifier = Arc::new(auth(secret));
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let links = Arc::new(AtomicUsize::new(0));
        let held = Arc::new(Mutex::new(Vec::new()));
        let (count, tasks) = (links.clone(), held.clone());
        tokio::spawn(async move {
            while let Ok((tcp, _)) = listener.accept().await {
                let verifier = verifier.clone();
                let count = count.clone();
                let task = tokio::spawn(async move {
                    let Ok(io) = answer(tcp, key).await else {
                        return;
                    };
                    count.fetch_add(1, Ordering::SeqCst);
                    let service =
                        hyper::service::service_fn(move |request| state(request, verifier.clone()));
                    let _ = hyper::server::conn::http2::Builder::new(TokioExecutor::new())
                        .serve_connection(TokioIo::new(io), service)
                        .await;
                });
                lock(&tasks).push(task);
            }
        });
        Node { url, links, held }
    }

    /// A node that answers every request in plain HTTP/1.1 and records what it received.
    async fn plain_node() -> (String, Arc<Mutex<Vec<String>>>) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let record = seen.clone();
        tokio::spawn(async move {
            while let Ok((mut tcp, _)) = listener.accept().await {
                let record = record.clone();
                tokio::spawn(async move {
                    let mut buf = [0u8; 2048];
                    let n = tcp.read(&mut buf).await.unwrap_or(0);
                    lock(&record).push(String::from_utf8_lossy(&buf[..n]).to_lowercase());
                    let body = r#"{"node_id":"a"}"#;
                    let answer = format!(
                        "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\n\
                         content-length: {}\r\nconnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = tcp.write_all(answer.as_bytes()).await;
                });
            }
        });
        (url, seen)
    }

    fn get(url: &str) -> reqwest::RequestBuilder {
        reqwest::Client::new()
            .get(format!("{url}/api/cluster/state"))
            .timeout(Duration::from_secs(5))
    }

    async fn node_id(answer: reqwest::Response) -> String {
        assert_eq!(answer.status(), reqwest::StatusCode::OK);
        let body: serde_json::Value = answer.json().await.unwrap();
        body["node_id"].as_str().unwrap_or_default().to_string()
    }

    /// A signed state poll crosses the link, and the next poll takes the same link.
    /// Once the node closes the link, the next poll opens another.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_signed_state_poll_crosses_one_link_per_node() {
        let node = node("s").await;
        let secret = auth("s");
        for _ in 0..2 {
            let answer = send_with(get(&node.url), Some(&secret)).await.unwrap();
            assert_eq!(node_id(answer).await, "b");
        }
        assert_eq!(node.links.load(Ordering::SeqCst), 1);

        for task in lock(&node.held).drain(..) {
            task.abort();
        }
        let slot = (
            authority(&reqwest::Url::parse(&node.url).unwrap()).unwrap(),
            *secret.link_key(),
        );
        let started = std::time::Instant::now();
        while lock(pool()).get(&slot).is_some_and(|s| !s.is_closed()) {
            assert!(
                started.elapsed() < Duration::from_secs(5),
                "the link stays open"
            );
            tokio::task::yield_now().await;
        }
        let answer = send_with(get(&node.url), Some(&secret)).await.unwrap();
        assert_eq!(node_id(answer).await, "b");
        assert_eq!(node.links.load(Ordering::SeqCst), 2);
    }

    /// A link under another secret is refused, and the error says so.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_link_of_another_secret_is_refused() {
        let node = node("s").await;
        let err = send_with(get(&node.url), Some(&auth("t")))
            .await
            .unwrap_err();
        assert!(err.to_string().contains("another cluster secret"), "{err}");
        assert_eq!(node.links.load(Ordering::SeqCst), 0);
    }

    /// A node that answers in clear while lokpit holds a secret is named.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_node_that_answers_in_clear_is_named() {
        let (url, _) = plain_node().await;
        let err = send_with(get(&url), Some(&auth("s"))).await.unwrap_err();
        assert!(err.to_string().contains("in clear HTTP"), "{err}");
    }

    /// Without a secret, a state poll goes in plain HTTP and unsigned.
    /// With one, a call off the cluster routes goes in plain HTTP too.
    #[tokio::test(flavor = "multi_thread")]
    async fn a_node_without_a_secret_is_polled_in_plain_http() {
        let (url, seen) = plain_node().await;
        let answer = send_with(get(&url), None).await.unwrap();
        assert_eq!(node_id(answer).await, "a");
        let health = reqwest::Client::new().get(format!("{url}/health"));
        let answer = send_with(health, Some(&auth("s"))).await.unwrap();
        assert_eq!(node_id(answer).await, "a");
        let seen = lock(&seen);
        assert!(
            seen[0].starts_with("get /api/cluster/state "),
            "{}",
            seen[0]
        );
        assert!(seen[1].starts_with("get /health "), "{}", seen[1]);
        assert!(seen.iter().all(|s| !s.contains(HEADER)), "{seen:?}");
    }
}
