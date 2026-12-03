//! Per-tenant sliding-window rate limiter.

use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Outcome of a rate-limit check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RateLimitDecision {
    Allowed { remaining: u32 },
    Exceeded { retry_after_secs: u64 },
}

/// Thread-safe per-tenant sliding-window rate limiter.
#[derive(Debug)]
pub struct RateLimiter {
    max_requests: u32,
    window: Duration,
    buckets: Mutex<HashMap<String, VecDeque<Instant>>>,
}

impl RateLimiter {
    /// Create a rate limiter allowing `max_requests` per `window` for each tenant.
    pub fn new(max_requests: u32, window: Duration) -> Self {
        Self {
            max_requests: max_requests.max(1),
            window,
            buckets: Mutex::new(HashMap::new()),
        }
    }

    /// Create a rate limiter with a 60-second sliding window.
    pub fn per_minute(max_requests_per_min: u32) -> Self {
        Self::new(max_requests_per_min, Duration::from_secs(60))
    }

    /// Check and record a request for `tenant_id` at the current instant.
    pub fn check(&self, tenant_id: &str) -> RateLimitDecision {
        self.check_at(tenant_id, Instant::now())
    }

    /// Check and record a request at an explicit `now` timestamp.
    pub fn check_at(&self, tenant_id: &str, now: Instant) -> RateLimitDecision {
        let mut map = self
            .buckets
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());

        // Opportunistically drop stale empty buckets when map grows.
        if map.len() > 256 {
            let window = self.window;
            map.retain(|_, q| {
                while let Some(&front) = q.front() {
                    if now.saturating_duration_since(front) >= window {
                        q.pop_front();
                    } else {
                        break;
                    }
                }
                !q.is_empty()
            });
        }

        let bucket = map.entry(tenant_id.to_string()).or_default();
        while let Some(&front) = bucket.front() {
            if now.saturating_duration_since(front) >= self.window {
                bucket.pop_front();
            } else {
                break;
            }
        }

        if bucket.len() as u32 >= self.max_requests {
            let oldest = bucket.front().copied().unwrap_or(now);
            let elapsed = now.saturating_duration_since(oldest);
            let remaining = self.window.saturating_sub(elapsed);
            // Round up to whole seconds, minimum 1s.
            let retry_after_secs = remaining
                .as_secs()
                .saturating_add(u64::from(remaining.subsec_nanos() > 0))
                .max(1);
            return RateLimitDecision::Exceeded { retry_after_secs };
        }

        bucket.push_back(now);
        let remaining = self.max_requests.saturating_sub(bucket.len() as u32);
        RateLimitDecision::Allowed { remaining }
    }
}
