//! The signature a loken node checks on a call between nodes.
//!
//! A node with a cluster `secret` answers 426 to a call in clear on a cluster route.
//! It answers 401 to such a call without a valid signature.
//! lokpit sends those calls on the encrypted link of [`crate::cluster_link`] and signs them the
//! way a node does, with the secret of the node's configuration file.
//!
//! Each key is the SHA-256 of its purpose, the cluster name and the secret.
//! The call key signs the calls.
//! The link key is the pre-shared key of the encrypted link.
//! The header `x-loken-cluster-auth` holds `<time ms>.<nonce hex>.<tag hex>`.
//! The tag is the HMAC-SHA256 under the call key of 6 lines, each ended by a newline:
//! the method, the path with its query, the `x-loken-forwarded` value, the hex SHA-256 of the body,
//! the time and the nonce hex.

use std::sync::{Arc, OnceLock};

use hmac::{Hmac, Mac};
use sha2::{Digest, Sha256};

type HmacSha256 = Hmac<Sha256>;

/// The header that carries the proof of a call.
pub const HEADER: &str = "x-loken-cluster-auth";

/// The size of a key, a tag and a nonce: the SHA-256 output size.
const LEN: usize = 32;

/// The cluster name a node uses when its configuration gives none.
pub const DEFAULT_CLUSTER: &str = "default";

/// The routes only nodes call, and that a node with a secret refuses unsigned.
const PEER_ROUTES: [&str; 7] = [
    "/api/cluster/state",
    "/api/cluster/prefix",
    "/api/cluster/measure",
    "/api/cluster/prefill",
    "/api/cluster/manifest",
    "/api/cluster/blobs",
    "/api/pipeline/tail",
];

/// Whether `path` is a route that a node guards.
pub fn is_peer_route(path: &str) -> bool {
    PEER_ROUTES.iter().any(|route| {
        path.strip_prefix(route)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    })
}

/// A cluster secret.
/// Its debug form does not show it.
#[derive(Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(transparent)]
pub struct Secret(String);

impl Secret {
    /// The secret, `None` when it is empty.
    pub fn new(value: String) -> Option<Self> {
        (!value.is_empty()).then_some(Self(value))
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(..)")
    }
}

/// A configuration file that holds the cluster secret and that others can read.
#[derive(Debug)]
pub struct ExposedSecret(pub std::path::PathBuf);

impl std::fmt::Display for ExposedSecret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} holds the cluster secret and is readable by others; run `chmod 600 {}`",
            self.0.display(),
            self.0.display()
        )
    }
}

impl std::error::Error for ExposedSecret {}

/// Whether others than the owner may read the file at `path`.
#[cfg(unix)]
pub fn readable_by_others(path: &std::path::Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path)
        .map(|m| m.permissions().mode() & 0o077 != 0)
        .unwrap_or(false)
}

#[cfg(not(unix))]
pub fn readable_by_others(_path: &std::path::Path) -> bool {
    false
}

/// The keys of one cluster.
pub struct ClusterAuth {
    call: [u8; LEN],
    link: [u8; LEN],
}

impl std::fmt::Debug for ClusterAuth {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ClusterAuth").finish_non_exhaustive()
    }
}

static INSTALLED: OnceLock<Arc<ClusterAuth>> = OnceLock::new();

/// Make `auth` the key every call of this process is signed with.
/// The first call wins.
pub fn install(auth: ClusterAuth) {
    let _ = INSTALLED.set(Arc::new(auth));
}

fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// The key of `purpose` for `secret` in the cluster `cluster`.
fn derive(purpose: &[u8], cluster: &str, secret: &Secret) -> [u8; LEN] {
    let mut hash = Sha256::new();
    hash.update(purpose);
    for part in [cluster.as_bytes(), secret.0.as_bytes()] {
        hash.update((part.len() as u64).to_be_bytes());
        hash.update(part);
    }
    hash.finalize().into()
}

impl ClusterAuth {
    /// The keys of `secret` for the cluster `cluster`.
    pub fn new(cluster: &str, secret: &Secret) -> Self {
        Self {
            call: derive(b"loken cluster call", cluster, secret),
            link: derive(b"loken cluster link", cluster, secret),
        }
    }

    /// The pre-shared key of the encrypted link.
    pub fn link_key(&self) -> &[u8; LEN] {
        &self.link
    }

    /// The value of [`HEADER`] for a call of `method` on `path` with `body`.
    /// `path` holds the query.
    /// `forwarded` is the value of `x-loken-forwarded` the call carries, empty without one.
    pub fn sign_with(
        &self,
        method: &str,
        path: &str,
        forwarded: &str,
        body: &[u8],
        time_ms: u64,
        nonce: &[u8; LEN],
    ) -> String {
        let digest = hex::encode(Sha256::digest(body));
        let mut mac =
            <HmacSha256 as Mac>::new_from_slice(&self.call).expect("HMAC takes any key length");
        for part in [
            method.as_bytes(),
            path.as_bytes(),
            forwarded.as_bytes(),
            digest.as_bytes(),
            time_ms.to_string().as_bytes(),
            hex::encode(nonce).as_bytes(),
        ] {
            mac.update(part);
            mac.update(b"\n");
        }
        let tag = mac.finalize().into_bytes();
        format!("{time_ms}.{}.{}", hex::encode(nonce), hex::encode(tag))
    }

