//! Bounded, TTL-evicting, zero-retention in-memory job summary store.
//!
//! Only metadata summaries (job id, tenant id, status, per-file verdicts and counters) are ever
//! stored. No input or output PDF bytes are retained on disk or in memory.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::hash_map::RandomState;
use std::collections::{HashMap, VecDeque};
use std::hash::{BuildHasher, Hasher};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

static JOB_COUNTER: AtomicU64 = AtomicU64::new(1);

/// Batch operation mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BatchMode {
    Check,
    Fix,
}

/// Per-file summary metadata stored in the job store (zero PDF bytes).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchFileSummary {
    pub name: String,
    pub ok: bool,
    pub pages: u32,
    pub passed: bool,
    pub errors_before: u32,
    pub errors_after: u32,
    pub warnings: u32,
    pub checks_run: u32,
    pub figures: u32,
    pub artifacts: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// Internal job record kept in memory until TTL expiry or capacity eviction.
#[derive(Clone, Debug)]
pub struct JobRecord {
    pub job_id: String,
    pub tenant_id: String,
    pub status: String,
    pub profile: String,
    pub mode: BatchMode,
    pub files: Vec<BatchFileSummary>,
    pub total_pages: u32,
    pub duration_ms: u64,
    pub created_at_epoch_secs: u64,
    pub created_at: Instant,
}

/// Public JSON response returned by `GET /v1/jobs/{id}` to the owning tenant.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobSummaryResponse {
    pub job_id: String,
    pub tenant_id: String,
    pub status: String,
    pub profile: String,
    pub mode: BatchMode,
    pub retention: String,
    pub files: Vec<BatchFileSummary>,
    pub total_pages: u32,
    pub duration_ms: u64,
    pub created_at_epoch_secs: u64,
}

impl From<&JobRecord> for JobSummaryResponse {
    fn from(r: &JobRecord) -> Self {
        Self {
            job_id: r.job_id.clone(),
            tenant_id: r.tenant_id.clone(),
            status: r.status.clone(),
            profile: r.profile.clone(),
            mode: r.mode,
            retention: "none".to_string(),
            files: r.files.clone(),
            total_pages: r.total_pages,
            duration_ms: r.duration_ms,
            created_at_epoch_secs: r.created_at_epoch_secs,
        }
    }
}

#[derive(Debug, Default)]
struct JobStoreInner {
    records: HashMap<String, JobRecord>,
    order: VecDeque<String>,
}

/// Bounded in-memory store with TTL eviction and strict tenant isolation.
#[derive(Debug)]
pub struct JobStore {
    max_entries: usize,
    ttl: Duration,
    inner: Mutex<JobStoreInner>,
}

impl JobStore {
    pub fn new(max_entries: usize, ttl: Duration) -> Self {
        Self {
            max_entries: max_entries.max(1),
            ttl,
            inner: Mutex::new(JobStoreInner::default()),
        }
    }

    /// Generate an unpredictable job identifier (`job_<32 hex chars>`).
    pub fn generate_job_id(tenant_id: &str) -> String {
        let mut hasher = Sha256::new();
        let seq = JOB_COUNTER.fetch_add(1, Ordering::Relaxed);
        hasher.update(seq.to_le_bytes());

        let now_nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        hasher.update(now_nanos.to_le_bytes());
        hasher.update(tenant_id.as_bytes());

        // Mix per-call randomized hash state plus OS random bytes when available.
        let mut rs_hasher = RandomState::new().build_hasher();
        rs_hasher.write_u64(seq);
        hasher.update(rs_hasher.finish().to_le_bytes());

        if let Ok(mut f) = std::fs::File::open("/dev/urandom") {
            use std::io::Read;
            let mut entropy = [0u8; 16];
            if f.read_exact(&mut entropy).is_ok() {
                hasher.update(entropy);
            }
        }

        let digest = hasher.finalize();
        format!("job_{}", hex::encode(&digest[..16]))
    }

    /// Insert a job summary record, evicting expired entries and oldest entries over capacity.
    pub fn insert(&self, record: JobRecord) {
        let now = Instant::now();
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        self.evict_expired_locked(&mut guard, now);

        while guard.records.len() >= self.max_entries {
            if let Some(oldest_id) = guard.order.pop_front() {
                guard.records.remove(&oldest_id);
            } else {
                break;
            }
        }

        let id = record.job_id.clone();
        guard.records.insert(id.clone(), record);
        guard.order.push_back(id);
    }

    /// Fetch a job summary ONLY if it exists, has not expired, and belongs to `tenant_id`.
    pub fn get_for_tenant(&self, job_id: &str, tenant_id: &str) -> Option<JobSummaryResponse> {
        let now = Instant::now();
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        self.evict_expired_locked(&mut guard, now);

        let record = guard.records.get(job_id)?;
        if record.tenant_id != tenant_id {
            return None;
        }
        Some(JobSummaryResponse::from(record))
    }

    /// Number of currently stored (non-expired) job summaries.
    pub fn len(&self) -> usize {
        let now = Instant::now();
        let mut guard = self
            .inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        self.evict_expired_locked(&mut guard, now);
        guard.records.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn evict_expired_locked(&self, inner: &mut JobStoreInner, now: Instant) {
        let ttl = self.ttl;
        while let Some(front_id) = inner.order.front() {
            let expired = match inner.records.get(front_id) {
                Some(rec) => now.saturating_duration_since(rec.created_at) >= ttl,
                None => true,
            };
            if expired {
                if let Some(id) = inner.order.pop_front() {
                    inner.records.remove(&id);
                }
            } else {
                break;
            }
        }
    }
}

/// Current Unix epoch timestamp in seconds.
pub fn now_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
