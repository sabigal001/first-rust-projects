use std::fs;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use crate::config::{HttpMethod, TargetUrl};
use crate::error::{PulseError, PulseResult};
use crate::http::send_http_request;
use crate::stats::{MatrixEntry, MatrixSummary};

/// Reads newline-separated HTTP URLs from `file_path` and probes all endpoints concurrently.
pub fn run_matrix(file_path: &str, timeout_ms: u64) -> PulseResult<MatrixSummary> {
    let raw = fs::read_to_string(file_path)?;
    let urls: Vec<String> = raw
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(String::from)
        .collect();

    if urls.is_empty() {
        return Err(PulseError::InvalidArgument(format!(
            "No target URLs found in '{file_path}'"
        )));
    }

    let timeout = Duration::from_millis(timeout_ms);
    let (tx, rx) = mpsc::channel::<(usize, MatrixEntry)>();

    thread::scope(|scope| {
        for (idx, url_str) in urls.iter().enumerate() {
            let worker_tx = tx.clone();
            scope.spawn(move || {
                let entry = match TargetUrl::parse(url_str) {
                    Ok(target) => {
                        match send_http_request(&target, HttpMethod::Get, &[], None, timeout) {
                            Ok(probe) => MatrixEntry {
                                url: url_str.clone(),
                                ok: (200..400).contains(&probe.status_code),
                                status_code: Some(probe.status_code),
                                latency_ms: probe.latency_ms,
                                error: None,
                            },
                            Err(err) => MatrixEntry {
                                url: url_str.clone(),
                                ok: false,
                                status_code: None,
                                latency_ms: 0.0,
                                error: Some(err.to_string()),
                            },
                        }
                    }
                    Err(err) => MatrixEntry {
                        url: url_str.clone(),
                        ok: false,
                        status_code: None,
                        latency_ms: 0.0,
                        error: Some(err.to_string()),
                    },
                };
                let _ = worker_tx.send((idx, entry));
            });
        }
    });

    drop(tx);

    let mut ordered: Vec<(usize, MatrixEntry)> = rx.into_iter().collect();
    ordered.sort_by_key(|(idx, _)| *idx);

    let entries: Vec<MatrixEntry> = ordered.into_iter().map(|(_, e)| e).collect();
    let healthy = entries.iter().filter(|e| e.ok).count();
    let unhealthy = entries.len().saturating_sub(healthy);

    Ok(MatrixSummary {
        entries,
        healthy,
        unhealthy,
    })
}
