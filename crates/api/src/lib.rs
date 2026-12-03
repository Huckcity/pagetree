//! Pagetree hosted HTTP remediation and batch API (`pagetree-api`).
//!
//! Zero-retention by default: input and output PDF bytes are processed in memory and dropped
//! immediately after the response is built. Only tenant-scoped job metadata summaries are
//! retained in a bounded, TTL-evicting in-memory store.

pub mod auth;
pub mod guard;
pub mod jobs;
pub mod licence_auth;
pub mod ratelimit;
pub mod routes;

pub use auth::{ApiKeyStore, AuthenticatedTenant};
pub use guard::{validate_stripe_env_from_process, validate_stripe_key_env};
pub use jobs::{BatchFileSummary, BatchMode, JobRecord, JobStore, JobSummaryResponse};
pub use licence_auth::LicenceAuth;
pub use ratelimit::{RateLimitDecision, RateLimiter};
pub use routes::{
    ApiConfig, AppState, BatchFileInput, BatchFileResponse, BatchRequest, BatchResponse,
    CheckResponse, DEFAULT_JOB_TTL_SECS, DEFAULT_MAX_BATCH_FILES, DEFAULT_MAX_JOBS,
    DEFAULT_MAX_UPLOAD_BYTES, DEFAULT_RATE_LIMIT_PER_MIN, ErrorBody, FindingJson, HealthResponse,
    build_router,
};
