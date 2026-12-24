//! Hosted Batch licence keys as API tokens.
//!
//! A Hosted Batch subscriber receives a `PGT1` licence key of kind `api` on the post-payment
//! `/claim` page. The API accepts that key as a Bearer token: the Ed25519 signature is checked
//! offline against Pagetree's public key, and the licence id must not be on the revocation list
//! the site publishes at `/api/licence/revoked` (refunds and ended subscriptions land there).

use crate::auth::AuthenticatedTenant;
use std::collections::HashSet;
use std::sync::{Arc, RwLock};
use std::time::Duration;

#[allow(dead_code)]
#[path = "../../cli/src/licence.rs"]
mod licence;

/// Where the site publishes revoked licence ids as `{"revoked":["<id>", …]}`.
pub const DEFAULT_REVOKED_URL: &str = "https://pagetree.dev/api/licence/revoked";

/// Verifies `PGT1` Hosted Batch keys and holds the latest revocation list.
#[derive(Clone, Debug)]
pub struct LicenceAuth {
    public_key: String,
    /// `None` until a list has been loaded.
    revoked: Arc<RwLock<Option<HashSet<String>>>>,
}

impl LicenceAuth {
    /// Keys signed by Pagetree's production licence key.
    pub fn production() -> Self {
        Self::with_public_key(licence::PUBLIC_KEY_B64URL)
    }

    /// Keys signed by the Ed25519 key whose public half is `public_key_b64url` (tests).
    pub fn with_public_key(public_key_b64url: &str) -> Self {
        Self {
            public_key: public_key_b64url.to_string(),
            revoked: Arc::new(RwLock::new(None)),
        }
    }

    /// Replace the revocation list.
    pub fn set_revoked<I: IntoIterator<Item = String>>(&self, ids: I) {
        if let Ok(mut set) = self.revoked.write() {
            *set = Some(ids.into_iter().collect());
        }
    }

    /// Whether these are the keys sold through the live payment links.
    pub fn is_production(&self) -> bool {
        self.public_key == licence::PUBLIC_KEY_B64URL
    }

    /// Whether a revocation list has been loaded since start-up.
    pub fn revocations_loaded(&self) -> bool {
        self.revoked.read().is_ok_and(|r| r.is_some())
    }

    /// The tenant for a valid, unrevoked Hosted Batch key; `None` for anything else.
    pub fn verify_token(&self, token: &str) -> Option<AuthenticatedTenant> {
        if !token.starts_with("PGT1.") {
            return None;
        }
        let info = licence::verify_with_key(token, &self.public_key).ok()?;
        if info.kind != "api" || info.id.is_empty() {
            return None;
        }
        let revoked = self
            .revoked
            .read()
            .ok()?
            .as_ref()
            .is_some_and(|ids| ids.contains(&info.id));
        (!revoked).then(|| AuthenticatedTenant {
            tenant_id: format!("licence:{}", info.id),
        })
    }

    /// Fetch the revocation list from `url` once. A failed fetch keeps the last list, so a brief
    /// site outage does not lock paying subscribers out.
    pub async fn refresh_revocations(&self, url: &str) {
        let url = url.to_string();
        match tokio::task::spawn_blocking(move || fetch_revoked(&url)).await {
            Ok(Ok(ids)) => self.set_revoked(ids),
            Ok(Err(e)) => eprintln!("pagetree-api revocation list refresh failed: {e}"),
            Err(e) => eprintln!("pagetree-api revocation list task failed: {e}"),
        }
    }

    /// Refresh the revocation list from `url` every `every`, starting after `first_delay`.
    pub fn spawn_revocation_refresh(&self, url: String, first_delay: Duration, every: Duration) {
        let this = self.clone();
        tokio::spawn(async move {
            tokio::time::sleep(first_delay).await;
            loop {
                this.refresh_revocations(&url).await;
                tokio::time::sleep(every).await;
            }
        });
    }
}

fn fetch_revoked(url: &str) -> Result<Vec<String>, String> {
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(10)))
        .build()
        .new_agent();
    let body = agent
        .get(url)
        .call()
        .map_err(|e| e.to_string())?
        .body_mut()
        .with_config()
        .limit(1 << 20)
        .read_to_string()
        .map_err(|e| e.to_string())?;
    parse_revoked(&body)
}

fn parse_revoked(body: &str) -> Result<Vec<String>, String> {
    let v: serde_json::Value = serde_json::from_str(body).map_err(|e| e.to_string())?;
    let list = v
        .get("revoked")
        .and_then(|r| r.as_array())
        .ok_or_else(|| "no revoked array".to_string())?;
    Ok(list
        .iter()
        .filter_map(|x| x.as_str().map(str::to_string))
        .collect())
}

#[cfg(test)]
mod auth_tests {
    use super::*;
    use base64::Engine;
    use ed25519_dalek::{Signer, SigningKey};

    fn b64(data: &[u8]) -> String {
        base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(data)
    }

    fn key(sk: &SigningKey, kind: &str, id: &str) -> String {
        let payload = format!(
            r#"{{"v":1,"p":"pagetree","k":"{kind}","id":"{id}","e":"a***@e***.com","iat":1790000000}}"#
        );
        let body = format!("PGT1.{}", b64(payload.as_bytes()));
        let sig = sk.sign(body.as_bytes());
        format!("{body}.{}", b64(&sig.to_bytes()))
    }

    #[test]
    fn accepts_only_unrevoked_hosted_batch_keys() {
        let sk = SigningKey::from_bytes(&[9u8; 32]);
        let auth = LicenceAuth::with_public_key(&b64(sk.verifying_key().as_bytes()));
        let api = key(&sk, "api", "lic123");
        assert_eq!(
            auth.verify_token(&api).map(|t| t.tenant_id),
            Some("licence:lic123".to_string())
        );
        // A workstation licence is not an API subscription.
        assert!(auth.verify_token(&key(&sk, "pro", "lic456")).is_none());
        // A key signed by someone else does not verify.
        let other = SigningKey::from_bytes(&[3u8; 32]);
        assert!(auth.verify_token(&key(&other, "api", "lic123")).is_none());
        // Revoked keys stop working.
        assert!(!auth.revocations_loaded());
        auth.set_revoked(["lic123".to_string()]);
        assert!(auth.revocations_loaded());
        assert!(auth.verify_token(&api).is_none());
    }

    #[test]
    fn parses_the_published_revocation_list() {
        assert_eq!(
            parse_revoked(r#"{"revoked":["a","b"]}"#).unwrap(),
            vec!["a".to_string(), "b".to_string()]
        );
        assert!(parse_revoked("{}").is_err());
    }

    #[test]
    fn production_key_is_the_published_one() {
        let auth = LicenceAuth::production();
        assert_eq!(
            auth.public_key,
            "PMH7KfwNVcx-f5tavAbzZ32DUq8sKzDn8POgMaAikK8"
        );
    }
}
