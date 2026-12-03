//! Entry point for the `pagetree-api` HTTP server.

use pagetree_api::{
    ApiConfig, ApiKeyStore, AppState, DEFAULT_JOB_TTL_SECS, DEFAULT_MAX_JOBS,
    DEFAULT_MAX_UPLOAD_BYTES, DEFAULT_RATE_LIMIT_PER_MIN, LicenceAuth, build_router,
    validate_stripe_env_from_process,
};
use std::net::SocketAddr;
use std::process::ExitCode;
use std::time::Duration;

fn env_usize(key: &str, default: usize) -> usize {
    std::env::var(key)
        .ok()
        .and_then(|v| v.trim().parse::<usize>().ok())
        .filter(|&v| v > 0)
        .unwrap_or(default)
}

fn env_u32(key: &str, default: u32) -> u32 {
    std::env::var(key)
        .ok()
        .and_then(|v| v.trim().parse::<u32>().ok())
        .filter(|&v| v > 0)
        .unwrap_or(default)
}

fn env_u64(key: &str, default: u64) -> u64 {
    std::env::var(key)
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .filter(|&v| v > 0)
        .unwrap_or(default)
}

#[tokio::main]
async fn main() -> ExitCode {
    // Live-key guard MUST execute before binding any socket.
    let mode = match validate_stripe_env_from_process() {
        Ok(m) => m,
        Err(msg) => {
            eprintln!("pagetree-api startup aborted: {msg}");
            return ExitCode::from(2);
        }
    };

    let keys_raw = std::env::var("PAGETREE_API_KEYS").unwrap_or_default();
    let keys = ApiKeyStore::from_env_str(&keys_raw);
    let configured_keys = keys.len();

    let config = ApiConfig {
        mode: mode.to_string(),
        max_upload_bytes: env_usize("PAGETREE_MAX_UPLOAD_BYTES", DEFAULT_MAX_UPLOAD_BYTES),
        rate_limit_per_min: env_u32("PAGETREE_RATE_LIMIT_PER_MIN", DEFAULT_RATE_LIMIT_PER_MIN),
        rate_limit_window: Duration::from_secs(60),
        max_jobs: env_usize("PAGETREE_MAX_JOBS", DEFAULT_MAX_JOBS),
        job_ttl: Duration::from_secs(env_u64("PAGETREE_JOB_TTL_SECS", DEFAULT_JOB_TTL_SECS)),
        ..Default::default()
    };

    let bind_raw = std::env::var("PAGETREE_BIND").unwrap_or_else(|_| "0.0.0.0:8080".to_string());
    let addr: SocketAddr = match bind_raw.parse() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("pagetree-api invalid PAGETREE_BIND '{bind_raw}': {e}");
            return ExitCode::from(2);
        }
    };

    eprintln!(
        "pagetree-api v{} starting bind={} mode={} retention=none max_upload_bytes={} rate_limit_per_min={} configured_keys={}",
        env!("CARGO_PKG_VERSION"),
        addr,
        config.mode,
        config.max_upload_bytes,
        config.rate_limit_per_min,
        configured_keys,
    );

    // Hosted Batch subscribers authenticate with the PGT1 key from their claim page.
    let mut state = AppState::new(config, keys);
    if std::env::var("PAGETREE_LICENCE_AUTH").map_or(true, |v| v != "off") {
        let licences = LicenceAuth::production();
        let url = std::env::var("PAGETREE_REVOKED_URL")
            .unwrap_or_else(|_| pagetree_api::licence_auth::DEFAULT_REVOKED_URL.to_string());
        licences.spawn_revocation_refresh(url, Duration::from_secs(300));
        state = state.with_licences(licences);
    }
    let app = build_router(state);
    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(e) => {
            eprintln!("pagetree-api failed to bind {addr}: {e}");
            return ExitCode::from(1);
        }
    };

    if let Err(e) = axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
    {
        eprintln!("pagetree-api server error: {e}");
        return ExitCode::from(1);
    }

    ExitCode::SUCCESS
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
