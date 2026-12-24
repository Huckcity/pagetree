use axum::body::Body;
use axum::http::{Method, Request, StatusCode, header};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use http_body_util::BodyExt;
use pagetree_api::{
    ApiConfig, ApiKeyStore, AppState, BatchResponse, CheckResponse, HealthResponse, JobStore,
    JobSummaryResponse, build_router, validate_stripe_key_env,
};
use pagetree_pdfobj::document::Document;
use pagetree_pdfobj::object::{Dict, Object, Stream};
use pagetree_pdfobj::writer;
use std::collections::HashSet;
use std::time::{Duration, Instant};
use tower::ServiceExt;

/// Build a valid, untagged synthetic PDF with optional image and N pages.
fn make_synthetic_pdf(pages_count: usize, marker_text: &str, with_image: bool) -> Vec<u8> {
    let mut doc = Document {
        version: "1.7".to_string(),
        ..Default::default()
    };

    let mut font = Dict::new();
    font.set("Type", Object::name("Font"));
    font.set("Subtype", Object::name("Type1"));
    font.set("BaseFont", Object::name("Helvetica"));
    let font_id = doc.add(Object::Dict(font));

    let img_id = if with_image {
        let mut img_dict = Dict::new();
        img_dict.set("Type", Object::name("XObject"));
        img_dict.set("Subtype", Object::name("Image"));
        img_dict.set("Width", Object::Int(1));
        img_dict.set("Height", Object::Int(1));
        img_dict.set("ColorSpace", Object::name("DeviceRGB"));
        img_dict.set("BitsPerComponent", Object::Int(8));
        img_dict.set("Length", Object::Int(3));
        Some(doc.add(Object::Stream(Stream {
            dict: img_dict,
            data: vec![16, 128, 240],
        })))
    } else {
        None
    };

    let pages_obj_id = 500;
    let mut kids = Vec::with_capacity(pages_count);

    for p in 0..pages_count {
        let mut fonts = Dict::new();
        fonts.set("F1", Object::Ref(font_id));
        let mut res = Dict::new();
        res.set("Font", Object::Dict(fonts));
        if let Some(iid) = img_id {
            let mut xobjs = Dict::new();
            xobjs.set("Im0", Object::Ref(iid));
            res.set("XObject", Object::Dict(xobjs));
        }

        let content_str = if with_image && p == 0 {
            format!(
                "BT /F1 18 Tf 72 720 Td ({marker_text} Page {}) Tj ET \
                 q 240 0 0 140 72 520 cm /Im0 Do Q \
                 BT /F1 10 Tf 72 500 Td (Figure 1: Quarterly chart) Tj ET \
                 BT /F1 12 Tf 72 460 Td (Body paragraph describing accessibility testing.) Tj ET",
                p + 1
            )
        } else {
            format!(
                "BT /F1 18 Tf 72 720 Td ({marker_text} Page {}) Tj ET \
                 BT /F1 12 Tf 72 680 Td (Paragraph one on page {} with clean Helvetica text.) Tj ET \
                 BT /F1 12 Tf 72 660 Td (Paragraph two validating PDF/UA tagging pipeline.) Tj ET",
                p + 1,
                p + 1
            )
        };
        let content_bytes = content_str.into_bytes();
        let mut cdict = Dict::new();
        cdict.set("Length", Object::Int(content_bytes.len() as i64));
        let cid = doc.add(Object::Stream(Stream {
            dict: cdict,
            data: content_bytes,
        }));

        let mut page = Dict::new();
        page.set("Type", Object::name("Page"));
        page.set("Parent", Object::Ref(pages_obj_id));
        page.set(
            "MediaBox",
            Object::Array(vec![
                Object::Int(0),
                Object::Int(0),
                Object::Int(612),
                Object::Int(792),
            ]),
        );
        page.set("Resources", Object::Dict(res));
        page.set("Contents", Object::Ref(cid));
        let pid = doc.add(Object::Dict(page));
        kids.push(Object::Ref(pid));
    }

    let mut pages = Dict::new();
    pages.set("Type", Object::name("Pages"));
    pages.set("Kids", Object::Array(kids));
    pages.set("Count", Object::Int(pages_count as i64));
    doc.objects.insert(pages_obj_id, Object::Dict(pages));

    let mut cat = Dict::new();
    cat.set("Type", Object::name("Catalog"));
    cat.set("Pages", Object::Ref(pages_obj_id));
    let cat_id = doc.add(Object::Dict(cat));
    doc.trailer.set("Root", Object::Ref(cat_id));
    writer::write(&doc, "1.7")
}