    /// Add [`HEADER`] to `request`, signed over what it carries.
    fn sign_request(&self, request: &mut reqwest::Request) {
        let url = request.url();
        let path = match url.query() {
            Some(q) => format!("{}?{q}", url.path()),
            None => url.path().to_string(),
        };
        let body = request
            .body()
            .and_then(|b| b.as_bytes())
            .unwrap_or_default();
        let nonce: [u8; LEN] = rand::random();
        let value = self.sign_with(request.method().as_str(), &path, "", body, now_ms(), &nonce);
        if let Ok(v) = reqwest::header::HeaderValue::from_str(&value) {
            request.headers_mut().insert(HEADER, v);
        }
    }
}

/// Why a call to a node failed.
#[derive(Debug)]
pub enum SendError {
    /// The HTTP request failed.
    Request(reqwest::Error),
    /// The encrypted link failed.
    Link(std::io::Error),
}

impl std::fmt::Display for SendError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SendError::Request(e) => e.fmt(f),
            SendError::Link(e) => write!(f, "encrypted cluster link: {e}"),
        }
    }
}

impl std::error::Error for SendError {}

impl From<reqwest::Error> for SendError {
    fn from(e: reqwest::Error) -> Self {
        SendError::Request(e)
    }
}

/// Send `builder` with the key of this process, see [`send_with`].
pub async fn send(builder: reqwest::RequestBuilder) -> Result<reqwest::Response, SendError> {
    send_with(builder, INSTALLED.get().map(|a| &**a)).await
}

/// Send `builder`.
/// A call to a cluster route goes signed on the encrypted link when `auth` is set.
/// Any other call goes in plain HTTP.
pub async fn send_with(
    builder: reqwest::RequestBuilder,
    auth: Option<&ClusterAuth>,
) -> Result<reqwest::Response, SendError> {
    let (client, request) = builder.build_split();
    let mut request = request?;
    let Some(auth) = auth.filter(|_| is_peer_route(request.url().path())) else {
        return Ok(client.execute(request).await?);
    };
    auth.sign_request(&mut request);
    crate::cluster_link::execute(auth.link_key(), request)
        .await
        .map_err(SendError::Link)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secret(s: &str) -> Secret {
        Secret::new(s.to_string()).expect("not empty")
    }

    const NONCE: [u8; LEN] = {
        let mut n = [0u8; LEN];
        let mut i = 0;
        while i < LEN {
            n[i] = i as u8;
            i += 1;
        }
        n
    };

    /// The scheme restated from its description, with the HMAC taken directly.
    #[test]
    fn the_header_matches_an_independent_statement_of_the_scheme() {
        let key = {
            let mut h = Sha256::new();
            h.update(b"loken cluster call");
            for p in [&b"prod"[..], &b"s3cret"[..]] {
                h.update((p.len() as u64).to_be_bytes());
                h.update(p);
            }
            h.finalize()
        };
        let signed = format!(
            "POST\n/api/cluster/prefix?a=b\n1\n{}\n1700000000000\n{}\n",
            hex::encode(Sha256::digest(b"{}")),
            hex::encode(NONCE)
        );
        let mut mac = HmacSha256::new_from_slice(&key).unwrap();
        mac.update(signed.as_bytes());
        let expected = format!(
            "1700000000000.{}.{}",
            hex::encode(NONCE),
            hex::encode(mac.finalize().into_bytes())
        );
        let got = ClusterAuth::new("prod", &secret("s3cret")).sign_with(
            "POST",
            "/api/cluster/prefix?a=b",
            "1",
            b"{}",
            1_700_000_000_000,
            &NONCE,
        );
        assert_eq!(got, expected);
    }

    /// The header loken accepts for fixed inputs.
    /// loken checks the same header in its own tests.
    #[test]
    fn the_header_matches_the_value_computed_for_loken() {
        let got = ClusterAuth::new("prod", &secret("s3cret")).sign_with(
            "GET",
            "/api/cluster/state?x=1",
            "",
            b"",
            1_700_000_000_000,
            &NONCE,
        );
        assert_eq!(
            got,
            "1700000000000.000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f.\
             66496041b8a8326f5ff9cd7a727987f78561b61ffdc17f5c7c09014a639809ab"
        );
    }

    #[test]
    fn each_cluster_and_secret_has_its_own_key() {
        let sign = |c: &str, s: &str| {
            ClusterAuth::new(c, &secret(s)).sign_with("GET", "/", "", b"", 1, &NONCE)
        };
        assert_ne!(sign("prod", "a"), sign("dev", "a"));
        assert_ne!(sign("prod", "a"), sign("prod", "b"));
    }

    #[test]
    fn only_the_routes_between_nodes_are_signed() {
        for route in [
            "/api/cluster/state",
            "/api/cluster/blobs/sha256:00",
            "/api/pipeline/tail",
        ] {
            assert!(is_peer_route(route), "{route}");
        }
        for route in [
            "/health",
            "/api/cluster/peers",
            "/api/cluster/statex",
            "/api/layer_perf",
        ] {
            assert!(!is_peer_route(route), "{route}");
        }
    }

    #[test]
    fn the_debug_forms_hide_the_secret() {
        let s = secret("hunter2");
        assert!(!format!("{s:?}").contains("hunter2"));
        assert!(!format!("{:?}", ClusterAuth::new("prod", &s)).contains("hunter2"));
    }

    /// The link key restated from its description.
    #[test]
    fn the_link_key_matches_an_independent_statement() {
        let mut h = Sha256::new();
        h.update(b"loken cluster link");
        for p in [&b"prod"[..], &b"s3cret"[..]] {
            h.update((p.len() as u64).to_be_bytes());
            h.update(p);
        }
        let expected: [u8; LEN] = h.finalize().into();
        let auth = ClusterAuth::new("prod", &secret("s3cret"));
        assert_eq!(auth.link_key(), &expected);
        assert_ne!(auth.link_key(), &auth.call);
    }
}
