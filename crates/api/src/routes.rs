//! Axum HTTP router and handlers for Pagetree's hosted API.

use crate::auth::{ApiKeyStore, AuthenticatedTenant};
use crate::jobs::{
    BatchFileSummary, BatchMode, JobRecord, JobStore, JobSummaryResponse, now_epoch_secs,
};
use crate::licence_auth::LicenceAuth;
use crate::ratelimit::{RateLimitDecision, RateLimiter};
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, Extension, Path, Query, Request, State};
use axum::http::header::{self, HeaderName, HeaderValue};
use axum::http::{HeaderMap, Method, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use pagetree_core::ir::{Options, Profile};
use pagetree_core::report::ValidationReport;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tower_http::cors::{Any, CorsLayer};
use tower_http::limit::RequestBodyLimitLayer;

pub const DEFAULT_MAX_UPLOAD_BYTES: usize = 25 * 1024 * 1024;
pub const DEFAULT_RATE_LIMIT_PER_MIN: u32 = 60;
pub const DEFAULT_MAX_JOBS: usize = 1024;
pub const DEFAULT_JOB_TTL_SECS: u64 = 3600;
pub const DEFAULT_MAX_BATCH_FILES: usize = 100;

/// Runtime configuration for the hosted API.
#[derive(Clone, Debug)]
pub struct ApiConfig {
    pub max_upload_bytes: usize,
    pub rate_limit_per_min: u32,
    pub rate_limit_window: Duration,
    pub max_jobs: usize,
    pub job_ttl: Duration,
    pub max_batch_files: usize,
}

impl Default for ApiConfig {
    fn default() -> Self {
        Self {
            max_upload_bytes: DEFAULT_MAX_UPLOAD_BYTES,
            rate_limit_per_min: DEFAULT_RATE_LIMIT_PER_MIN,
            rate_limit_window: Duration::from_secs(60),
            max_jobs: DEFAULT_MAX_JOBS,
            job_ttl: Duration::from_secs(DEFAULT_JOB_TTL_SECS),
            max_batch_files: DEFAULT_MAX_BATCH_FILES,
        }
    }
}

/// Shared application state injected into handlers and middleware.
#[derive(Clone, Debug)]
pub struct AppState {
    pub config: ApiConfig,
    pub keys: Arc<ApiKeyStore>,
    pub rate_limiter: Arc<RateLimiter>,
    pub jobs: Arc<JobStore>,
    /// Hosted Batch licence keys accepted as Bearer tokens, when enabled.
    pub licences: Option<LicenceAuth>,
}

impl AppState {
    pub fn new(config: ApiConfig, keys: ApiKeyStore) -> Self {
        let rate_limiter = RateLimiter::new(config.rate_limit_per_min, config.rate_limit_window);
        let jobs = JobStore::new(config.max_jobs, config.job_ttl);
        Self {
            config,
            keys: Arc::new(keys),
            rate_limiter: Arc::new(rate_limiter),
            jobs: Arc::new(jobs),
            licences: None,
        }
    }

    /// Also accept Hosted Batch `PGT1` licence keys as Bearer tokens.
    pub fn with_licences(mut self, licences: LicenceAuth) -> Self {
        self.licences = Some(licences);
        self
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ErrorBody {
    pub error: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_after: Option<u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HealthResponse {
    pub ok: bool,
    pub service: String,
    pub version: String,
    /// `live` when keys sold through the live payment links are accepted, else `test`.
    pub mode: String,
    /// Whether the published revocation list has been loaded since start-up.
    pub revocations_loaded: bool,
    pub retention: String,
    pub max_upload_bytes: usize,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FindingJson {
    pub rule: String,
    pub severity: String,
    pub clause: String,
    pub message: String,
    pub fixable: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page: Option<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CheckResponse {
    pub profile: String,
    pub passed: bool,
    pub errors: u32,
    pub warnings: u32,
    pub pages: u32,
    pub checks_run: u32,
    pub findings: Vec<FindingJson>,
}

impl From<&ValidationReport> for CheckResponse {
    fn from(report: &ValidationReport) -> Self {
        let findings = report
            .findings
            .iter()
            .map(|f| FindingJson {
                rule: f.rule.0.to_string(),
                severity: format!("{:?}", f.severity),
                clause: f.clause.unwrap_or("").to_string(),
                message: f.message.clone(),
                fixable: f.fixable,
                page: f.page.map(|p| p + 1),
            })
            .collect();
        Self {
            profile: report.profile.name().to_string(),
            passed: report.passed(),
            errors: report.stats.errors,
            warnings: report.stats.warnings,
            pages: report.stats.pages,
            checks_run: report.stats.checks_run,
            findings,
        }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct CheckQuery {
    pub profile: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct FixQuery {
    pub profile: Option<String>,
    pub rebuild: Option<bool>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BatchFileInput {
    pub name: String,
    pub pdf_base64: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BatchRequest {
    pub profile: Option<String>,
    pub mode: BatchMode,
    #[serde(default)]
    pub rebuild: bool,
    pub files: Vec<BatchFileInput>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BatchFileResponse {
    #[serde(flatten)]
    pub summary: BatchFileSummary,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pdf_base64: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BatchResponse {
    pub job_id: String,
    pub status: String,
    pub profile: String,
    pub mode: BatchMode,
    pub retention: String,
    pub files: Vec<BatchFileResponse>,
    pub total_pages: u32,
    pub duration_ms: u64,
}

fn json_error(status: StatusCode, msg: impl Into<String>) -> Response {
    (
        status,
        Json(ErrorBody {
            error: msg.into(),
            retry_after: None,
        }),
    )
        .into_response()
}

fn parse_profile(raw: Option<&str>) -> Result<Profile, Response> {
    match raw.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        None | Some("") | Some("ua1") | Some("pdf/ua-1") | Some("1") => Ok(Profile::Ua1),
        Some("ua2") | Some("pdf/ua-2") | Some("2") => Ok(Profile::Ua2),
        Some(_) => Err(json_error(
            StatusCode::BAD_REQUEST,
            "invalid profile: expected 'ua1' or 'ua2'",
        )),
    }
}

fn validate_pdf_content_type(headers: &HeaderMap) -> Result<(), Response> {
    let Some(raw) = headers.get(header::CONTENT_TYPE) else {
        return Ok(());
    };
    let Ok(ct) = raw.to_str() else {
        return Err(json_error(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "invalid Content-Type header",
        ));
    };
    let media_type = ct
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    if media_type.is_empty()
        || media_type == "application/pdf"
        || media_type == "application/octet-stream"
    {
        Ok(())
    } else {
        Err(json_error(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "unsupported Content-Type: expected application/pdf or application/octet-stream",
        ))
    }
}

/// Build the complete Axum router with auth, rate limiting, upload size cap, and CORS.
pub fn build_router(state: AppState) -> Router {
    let max_upload_bytes = state.config.max_upload_bytes;

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::OPTIONS])
        .allow_headers([header::AUTHORIZATION, header::CONTENT_TYPE])
        .expose_headers([
            HeaderName::from_static("x-pagetree-profile"),
            HeaderName::from_static("x-pagetree-pages"),
            HeaderName::from_static("x-pagetree-errors-before"),
            HeaderName::from_static("x-pagetree-errors-after"),
            HeaderName::from_static("x-pagetree-figures"),
            HeaderName::from_static("x-pagetree-artifacts"),
            header::RETRY_AFTER,
        ]);

    let v1_routes = Router::new()
        .route("/check", post(handle_check))
        .route("/fix", post(handle_fix))
        .route("/batch", post(handle_batch))
        .route("/jobs/{id}", get(handle_get_job))
        .layer(DefaultBodyLimit::disable())
        .layer(RequestBodyLimitLayer::new(max_upload_bytes))
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            auth_and_rate_limit,
        ));

    Router::new()
        .route("/healthz", get(handle_healthz))
        .nest("/v1", v1_routes)
        .layer(cors)
        .with_state(state)
}

async fn auth_and_rate_limit(
    State(state): State<AppState>,
    mut req: Request,
    next: Next,
) -> Response {
    let auth_header = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok());

    let tenant = state.keys.verify_auth_header(auth_header).or_else(|| {
        let token = auth_header?.trim().strip_prefix("Bearer ")?.trim();
        state.licences.as_ref()?.verify_token(token)
    });
    let Some(tenant) = tenant else {
        let mut resp = json_error(StatusCode::UNAUTHORIZED, "unauthorized");
        resp.headers_mut().insert(
            header::WWW_AUTHENTICATE,
            HeaderValue::from_static("Bearer realm=\"pagetree-api\""),
        );
        return resp;
    };

    if let RateLimitDecision::Exceeded { retry_after_secs } =
        state.rate_limiter.check(&tenant.tenant_id)
    {
        let mut resp = (
            StatusCode::TOO_MANY_REQUESTS,
            Json(ErrorBody {
                error: "rate limit exceeded".to_string(),
                retry_after: Some(retry_after_secs),
            }),
        )
            .into_response();
        if let Ok(val) = HeaderValue::from_str(&retry_after_secs.to_string()) {
            resp.headers_mut().insert(header::RETRY_AFTER, val);
        }
        return resp;
    }

    req.extensions_mut().insert(tenant);
    let mut resp = next.run(req).await;
    resp.headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    resp.headers_mut().insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    resp
}

async fn handle_healthz(State(state): State<AppState>) -> Json<HealthResponse> {
    let licences = state.licences.as_ref();
    let live = licences.is_some_and(|l| l.is_production());
    Json(HealthResponse {
        ok: true,
        service: "pagetree-api".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        mode: if live { "live" } else { "test" }.to_string(),
        revocations_loaded: licences.is_some_and(|l| l.revocations_loaded()),
        retention: "none".to_string(),
        max_upload_bytes: state.config.max_upload_bytes,
    })
}

async fn handle_check(
    Query(query): Query<CheckQuery>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    if let Err(resp) = validate_pdf_content_type(&headers) {
        return resp;
    }
    let profile = match parse_profile(query.profile.as_deref()) {
        Ok(p) => p,
        Err(resp) => return resp,
    };
    if body.is_empty() {
        return json_error(StatusCode::BAD_REQUEST, "empty PDF payload");
    }

    let result = tokio::task::spawn_blocking(move || run_check_bytes(&body, profile)).await;
    match result {
        Ok(Ok(report)) => (StatusCode::OK, Json(CheckResponse::from(&report))).into_response(),
        Ok(Err(e)) => json_error(StatusCode::UNPROCESSABLE_ENTITY, e.to_string()),
        Err(_) => json_error(StatusCode::INTERNAL_SERVER_ERROR, "worker task failed"),
    }
}

async fn handle_fix(Query(query): Query<FixQuery>, headers: HeaderMap, body: Bytes) -> Response {
    if let Err(resp) = validate_pdf_content_type(&headers) {
        return resp;
    }
    let profile = match parse_profile(query.profile.as_deref()) {
        Ok(p) => p,
        Err(resp) => return resp,
    };
    if body.is_empty() {
        return json_error(StatusCode::BAD_REQUEST, "empty PDF payload");
    }

    let opts = Options {
        profile,
        rebuild_existing_structure: query.rebuild.unwrap_or(false),
        ..Default::default()
    };

    let result = tokio::task::spawn_blocking(move || pagetree_pipeline::fix(&body, &opts)).await;
    match result {
        Ok(Ok(fix)) => {
            let mut resp_headers = HeaderMap::new();
            resp_headers.insert(
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/pdf"),
            );
            set_header(
                &mut resp_headers,
                "x-pagetree-profile",
                fix.after.profile.name(),
            );
            set_header(
                &mut resp_headers,
                "x-pagetree-pages",
                &fix.stats.pages.to_string(),
            );
            set_header(
                &mut resp_headers,
                "x-pagetree-errors-before",
                &fix.before.stats.errors.to_string(),
            );
            set_header(
                &mut resp_headers,
                "x-pagetree-errors-after",
                &fix.after.stats.errors.to_string(),
            );
            set_header(
                &mut resp_headers,
                "x-pagetree-figures",
                &fix.stats.figures.to_string(),
            );
            set_header(
                &mut resp_headers,
                "x-pagetree-artifacts",
                &fix.stats.artifacts.to_string(),
            );
            (StatusCode::OK, resp_headers, fix.pdf).into_response()
        }
        Ok(Err(e)) => json_error(StatusCode::UNPROCESSABLE_ENTITY, e.to_string()),
        Err(_) => json_error(StatusCode::INTERNAL_SERVER_ERROR, "worker task failed"),
    }
}

async fn handle_batch(
    State(state): State<AppState>,
    Extension(tenant): Extension<AuthenticatedTenant>,
    Json(payload): Json<BatchRequest>,
) -> Response {
    let profile = match parse_profile(payload.profile.as_deref()) {
        Ok(p) => p,
        Err(resp) => return resp,
    };
    if payload.files.is_empty() {
        return json_error(
            StatusCode::BAD_REQUEST,
            "batch must contain at least one file",
        );
    }
    if payload.files.len() > state.config.max_batch_files {
        return json_error(
            StatusCode::BAD_REQUEST,
            format!(
                "batch exceeds maximum of {} files",
                state.config.max_batch_files
            ),
        );
    }

    let mode = payload.mode;
    let opts = Options {
        profile,
        rebuild_existing_structure: payload.rebuild,
        ..Default::default()
    };
    let max_upload_bytes = state.config.max_upload_bytes;
    let files = payload.files;
    let start = Instant::now();

    let processed = tokio::task::spawn_blocking(move || {
        process_batch_files(files, mode, &opts, max_upload_bytes)
    })
    .await;

    let file_responses = match processed {
        Ok(rows) => rows,
        Err(_) => return json_error(StatusCode::INTERNAL_SERVER_ERROR, "batch worker failed"),
    };

    let duration_ms = start.elapsed().as_millis() as u64;
    let total_pages: u32 = file_responses
        .iter()
        .map(|f| f.summary.pages)
        .fold(0u32, u32::saturating_add);
    let ok_count = file_responses.iter().filter(|f| f.summary.ok).count();
    let status = if ok_count == file_responses.len() {
        "completed"
    } else if ok_count == 0 {
        "failed"
    } else {
        "completed_with_errors"
    }
    .to_string();

    let job_id = JobStore::generate_job_id(&tenant.tenant_id);

    // Store ONLY summary metadata (zero PDF bytes / zero base64 strings).
    let summaries: Vec<BatchFileSummary> =
        file_responses.iter().map(|f| f.summary.clone()).collect();
    let record = JobRecord {
        job_id: job_id.clone(),
        tenant_id: tenant.tenant_id,
        status: status.clone(),
        profile: profile.name().to_string(),
        mode,
        files: summaries,
        total_pages,
        duration_ms,
        created_at_epoch_secs: now_epoch_secs(),
        created_at: Instant::now(),
    };
    state.jobs.insert(record);

    (
        StatusCode::OK,
        Json(BatchResponse {
            job_id,
            status,
            profile: profile.name().to_string(),
            mode,
            retention: "none".to_string(),
            files: file_responses,
            total_pages,
            duration_ms,
        }),
    )
        .into_response()
}

async fn handle_get_job(
    State(state): State<AppState>,
    Extension(tenant): Extension<AuthenticatedTenant>,
    Path(job_id): Path<String>,
) -> Response {
    match state.jobs.get_for_tenant(&job_id, &tenant.tenant_id) {
        Some(summary) => (StatusCode::OK, Json::<JobSummaryResponse>(summary)).into_response(),
        None => json_error(StatusCode::NOT_FOUND, "job not found"),
    }
}

fn run_check_bytes(
    bytes: &[u8],
    profile: Profile,
) -> Result<ValidationReport, pagetree_core::Error> {
    if let Some(report) = pagetree_verify::validate_bytes(bytes, profile) {
        return Ok(report);
    }
    let opts = Options {
        profile,
        ..Default::default()
    };
    pagetree_pipeline::check(bytes, &opts)
}

fn process_batch_files(
    files: Vec<BatchFileInput>,
    mode: BatchMode,
    opts: &Options,
    max_upload_bytes: usize,
) -> Vec<BatchFileResponse> {
    let mut out = Vec::with_capacity(files.len());
    for file in files {
        let name = file.name;
        let decoded = match BASE64.decode(file.pdf_base64.trim().as_bytes()) {
            Ok(bytes) => bytes,
            Err(e) => {
                out.push(BatchFileResponse {
                    summary: failed_summary(name, format!("invalid base64: {e}")),
                    pdf_base64: None,
                });
                continue;
            }
        };
        drop(file.pdf_base64);

        if decoded.is_empty() {
            out.push(BatchFileResponse {
                summary: failed_summary(name, "empty PDF payload".to_string()),
                pdf_base64: None,
            });
            continue;
        }
        if decoded.len() > max_upload_bytes {
            out.push(BatchFileResponse {
                summary: failed_summary(
                    name,
                    format!("file exceeds max upload size of {max_upload_bytes} bytes"),
                ),
                pdf_base64: None,
            });
            continue;
        }

        match mode {
            BatchMode::Check => {
                let res = run_check_bytes(&decoded, opts.profile);
                drop(decoded);
                match res {
                    Ok(report) => out.push(BatchFileResponse {
                        summary: BatchFileSummary {
                            name,
                            ok: true,
                            pages: report.stats.pages,
                            passed: report.passed(),
                            errors_before: report.stats.errors,
                            errors_after: report.stats.errors,
                            warnings: report.stats.warnings,
                            checks_run: report.stats.checks_run,
                            figures: 0,
                            artifacts: 0,
                            error: None,
                        },
                        pdf_base64: None,
                    }),
                    Err(e) => out.push(BatchFileResponse {
                        summary: failed_summary(name, e.to_string()),
                        pdf_base64: None,
                    }),
                }
            }
            BatchMode::Fix => {
                let res = pagetree_pipeline::fix(&decoded, opts);
                drop(decoded);
                match res {
                    Ok(fix) => {
                        let encoded = BASE64.encode(&fix.pdf);
                        let summary = BatchFileSummary {
                            name,
                            ok: true,
                            pages: fix.stats.pages,
                            passed: fix.after.passed(),
                            errors_before: fix.before.stats.errors,
                            errors_after: fix.after.stats.errors,
                            warnings: fix.after.stats.warnings,
                            checks_run: fix.after.stats.checks_run,
                            figures: fix.stats.figures,
                            artifacts: fix.stats.artifacts,
                            error: None,
                        };
                        drop(fix.pdf);
                        out.push(BatchFileResponse {
                            summary,
                            pdf_base64: Some(encoded),
                        });
                    }
                    Err(e) => out.push(BatchFileResponse {
                        summary: failed_summary(name, e.to_string()),
                        pdf_base64: None,
                    }),
                }
            }
        }
    }
    out
}

fn failed_summary(name: String, error: String) -> BatchFileSummary {
    BatchFileSummary {
        name,
        ok: false,
        pages: 0,
        passed: false,
        errors_before: 0,
        errors_after: 0,
        warnings: 0,
        checks_run: 0,
        figures: 0,
        artifacts: 0,
        error: Some(error),
    }
}

fn set_header(headers: &mut HeaderMap, name: &'static str, value: &str) {
    if let Ok(v) = HeaderValue::from_str(value) {
        headers.insert(HeaderName::from_static(name), v);
    }
}
