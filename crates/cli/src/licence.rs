//! Offline Ed25519 licence verification (`PGT1.<base64url(JSON)>.<base64url(sig)>`).
//!
//! Matches the Cloudflare Worker issuer (`site/src/licence.js`) and browser verifier
//! (`web/licence.js`). Nothing phones home.

use ed25519_dalek::{Signature, Verifier, VerifyingKey};

pub const PREFIX: &str = "PGT1";
pub const PUBLIC_KEY_B64URL: &str = "PMH7KfwNVcx-f5tavAbzZ32DUq8sKzDn8POgMaAikK8";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LicenceInfo {
    pub kind: String,
    pub id: String,
    pub email_masked: String,
    pub iat: u64,
}

fn b64url_decode(input: &str) -> Option<Vec<u8>> {
    fn val(b: u8) -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'-' | b'+' => Some(62),
            b'_' | b'/' => Some(63),
            _ => None,
        }
    }
    let clean: Vec<u8> = input.bytes().filter(|&b| b != b'=').collect();
    if clean.len() % 4 == 1 {
        return None;
    }
    let mut out = Vec::with_capacity(clean.len() * 3 / 4);
    for chunk in clean.chunks(4) {
        let a = val(chunk[0])?;
        let b = val(*chunk.get(1)?)?;
        out.push((a << 2) | (b >> 4));
        if let Some(&c_raw) = chunk.get(2) {
            let c = val(c_raw)?;
            out.push((b << 4) | (c >> 2));
            if let Some(&d_raw) = chunk.get(3) {
                let d = val(d_raw)?;
                out.push((c << 6) | d);
            }
        }
    }
    Some(out)
}

fn clean_key(raw: &str) -> String {
    raw.chars()
        .filter(|c| !c.is_whitespace() && !matches!(c, '"' | '\'' | '<' | '>'))
        .collect()
}

fn json_string_field(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\":\"");
    let start = json.find(&needle)? + needle.len();
    let rest = &json[start..];
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => out.push(chars.next()?),
            '"' => return Some(out),
            other => out.push(other),
        }
    }
    None
}

fn json_u64_field(json: &str, key: &str) -> Option<u64> {
    let needle = format!("\"{key}\":");
    let start = json.find(&needle)? + needle.len();
    let rest = json[start..].trim_start();
    let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

/// Verify a Pagetree Ed25519 licence key against `public_key_b64url`.
pub fn verify_with_key(raw: &str, public_key_b64url: &str) -> Result<LicenceInfo, String> {
    let cleaned = clean_key(raw);
    let parts: Vec<&str> = cleaned.split('.').collect();
    if parts.len() != 3 || parts[0] != PREFIX {
        return Err(format!("A Pagetree licence key starts with {PREFIX}."));
    }
    let payload_bytes =
        b64url_decode(parts[1]).ok_or_else(|| "The licence payload is damaged.".to_string())?;
    let payload_str = String::from_utf8(payload_bytes)
        .map_err(|_| "The licence payload is not valid UTF-8.".to_string())?;
    let sig_bytes =
        b64url_decode(parts[2]).ok_or_else(|| "The licence signature is damaged.".to_string())?;
    let sig_arr: [u8; 64] = sig_bytes
        .try_into()
        .map_err(|_| "The licence signature has the wrong length.".to_string())?;
    let pub_bytes = b64url_decode(public_key_b64url)
        .ok_or_else(|| "Internal public key decoding error.".to_string())?;
    let pub_arr: [u8; 32] = pub_bytes
        .try_into()
        .map_err(|_| "Internal public key length error.".to_string())?;
    let vk = VerifyingKey::from_bytes(&pub_arr)
        .map_err(|_| "Internal public key is invalid.".to_string())?;
    let sig = Signature::from_bytes(&sig_arr);
    let signed_body = format!("{}.{}", parts[0], parts[1]);
    vk.verify(signed_body.as_bytes(), &sig)
        .map_err(|_| "The licence signature did not verify.".to_string())?;

    let v = json_u64_field(&payload_str, "v").unwrap_or(0);
    let p = json_string_field(&payload_str, "p").unwrap_or_default();
    if v != 1 || p != "pagetree" {
        return Err("This licence key is for a different product or version.".to_string());
    }
    let kind = json_string_field(&payload_str, "k").unwrap_or_else(|| "pro".to_string());
    let id = json_string_field(&payload_str, "id").unwrap_or_default();
    let email_masked = json_string_field(&payload_str, "e").unwrap_or_default();
    let iat = json_u64_field(&payload_str, "iat").unwrap_or(0);
    Ok(LicenceInfo {
        kind,
        id,
        email_masked,
        iat,
    })
}

/// Verify a key against Pagetree's production Ed25519 public key.
pub fn verify(raw: &str) -> Result<LicenceInfo, String> {
    verify_with_key(raw, PUBLIC_KEY_B64URL)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::{Signer, SigningKey};

    fn b64url_encode(data: &[u8]) -> String {
        const TABLE: &[u8; 64] =
            b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
        let mut out = String::new();
        for chunk in data.chunks(3) {
            let b0 = chunk[0] as u32;
            let b1 = chunk.get(1).copied().unwrap_or(0) as u32;
            let b2 = chunk.get(2).copied().unwrap_or(0) as u32;
            let n = (b0 << 16) | (b1 << 8) | b2;
            out.push(TABLE[((n >> 18) & 63) as usize] as char);
            out.push(TABLE[((n >> 12) & 63) as usize] as char);
            if chunk.len() > 1 {
                out.push(TABLE[((n >> 6) & 63) as usize] as char);
            }
            if chunk.len() > 2 {
                out.push(TABLE[(n & 63) as usize] as char);
            }
        }
        out
    }

    #[test]
    fn verifies_valid_key_and_rejects_tampering() {
        let sk = SigningKey::from_bytes(&[7u8; 32]);
        let pub_b64 = b64url_encode(sk.verifying_key().as_bytes());
        let payload = r#"{"v":1,"p":"pagetree","k":"pro","id":"abc123","e":"a***@e***.com","iat":1790000000}"#;
        let body = format!("{PREFIX}.{}", b64url_encode(payload.as_bytes()));
        let sig = sk.sign(body.as_bytes());
        let key = format!("{body}.{}", b64url_encode(&sig.to_bytes()));

        let info = verify_with_key(&key, &pub_b64).expect("valid key");
        assert_eq!(info.kind, "pro");
        assert_eq!(info.id, "abc123");
        assert_eq!(info.iat, 1790000000);

        let tampered = format!("{key}A");
        assert!(verify_with_key(&tampered, &pub_b64).is_err());
        assert!(verify_with_key("ASP1.abc.def", &pub_b64).is_err());
    }

    #[test]
    fn production_public_key_decodes_to_valid_ed25519_key() {
        let raw = b64url_decode(PUBLIC_KEY_B64URL).expect("valid base64url");
        assert_eq!(raw.len(), 32);
        let arr: [u8; 32] = raw.try_into().unwrap();
        assert!(VerifyingKey::from_bytes(&arr).is_ok());
    }
}
