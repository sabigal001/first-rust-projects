use std::fs;

use crate::error::{PulseError, PulseResult};
use crate::stats::{BenchSummary, DiffSummary, JsonFormatter, ReportFormatter};

/// Saves a benchmark summary as JSON so future runs can diff against it.
pub fn save_snapshot(path: &str, summary: &BenchSummary) -> PulseResult<()> {
    let json = JsonFormatter.format_bench(summary);
    fs::write(path, json)?;
    Ok(())
}

/// Compares two saved JSON snapshots (`baseline` vs `current`) without external JSON crates.
pub fn diff_snapshots(baseline_path: &str, current_path: &str) -> PulseResult<DiffSummary> {
    let base_raw = fs::read_to_string(baseline_path)?;
    let curr_raw = fs::read_to_string(current_path)?;

    let base_p50 = extract_f64(&base_raw, "\"p50\":")?;
    let curr_p50 = extract_f64(&curr_raw, "\"p50\":")?;
    let base_p95 = extract_f64(&base_raw, "\"p95\":")?;
    let curr_p95 = extract_f64(&curr_raw, "\"p95\":")?;
    let base_rps = extract_f64(&base_raw, "\"rps\":")?;
    let curr_rps = extract_f64(&curr_raw, "\"rps\":")?;
    let base_failed = extract_usize(&base_raw, "\"failed\":")?;
    let curr_failed = extract_usize(&curr_raw, "\"failed\":")?;

    Ok(DiffSummary {
        baseline_label: baseline_path.to_string(),
        current_label: current_path.to_string(),
        base_p50_ms: base_p50,
        curr_p50_ms: curr_p50,
        base_p95_ms: base_p95,
        curr_p95_ms: curr_p95,
        base_rps,
        curr_rps,
        base_failed,
        curr_failed,
    })
}

fn extract_token<'a>(json: &'a str, key: &str) -> PulseResult<&'a str> {
    let start = json
        .find(key)
        .ok_or_else(|| PulseError::InvalidArgument(format!("Missing field {key} in snapshot")))?
        + key.len();
    let rest = json[start..].trim_start();
    let end = rest
        .find([',', '}', ']'])
        .unwrap_or(rest.len());
    Ok(rest[..end].trim())
}

fn extract_f64(json: &str, key: &str) -> PulseResult<f64> {
    let tok = extract_token(json, key)?;
    tok.parse::<f64>()
        .map_err(|_| PulseError::InvalidArgument(format!("Invalid number for {key}: {tok}")))
}

fn extract_usize(json: &str, key: &str) -> PulseResult<usize> {
    let tok = extract_token(json, key)?;
    Ok(tok.parse::<usize>()?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stats::BenchInput;
    use std::collections::BTreeMap;

    #[test]
    fn parses_saved_snapshot_fields() {
        let summary = BenchSummary::from_samples(BenchInput {
            target_url: "http://127.0.0.1:8000/".to_string(),
            total_requests: 10,
            concurrency: 2,
            total_wall_ms: 100.0,
            latencies_ms: vec![10.0, 20.0, 30.0],
            total_bytes: 300,
            status_counts: BTreeMap::new(),
            sample_errors: vec![],
        });
        let json = JsonFormatter.format_bench(&summary);
        assert!((extract_f64(&json, "\"p50\":").unwrap() - 20.0).abs() < f64::EPSILON);
        assert_eq!(extract_usize(&json, "\"failed\":").unwrap(), 7);
    }
}
