//! Bearer-token authentication with constant-time SHA-256 verification.
//!
//! Raw tokens are never retained in memory, logged, or echoed.

use sha2::{Digest, Sha256};
use std::fmt;

/// An authenticated tenant identity extracted from a validated Bearer token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AuthenticatedTenant {
    pub tenant_id: String,
}

#[derive(Clone)]
struct KeyEntry {
    tenant_id: String,
    token_sha256: [u8; 32],
}

/// In-memory store of hashed tenant API keys loaded from `PAGETREE_API_KEYS`.
#[derive(Clone, Default)]
pub struct ApiKeyStore {
    entries: Vec<KeyEntry>,
}

impl fmt::Debug for ApiKeyStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ApiKeyStore")
            .field("configured_keys", &self.entries.len())
            .finish()
    }
}

impl ApiKeyStore {
    /// Parse `PAGETREE_API_KEYS` formatted as `tenant_a:secret_a,tenant_b:secret_b`.
    ///
    /// Invalid or empty entries are ignored; secrets are immediately hashed with SHA-256.
    pub fn from_env_str(raw: &str) -> Self {
        let mut entries = Vec::new();
        for pair in raw.split(',') {
            let trimmed = pair.trim();
            if trimmed.is_empty() {
                continue;
            }
            let Some((tenant, secret)) = trimmed.split_once(':') else {
                continue;
            };
            let tenant_id = tenant.trim();
            let secret_val = secret.trim();
            if tenant_id.is_empty() || secret_val.is_empty() {
                continue;
            }
            entries.push(KeyEntry {
                tenant_id: tenant_id.to_string(),
                token_sha256: sha256_bytes(secret_val.as_bytes()),
            });
        }
        Self { entries }
    }

    /// Construct from explicit `(tenant_id, secret)` pairs (handy for tests).
    pub fn from_pairs<I, T, S>(pairs: I) -> Self
    where
        I: IntoIterator<Item = (T, S)>,
        T: Into<String>,
        S: AsRef<str>,
    {
        let entries = pairs
            .into_iter()
            .filter_map(|(t, s)| {
                let tenant_id = t.into();
                let secret = s.as_ref();
                if tenant_id.trim().is_empty() || secret.is_empty() {
                    return None;
                }
                Some(KeyEntry {
                    tenant_id,
                    token_sha256: sha256_bytes(secret.as_bytes()),
                })
            })
            .collect();
        Self { entries }
    }

    /// Number of configured tenant keys.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// True if no keys are configured (fail-closed: all `/v1/*` requests return 401).
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Verify a raw Bearer token in constant time over every configured digest.
    pub fn verify_token(&self, token: &str) -> Option<AuthenticatedTenant> {
        if token.is_empty() || self.entries.is_empty() {
            return None;
        }
        let candidate = sha256_bytes(token.as_bytes());
        let mut matched: Option<usize> = None;
        for (idx, entry) in self.entries.iter().enumerate() {
            if constant_time_eq_32(&candidate, &entry.token_sha256) {
                matched = Some(idx);
            }
        }
        matched.map(|idx| AuthenticatedTenant {
            tenant_id: self.entries[idx].tenant_id.clone(),
        })
    }

    /// Extract and verify `Authorization: Bearer <token>` from an HTTP header value.
    pub fn verify_auth_header(&self, header_value: Option<&str>) -> Option<AuthenticatedTenant> {
        let raw = header_value?.trim();
        let token = raw.strip_prefix("Bearer ")?.trim();
        self.verify_token(token)
    }
}

fn sha256_bytes(data: &[u8]) -> [u8; 32] {
    let digest = Sha256::digest(data);
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

/// Constant-time 32-byte equality comparison.
fn constant_time_eq_32(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut diff: u8 = 0;
    for i in 0..32 {
        diff |= a[i] ^ b[i];
    }
    std::hint::black_box(diff) == 0
}