fn test_state(config: ApiConfig) -> AppState {
    let keys = ApiKeyStore::from_env_str("tenant_a:secret_token_alpha,tenant_b:secret_token_beta");
    AppState::new(config, keys)
}

async fn read_body_bytes(resp: axum::response::Response) -> Vec<u8> {
    resp.into_body()
        .collect()
        .await
        .expect("read body")
        .to_bytes()
        .to_vec()
}

#[tokio::test]
async fn healthz_returns_200_and_zero_retention() {
    let app = build_router(test_state(ApiConfig::default()));
    let resp = app
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/healthz")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(resp.status(), StatusCode::OK);
    let body = read_body_bytes(resp).await;
    let health: HealthResponse = serde_json::from_slice(&body).expect("valid health json");
    assert!(health.ok);
    assert_eq!(health.service, "pagetree-api");
    assert_eq!(health.version, env!("CARGO_PKG_VERSION"));
    assert_eq!(health.mode, "test");
    assert_eq!(health.retention, "none");
    assert_eq!(health.max_upload_bytes, 25 * 1024 * 1024);
}

#[tokio::test]
async fn healthz_reports_live_when_production_keys_are_accepted() {
    let licences = pagetree_api::LicenceAuth::production();
    licences.set_revoked(["refunded".to_string()]);
    let app = build_router(test_state(ApiConfig::default()).with_licences(licences));
    let resp = app
        .oneshot(
            Request::builder()
                .uri("/healthz")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let body = read_body_bytes(resp).await;
    let health: HealthResponse = serde_json::from_slice(&body).expect("valid health json");
    assert_eq!(health.mode, "live");
    assert!(health.revocations_loaded);
}

#[tokio::test]
async fn check_enforces_bearer_auth_and_validates_ua1_and_ua2() {
    let app = build_router(test_state(ApiConfig::default()));
    let pdf = make_synthetic_pdf(1, "Auth Check", false);

    // 1. Missing Authorization header -> 401
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/v1/check?profile=ua1")
                .header(header::CONTENT_TYPE, "application/pdf")
                .body(Body::from(pdf.clone()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    // 2. Wrong Bearer token -> 401, and token must NOT be echoed in response
    let wrong_secret = "wrong_secret_never_echo_xyz";
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/v1/check?profile=ua1")
                .header(header::AUTHORIZATION, format!("Bearer {wrong_secret}"))
                .header(header::CONTENT_TYPE, "application/pdf")
                .body(Body::from(pdf.clone()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    let err_body = String::from_utf8_lossy(&read_body_bytes(resp).await).to_string();
    assert!(!err_body.contains(wrong_secret));

    // 3. Valid token for UA-1
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/v1/check?profile=ua1")
                .header(header::AUTHORIZATION, "Bearer secret_token_alpha")
                .header(header::CONTENT_TYPE, "application/pdf")
                .body(Body::from(pdf.clone()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let check_ua1: CheckResponse =
        serde_json::from_slice(&read_body_bytes(resp).await).expect("valid check json");
    assert_eq!(check_ua1.profile, "PDF/UA-1");
    assert!(!check_ua1.passed);
    assert!(check_ua1.errors > 0);
    assert_eq!(check_ua1.pages, 1);
    assert!(check_ua1.checks_run > 0);
    assert!(!check_ua1.findings.is_empty());

    // 4. Valid token for UA-2 with application/octet-stream
    let resp = app
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/v1/check?profile=ua2")
                .header(header::AUTHORIZATION, "Bearer secret_token_alpha")
                .header(header::CONTENT_TYPE, "application/octet-stream")
                .body(Body::from(pdf))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let check_ua2: CheckResponse =
        serde_json::from_slice(&read_body_bytes(resp).await).expect("valid ua2 check json");
    assert_eq!(check_ua2.profile, "PDF/UA-2");
    assert!(!check_ua2.passed);
    assert!(check_ua2.errors > 0);
    assert_eq!(check_ua2.pages, 1);
    assert!(check_ua2.checks_run > 0);
}

#[tokio::test]
async fn fix_remediates_synthetic_pdf_to_zero_errors_on_ua1_and_ua2() {
    let app = build_router(test_state(ApiConfig::default()));
    let pdf = make_synthetic_pdf(1, "Quarterly Report", true);

    for (profile_param, expected_profile) in [("ua1", "PDF/UA-1"), ("ua2", "PDF/UA-2")] {
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri(format!("/v1/fix?profile={profile_param}&rebuild=false"))
                    .header(header::AUTHORIZATION, "Bearer secret_token_alpha")
                    .header(header::CONTENT_TYPE, "application/pdf")
                    .body(Body::from(pdf.clone()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(
            resp.headers()
                .get(header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok()),
            Some("application/pdf")
        );
        assert_eq!(
            resp.headers()
                .get("x-pagetree-profile")
                .and_then(|v| v.to_str().ok()),
            Some(expected_profile)
        );
        assert_eq!(
            resp.headers()
                .get("x-pagetree-pages")
                .and_then(|v| v.to_str().ok()),
            Some("1")
        );
        let errors_before: u32 = resp
            .headers()
            .get("x-pagetree-errors-before")
            .unwrap()
            .to_str()
            .unwrap()
            .parse()
            .unwrap();
        let errors_after: u32 = resp
            .headers()
            .get("x-pagetree-errors-after")
            .unwrap()
            .to_str()
            .unwrap()
            .parse()
            .unwrap();
        let figures: u32 = resp
            .headers()
            .get("x-pagetree-figures")
            .unwrap()
            .to_str()
            .unwrap()
            .parse()
            .unwrap();
        assert!(resp.headers().contains_key("x-pagetree-artifacts"));
        assert!(
            errors_before > 0,
            "expected errors before remediation for {profile_param}"
        );
        assert_eq!(
            errors_after, 0,
            "expected 0 errors after remediation for {profile_param}"
        );
        assert_eq!(figures, 1, "expected 1 tagged figure for {profile_param}");

        let fixed_bytes = read_body_bytes(resp).await;
        assert!(
            fixed_bytes.starts_with(b"%PDF-"),
            "fixed response must start with %PDF-"
        );

        // Re-check fixed bytes via /v1/check to confirm 0 errors.
        let verify_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri(format!("/v1/check?profile={profile_param}"))
                    .header(header::AUTHORIZATION, "Bearer secret_token_alpha")
                    .header(header::CONTENT_TYPE, "application/pdf")
                    .body(Body::from(fixed_bytes))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(verify_resp.status(), StatusCode::OK);
        let check: CheckResponse =
            serde_json::from_slice(&read_body_bytes(verify_resp).await).unwrap();
        assert!(
            check.passed,
            "remediated {profile_param} PDF should pass /v1/check, findings: {:?}",
            check.findings
        );
        assert_eq!(check.errors, 0);
    }
}

#[tokio::test]
async fn batch_enforces_per_tenant_job_isolation() {
    let app = build_router(test_state(ApiConfig::default()));
    let pdf_b64 = BASE64.encode(make_synthetic_pdf(2, "Tenant Isolation", false));

    let batch_body = serde_json::json!({
        "profile": "ua1",
        "mode": "check",
        "rebuild": false,
        "files": [
            {"name": "alpha-report.pdf", "pdf_base64": pdf_b64}
        ]
    });

    // Tenant A submits batch job.
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/v1/batch")
                .header(header::AUTHORIZATION, "Bearer secret_token_alpha")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(serde_json::to_vec(&batch_body).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let batch: BatchResponse = serde_json::from_slice(&read_body_bytes(resp).await).unwrap();
    assert_eq!(batch.status, "completed");
    assert_eq!(batch.total_pages, 2);
    assert_eq!(batch.files.len(), 1);
    assert!(batch.files[0].pdf_base64.is_none());

    // Tenant A fetches its own job -> 200 OK.
    let resp_a = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri(format!("/v1/jobs/{}", batch.job_id))
                .header(header::AUTHORIZATION, "Bearer secret_token_alpha")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp_a.status(), StatusCode::OK);
    let summary_a: JobSummaryResponse =
        serde_json::from_slice(&read_body_bytes(resp_a).await).unwrap();
    assert_eq!(summary_a.job_id, batch.job_id);
    assert_eq!(summary_a.tenant_id, "tenant_a");
    assert_eq!(summary_a.total_pages, 2);

    // Tenant B attempts to fetch Tenant A's job -> 404 Not Found (never leaks existence).
    let resp_b = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri(format!("/v1/jobs/{}", batch.job_id))
                .header(header::AUTHORIZATION, "Bearer secret_token_beta")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp_b.status(), StatusCode::NOT_FOUND);
    let body_b = read_body_bytes(resp_b).await;

    // Non-existent job id returns identical 404 body.
    let resp_missing = app
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri("/v1/jobs/job_00000000000000000000000000000000")
                .header(header::AUTHORIZATION, "Bearer secret_token_beta")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp_missing.status(), StatusCode::NOT_FOUND);
    let body_missing = read_body_bytes(resp_missing).await;
    assert_eq!(body_b, body_missing);
}

#[tokio::test]
async fn zero_retention_stores_no_pdf_bytes_and_creates_no_temp_files() {
    let state = test_state(ApiConfig::default());
    let app = build_router(state.clone());

    let sentinel = "PAGETREE_CONFIDENTIAL_SENTINEL_88421";
    let pdf = make_synthetic_pdf(1, sentinel, false);
    let pdf_b64 = BASE64.encode(&pdf);

    let tmp_dir = std::env::temp_dir();
    let before_tmp: HashSet<_> = std::fs::read_dir(&tmp_dir)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.file_name()))
        .collect();

    // Run batch in `fix` mode: returns base64 output once, stores zero document bytes.
    let batch_body = serde_json::json!({
        "profile": "ua1",
        "mode": "fix",
        "rebuild": false,
        "files": [
            {"name": "confidential.pdf", "pdf_base64": pdf_b64}
        ]
    });
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/v1/batch")
                .header(header::AUTHORIZATION, "Bearer secret_token_alpha")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(serde_json::to_vec(&batch_body).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let batch: BatchResponse = serde_json::from_slice(&read_body_bytes(resp).await).unwrap();
    assert_eq!(batch.retention, "none");
    assert_eq!(batch.files.len(), 1);
    assert_eq!(batch.files[0].summary.errors_after, 0);
    let returned_b64 = batch.files[0]
        .pdf_base64
        .as_ref()
        .expect("fix batch returns output once");
    let decoded_out = BASE64.decode(returned_b64).expect("valid base64 output");
    assert!(decoded_out.starts_with(b"%PDF-"));

    // Verify stored job record retrieved via GET /v1/jobs/{id} has zero PDF bytes or base64.
    let job_resp = app
        .oneshot(
            Request::builder()
                .method(Method::GET)
                .uri(format!("/v1/jobs/{}", batch.job_id))
                .header(header::AUTHORIZATION, "Bearer secret_token_alpha")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(job_resp.status(), StatusCode::OK);
    let job_raw = String::from_utf8(read_body_bytes(job_resp).await).unwrap();
    assert!(!job_raw.contains("%PDF-"));
    assert!(!job_raw.contains("pdf_base64"));
    assert!(!job_raw.contains(sentinel));
    assert!(!job_raw.contains(&pdf_b64));
    assert!(!job_raw.contains(returned_b64));

    // Also inspect JobStore directly.
    let stored = state
        .jobs
        .get_for_tenant(&batch.job_id, "tenant_a")
        .expect("summary present");
    let stored_json = serde_json::to_string(&stored).unwrap();
    assert!(!stored_json.contains("%PDF-"));
    assert!(!stored_json.contains(sentinel));
    assert!(!stored_json.contains(returned_b64));

    // Verify no pagetree temp files were created in temp_dir.
    let after_tmp: HashSet<_> = std::fs::read_dir(&tmp_dir)
        .unwrap()
        .filter_map(|e| e.ok().map(|e| e.file_name()))
        .collect();
    let new_files: Vec<_> = after_tmp
        .difference(&before_tmp)
        .filter(|name| {
            let s = name.to_string_lossy().to_ascii_lowercase();
            s.contains("pagetree") || s.ends_with(".pdf")
        })
        .collect();
    assert!(
        new_files.is_empty(),
        "unexpected temp files created: {new_files:?}"
    );
}

#[tokio::test]
async fn rate_limiter_returns_429_with_retry_after_and_isolates_tenants() {
    let config = ApiConfig {
        rate_limit_per_min: 3,
        ..Default::default()
    };
    let app = build_router(test_state(config));
    let pdf = make_synthetic_pdf(1, "Rate Limit", false);

    // Tenant A sends 3 allowed requests.
    for _ in 0..3 {
        let resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/v1/check?profile=ua1")
                    .header(header::AUTHORIZATION, "Bearer secret_token_alpha")
                    .header(header::CONTENT_TYPE, "application/pdf")
                    .body(Body::from(pdf.clone()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
    }

    // Tenant A's 4th request hits 429 with Retry-After header.
    let resp_429 = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/v1/check?profile=ua1")
                .header(header::AUTHORIZATION, "Bearer secret_token_alpha")
                .header(header::CONTENT_TYPE, "application/pdf")
                .body(Body::from(pdf.clone()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp_429.status(), StatusCode::TOO_MANY_REQUESTS);
    let retry_after: u64 = resp_429
        .headers()
        .get(header::RETRY_AFTER)
        .expect("retry-after header present")
        .to_str()
        .unwrap()
        .parse()
        .unwrap();
    assert!((1..=60).contains(&retry_after));

    // Tenant B is completely unaffected and gets 200 OK.
    let resp_b = app
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/v1/check?profile=ua1")
                .header(header::AUTHORIZATION, "Bearer secret_token_beta")
                .header(header::CONTENT_TYPE, "application/pdf")
                .body(Body::from(pdf))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp_b.status(), StatusCode::OK);
}

#[tokio::test]
async fn upload_size_cap_returns_413_payload_too_large() {
    let config = ApiConfig {
        max_upload_bytes: 256,
        ..Default::default()
    };
    let app = build_router(test_state(config));
    let oversized = make_synthetic_pdf(1, "Oversized upload test", false);
    assert!(oversized.len() > 256);

    let resp = app
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/v1/check?profile=ua1")
                .header(header::AUTHORIZATION, "Bearer secret_token_alpha")
                .header(header::CONTENT_TYPE, "application/pdf")
                .body(Body::from(oversized))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::PAYLOAD_TOO_LARGE);
}

#[test]
fn stripe_live_key_guard_blocks_all_live_prefixes_without_allow_live() {
    let live_keys = [
        concat!("sk", "_live_", "test_guard_1"),
        concat!("rk", "_live_", "test_guard_2"),
        concat!("pk", "_live_", "test_guard_3"),
        concat!("sk_org", "_live_", "test_guard_4"),
    ];
    for key in live_keys {
        let err = validate_stripe_key_env(Some(key), false)
            .expect_err("must reject live key without ALLOW_LIVE=1");
        assert!(
            !err.contains(key),
            "error message must never echo secret key"
        );
        assert_eq!(
            validate_stripe_key_env(Some(key), true).expect("must accept with ALLOW_LIVE=1"),
            "live"
        );
    }

    assert_eq!(
        validate_stripe_key_env(Some("sk_test_51SandboxKey"), false).unwrap(),
        "test"
    );
    assert_eq!(
        validate_stripe_key_env(Some("rk_test_51SandboxKey"), false).unwrap(),
        "test"
    );
    assert_eq!(
        validate_stripe_key_env(Some("pk_test_51SandboxKey"), false).unwrap(),
        "test"
    );
    assert_eq!(
        validate_stripe_key_env(Some("sk_org_test_51SandboxKey"), false).unwrap(),
        "test"
    );
    assert_eq!(validate_stripe_key_env(None, false).unwrap(), "test");
    assert_eq!(validate_stripe_key_env(Some(""), false).unwrap(), "test");
    assert_eq!(validate_stripe_key_env(Some("   "), false).unwrap(), "test");
    assert!(validate_stripe_key_env(Some("invalid_prefix_123"), false).is_err());
}

#[test]
fn job_store_evicts_by_capacity_and_ttl() {
    let store = JobStore::new(2, Duration::from_millis(40));
    let mk = |id: &str| pagetree_api::JobRecord {
        job_id: id.to_string(),
        tenant_id: "tenant_a".to_string(),
        status: "completed".to_string(),
        profile: "PDF/UA-1".to_string(),
        mode: pagetree_api::BatchMode::Check,
        files: vec![],
        total_pages: 1,
        duration_ms: 1,
        created_at_epoch_secs: 0,
        created_at: Instant::now(),
    };

    store.insert(mk("job_1"));
    store.insert(mk("job_2"));
    store.insert(mk("job_3"));
    assert_eq!(store.len(), 2);
    assert!(store.get_for_tenant("job_1", "tenant_a").is_none());
    assert!(store.get_for_tenant("job_2", "tenant_a").is_some());
    assert!(store.get_for_tenant("job_3", "tenant_a").is_some());

    std::thread::sleep(Duration::from_millis(60));
    assert!(store.get_for_tenant("job_2", "tenant_a").is_none());
    assert_eq!(store.len(), 0);
}

#[tokio::test]
async fn p95_per_page_check_plus_fix_latency_is_well_under_2000ms() {
    let config = ApiConfig {
        rate_limit_per_min: 500,
        ..Default::default()
    };
    let app = build_router(test_state(config));

    let sample_pdfs: Vec<(usize, Vec<u8>)> = (0..20)
        .map(|i| {
            let pages = (i % 3) + 1;
            let with_img = i % 2 == 0;
            (
                pages,
                make_synthetic_pdf(pages, &format!("Latency Sample {i}"), with_img),
            )
        })
        .collect();

    let mut per_page_ms: Vec<f64> = Vec::with_capacity(sample_pdfs.len());
    for (pages, pdf) in sample_pdfs {
        let start = Instant::now();

        let check_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/v1/check?profile=ua1")
                    .header(header::AUTHORIZATION, "Bearer secret_token_alpha")
                    .header(header::CONTENT_TYPE, "application/pdf")
                    .body(Body::from(pdf.clone()))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(check_resp.status(), StatusCode::OK);

        let fix_resp = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/v1/fix?profile=ua1")
                    .header(header::AUTHORIZATION, "Bearer secret_token_alpha")
                    .header(header::CONTENT_TYPE, "application/pdf")
                    .body(Body::from(pdf))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(fix_resp.status(), StatusCode::OK);
        assert_eq!(
            fix_resp
                .headers()
                .get("x-pagetree-errors-after")
                .and_then(|v| v.to_str().ok()),
            Some("0")
        );

        let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
        per_page_ms.push(elapsed_ms / (pages as f64));
    }

    per_page_ms.sort_by(|a, b| a.total_cmp(b));
    let p95_idx = ((per_page_ms.len() as f64) * 0.95).ceil() as usize - 1;
    let p95_ms = per_page_ms[p95_idx.min(per_page_ms.len() - 1)];
    eprintln!(
        "pagetree-api synthetic check+fix latency: p50={:.2}ms/page p95={:.2}ms/page max={:.2}ms/page (n={})",
        per_page_ms[per_page_ms.len() / 2],
        p95_ms,
        per_page_ms[per_page_ms.len() - 1],
        per_page_ms.len()
    );
    assert!(
        p95_ms < 2000.0,
        "p95 per-page check+fix latency {p95_ms:.2}ms exceeded 2000ms budget"
    );
}

#[tokio::test]
async fn edge_cases_invalid_inputs_empty_keys_and_partial_batch() {
    // 1. Fail closed when PAGETREE_API_KEYS is empty.
    let empty_app = build_router(AppState::new(
        ApiConfig::default(),
        ApiKeyStore::from_env_str(""),
    ));
    let resp = empty_app
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/v1/check?profile=ua1")
                .header(header::AUTHORIZATION, "Bearer anything")
                .body(Body::from(make_synthetic_pdf(1, "Closed", false)))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    let app = build_router(test_state(ApiConfig::default()));

    // 2. Invalid profile query param -> 400
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/v1/check?profile=ua99")
                .header(header::AUTHORIZATION, "Bearer secret_token_alpha")
                .header(header::CONTENT_TYPE, "application/pdf")
                .body(Body::from(make_synthetic_pdf(1, "Bad profile", false)))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    // 3. Unsupported content type -> 415
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/v1/check?profile=ua1")
                .header(header::AUTHORIZATION, "Bearer secret_token_alpha")
                .header(header::CONTENT_TYPE, "text/plain")
                .body(Body::from("hello"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);

    // 4. Malformed PDF bytes -> 422
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/v1/check?profile=ua1")
                .header(header::AUTHORIZATION, "Bearer secret_token_alpha")
                .header(header::CONTENT_TYPE, "application/pdf")
                .body(Body::from("not a valid pdf"))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNPROCESSABLE_ENTITY);

    // 5. Mixed valid + invalid PDF in /v1/batch -> 200 with completed_with_errors
    let valid_b64 = BASE64.encode(make_synthetic_pdf(1, "Valid Doc", false));
    let invalid_b64 = BASE64.encode(b"corrupted pdf payload");
    let batch_body = serde_json::json!({
        "profile": "ua1",
        "mode": "check",
        "rebuild": false,
        "files": [
            {"name": "good.pdf", "pdf_base64": valid_b64},
            {"name": "bad.pdf", "pdf_base64": invalid_b64}
        ]
    });
    let resp = app
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/v1/batch")
                .header(header::AUTHORIZATION, "Bearer secret_token_alpha")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(serde_json::to_vec(&batch_body).unwrap()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let batch: BatchResponse = serde_json::from_slice(&read_body_bytes(resp).await).unwrap();
    assert_eq!(batch.status, "completed_with_errors");
    assert_eq!(batch.files.len(), 2);
    assert!(batch.files[0].summary.ok);
    assert!(!batch.files[1].summary.ok);
    assert!(batch.files[1].summary.error.is_some());
}

#[test]
fn binary_refuses_to_start_with_live_stripe_key_unless_allow_live() {
    let bin = env!("CARGO_BIN_EXE_pagetree-api");
    let live_secret = concat!("sk", "_live_", "boot_guard_test");
    let output = std::process::Command::new(bin)
        .env("STRIPE_SECRET_KEY", live_secret)
        .env_remove("ALLOW_LIVE")
        .env("PAGETREE_BIND", "127.0.0.1:0")
        .output()
        .expect("spawn pagetree-api binary");

    assert!(
        !output.status.success(),
        "binary must exit non-zero when live Stripe key is set without ALLOW_LIVE=1"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("ALLOW_LIVE=1"),
        "expected refusal message in stderr, got: {stderr}"
    );
    assert!(
        !stderr.contains(live_secret),
        "stderr must never echo the live Stripe key"
    );
}

#[tokio::test]
async fn hosted_batch_licence_key_authenticates_until_revoked() {
    use ed25519_dalek::{Signer, SigningKey};
    use pagetree_api::LicenceAuth;
    let b64 = |d: &[u8]| base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(d);
    let sk = SigningKey::from_bytes(&[11u8; 32]);
    let make = |kind: &str, id: &str| {
        let payload = format!(
            r#"{{"v":1,"p":"pagetree","k":"{kind}","id":"{id}","e":"a***@e***.com","iat":1790000000}}"#
        );
        let body = format!("PGT1.{}", b64(payload.as_bytes()));
        format!("{body}.{}", b64(&sk.sign(body.as_bytes()).to_bytes()))
    };
    let licences = LicenceAuth::with_public_key(&b64(sk.verifying_key().as_bytes()));
    let app = build_router(test_state(ApiConfig::default()).with_licences(licences.clone()));
    let pdf = make_synthetic_pdf(1, "Licence Auth", false);
    let call = |token: String| {
        let app = app.clone();
        let pdf = pdf.clone();
        async move {
            app.oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/v1/check?profile=ua1")
                    .header(header::AUTHORIZATION, format!("Bearer {token}"))
                    .header(header::CONTENT_TYPE, "application/pdf")
                    .body(Body::from(pdf))
                    .unwrap(),
            )
            .await
            .unwrap()
            .status()
        }
    };
    assert_eq!(call(make("api", "sub1")).await, StatusCode::OK);
    assert_eq!(call(make("pro", "pro1")).await, StatusCode::UNAUTHORIZED);
    licences.set_revoked(["sub1".to_string()]);
    assert_eq!(call(make("api", "sub1")).await, StatusCode::UNAUTHORIZED);
    // Static tenant keys keep working alongside licence keys.
    assert_eq!(call("secret_token_alpha".to_string()).await, StatusCode::OK);
}
