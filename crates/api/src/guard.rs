//! Startup Stripe live-key guard (`stripe-live` safety rail).
//!
//! Refuses any live Stripe key prefix unless `ALLOW_LIVE=1` is explicitly declared.

const LIVE_PREFIXES: [&str; 4] = ["sk_live_", "rk_live_", "pk_live_", "sk_org_live_"];
const TEST_PREFIXES: [&str; 4] = ["sk_test_", "rk_test_", "pk_test_", "sk_org_test_"];

/// Validate a Stripe API key against the `ALLOW_LIVE` gate.
///
/// - Refuses `sk_live_`, `rk_live_`, `pk_live_`, and `sk_org_live_` unless `allow_live` is `true`.
/// - Returns `Ok("live")` when a live key is explicitly allowed.
/// - Returns `Ok("test")` for test keys or when the key is unset/empty.
/// - Never echoes the key value in error messages.
pub fn validate_stripe_key_env(
    key: Option<&str>,
    allow_live: bool,
) -> Result<&'static str, String> {
    let trimmed = match key {
        Some(raw) => raw.trim(),
        None => "",
    };
    if trimmed.is_empty() {
        return Ok("test");
    }
    if LIVE_PREFIXES.iter().any(|p| trimmed.starts_with(p)) {
        if allow_live {
            return Ok("live");
        }
        return Err(
            "live Stripe key present but ALLOW_LIVE=1 is not set — refusing to start".to_string(),
        );
    }
    if TEST_PREFIXES.iter().any(|p| trimmed.starts_with(p)) {
        return Ok("test");
    }
    Err("unrecognized Stripe key prefix; refusing to start".to_string())
}

/// Validate Stripe key environment variables (`STRIPE_SECRET_KEY` and optional
/// `STRIPE_PUBLISHABLE_KEY`) against `ALLOW_LIVE`.
pub fn validate_stripe_env_from_process() -> Result<&'static str, String> {
    let allow_live = std::env::var("ALLOW_LIVE")
        .map(|v| v.trim() == "1")
        .unwrap_or(false);
    let secret = std::env::var("STRIPE_SECRET_KEY").ok();
    let mode = validate_stripe_key_env(secret.as_deref(), allow_live)?;

    if let Ok(pub_key) = std::env::var("STRIPE_PUBLISHABLE_KEY") {
        let pub_mode = validate_stripe_key_env(Some(pub_key.as_str()), allow_live)?;
        if !pub_key.trim().is_empty() && secret.as_deref().is_some_and(|s| !s.trim().is_empty()) {
            if mode != pub_mode {
                return Err(
                    "mixed Stripe test and live keys configured — refusing to start".to_string(),
                );
            }
        } else if pub_mode == "live" {
            return Ok("live");
        }
    }
    Ok(mode)
}
