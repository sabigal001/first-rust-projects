use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use crate::config::TargetUrl;
use crate::http::{send_http_get, ProbeOutcome};
use crate::stats::BenchSummary;

/// Runs `total_requests` HTTP GET probes across `concurrency` OS threads.
///
/// Demonstrates Rust's "fearless concurrency":
/// - `AtomicUsize` safely coordinates work distribution without a Mutex lock.
/// - `thread::scope` guarantees all worker threads finish before returning,
///   allowing workers to borrow `&target` directly without `Arc` overhead.
/// - `mpsc::channel` streams each worker's `Result<ProbeOutcome, ...>` back to the collector.
pub fn run_benchmark(
    target: &TargetUrl,
    total_requests: usize,
    concurrency: usize,
    timeout_ms: u64,
) -> BenchSummary {
    let timeout = Duration::from_millis(timeout_ms);
    let next_index = AtomicUsize::new(0);
    let (tx, rx) = mpsc::channel::<Result<ProbeOutcome, String>>();
    let wall_start = Instant::now();

    thread::scope(|scope| {
        for _ in 0..concurrency {
            let worker_tx = tx.clone();
            let index_ref = &next_index;
            scope.spawn(move || loop {
                let current = index_ref.fetch_add(1, Ordering::Relaxed);
                if current >= total_requests {
                    break;
                }
                let outcome = send_http_get(target, timeout).map_err(|e| e.to_string());
                let _ = worker_tx.send(outcome);
            });
        }
    });

    // Drop the original sender so `rx` closes cleanly once all workers exit.
    drop(tx);

    let total_wall_ms = wall_start.elapsed().as_secs_f64() * 1000.0;
    let mut latencies_ms = Vec::with_capacity(total_requests);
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

    BenchSummary::from_samples(
        target.raw.clone(),
        total_requests,
        concurrency,
        total_wall_ms,
        latencies_ms,
        total_bytes,
        status_counts,
        sample_errors,
    )
}
