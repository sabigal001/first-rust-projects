use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use crate::config::{HttpHeader, HttpMethod, TargetUrl};
use crate::http::{send_http_request, ProbeOutcome};
use crate::stats::{BenchInput, BenchSummary};

/// Request configuration passed to `run_benchmark`.
pub struct BenchConfig<'a> {
    pub target: &'a TargetUrl,
    pub method: HttpMethod,
    pub headers: &'a [HttpHeader],
    pub body: Option<&'a str>,
    pub total_requests: usize,
    pub concurrency: usize,
    pub timeout_ms: u64,
}

/// Runs `total_requests` HTTP requests concurrently across `concurrency` OS threads.
pub fn run_benchmark(cfg: &BenchConfig<'_>) -> BenchSummary {
    let timeout = Duration::from_millis(cfg.timeout_ms);
    let next_index = AtomicUsize::new(0);
    let (tx, rx) = mpsc::channel::<Result<ProbeOutcome, String>>();
    let wall_start = Instant::now();

    thread::scope(|scope| {
        for _ in 0..cfg.concurrency {
            let worker_tx = tx.clone();
            let index_ref = &next_index;
            scope.spawn(move || loop {
                let current = index_ref.fetch_add(1, Ordering::Relaxed);
                if current >= cfg.total_requests {
                    break;
                }
                let outcome = send_http_request(
                    cfg.target,
                    cfg.method,
                    cfg.headers,
                    cfg.body,
                    timeout,
                )
                .map_err(|e| e.to_string());
                let _ = worker_tx.send(outcome);
            });
        }
    });

    drop(tx);

    let total_wall_ms = wall_start.elapsed().as_secs_f64() * 1000.0;
    let mut latencies_ms = Vec::with_capacity(cfg.total_requests);
    let mut status_counts: BTreeMap<u16, usize> = BTreeMap::new();
    let mut sample_errors: Vec<String> = Vec::new();
    let mut total_bytes: usize = 0;

    for result in rx {
        match result {
            Ok(probe) => {
                latencies_ms.push(probe.latency_ms);
                total_bytes += probe.bytes_received;
                *status_counts.entry(probe.status_code).or_insert(0) += 1;
            }
            Err(err_msg) => {
                if sample_errors.len() < 5 {
                    sample_errors.push(err_msg);
                }
            }
        }
    }

    BenchSummary::from_samples(BenchInput {
        target_url: cfg.target.raw.clone(),
        total_requests: cfg.total_requests,
        concurrency: cfg.concurrency,
        total_wall_ms,
        latencies_ms,
        total_bytes,
        status_counts,
        sample_errors,
    })
}
