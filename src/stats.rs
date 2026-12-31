use std::collections::BTreeMap;

/// Trait demonstrating Rust polymorphism (static/dynamic dispatch) for formatting reports.
pub trait ReportFormatter {
    fn format_bench(&self, summary: &BenchSummary) -> String;
    fn format_logs(&self, summary: &LogSummary) -> String;
}

#[derive(Debug, Clone)]
pub struct BenchSummary {
    pub target_url: String,
    pub total_requests: usize,
    pub concurrency: usize,
    pub succeeded: usize,
    pub failed: usize,
    pub total_wall_ms: f64,
    pub rps: f64,
    pub min_ms: f64,
    pub mean_ms: f64,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub max_ms: f64,
    pub total_bytes: usize,
    pub status_counts: BTreeMap<u16, usize>,
    pub sample_errors: Vec<String>,
}

impl BenchSummary {
    pub fn from_samples(
        target_url: String,
        total_requests: usize,
        concurrency: usize,
        total_wall_ms: f64,
        mut latencies_ms: Vec<f64>,
        total_bytes: usize,
        status_counts: BTreeMap<u16, usize>,
        sample_errors: Vec<String>,
    ) -> Self {
        let succeeded = latencies_ms.len();
        let failed = total_requests.saturating_sub(succeeded);
        let rps = if total_wall_ms > 0.0 {
            (total_requests as f64) / (total_wall_ms / 1000.0)
        } else {
            0.0
        };

        latencies_ms.sort_by(|a, b| a.total_cmp(b));

        let (min_ms, mean_ms, p50_ms, p95_ms, max_ms) = if latencies_ms.is_empty() {
            (0.0, 0.0, 0.0, 0.0, 0.0)
        } else {
            let sum: f64 = latencies_ms.iter().sum();
            let mean = sum / (latencies_ms.len() as f64);
            (
                latencies_ms[0],
                mean,
                percentile(&latencies_ms, 0.50),
                percentile(&latencies_ms, 0.95),
                latencies_ms[latencies_ms.len() - 1],
            )
        };

        Self {
            target_url,
            total_requests,
            concurrency,
            succeeded,
            failed,
            total_wall_ms,
            rps,
            min_ms,
            mean_ms,
            p50_ms,
            p95_ms,
            max_ms,
            total_bytes,
            status_counts,
            sample_errors,
        }
    }
}

#[derive(Debug, Clone)]
pub struct LogSummary {
    pub file_path: String,
    pub total_lines: usize,
    pub parsed_entries: usize,
    pub slow_threshold_ms: u64,
    pub slow_requests: usize,
    pub status_counts: BTreeMap<u16, usize>,
    pub top_paths: Vec<(String, usize)>,
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = ((sorted.len() - 1) as f64 * p).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

pub struct TerminalFormatter;

impl ReportFormatter for TerminalFormatter {
    fn format_bench(&self, s: &BenchSummary) -> String {
        let mut out = String::new();
        out.push_str("=== PulseCheck Benchmark Report ===\n");
        out.push_str(&format!("Target      : {}\n", s.target_url));
        out.push_str(&format!(
            "Requests    : {} total ({} ok, {} failed) @ concurrency {}\n",
            s.total_requests, s.succeeded, s.failed, s.concurrency
        ));
        out.push_str(&format!(
            "Throughput  : {:.2} req/s  (wall: {:.1} ms, bytes: {})\n",
            s.rps, s.total_wall_ms, s.total_bytes
        ));
        out.push_str(&format!(
            "Latency (ms): min {:.2} | mean {:.2} | p50 {:.2} | p95 {:.2} | max {:.2}\n",
            s.min_ms, s.mean_ms, s.p50_ms, s.p95_ms, s.max_ms
        ));

        if !s.status_counts.is_empty() {
            out.push_str("Status Codes:\n");
            for (code, count) in &s.status_counts {
                out.push_str(&format!("  HTTP {code}: {count}\n"));
            }
        }

        if !s.sample_errors.is_empty() {
            out.push_str("Sample Errors:\n");
            for err in &s.sample_errors {
                out.push_str(&format!("  - {err}\n"));
            }
        }
        out
    }

    fn format_logs(&self, s: &LogSummary) -> String {
        let mut out = String::new();
        out.push_str("=== PulseCheck Log Analysis ===\n");
        out.push_str(&format!("File        : {}\n", s.file_path));
        out.push_str(&format!(
            "Lines       : {} total ({} matched HTTP entries)\n",
            s.total_lines, s.parsed_entries
        ));
        out.push_str(&format!(
            "Slow (>{}ms): {}\n",
            s.slow_threshold_ms, s.slow_requests
        ));

        if !s.status_counts.is_empty() {
            out.push_str("Status Distribution:\n");
            for (code, count) in &s.status_counts {
                out.push_str(&format!("  HTTP {code}: {count}\n"));
            }
        }

        if !s.top_paths.is_empty() {
            out.push_str("Top Paths:\n");
            for (path, count) in &s.top_paths {
                out.push_str(&format!("  {count:>4}x  {path}\n"));
            }
        }
        out
    }
}

pub struct JsonFormatter;

impl ReportFormatter for JsonFormatter {
    fn format_bench(&self, s: &BenchSummary) -> String {
        let statuses: Vec<String> = s
            .status_counts
            .iter()
            .map(|(k, v)| format!("\"{k}\":{v}"))
            .collect();
        format!(
            "{{\"target\":\"{}\",\"total_requests\":{},\"succeeded\":{},\"failed\":{},\"rps\":{:.2},\"latency_ms\":{{\"min\":{:.2},\"mean\":{:.2},\"p50\":{:.2},\"p95\":{:.2},\"max\":{:.2}}},\"statuses\":{{{}}}}}",
            escape_json(&s.target_url),
            s.total_requests,
            s.succeeded,
            s.failed,
            s.rps,
            s.min_ms,
            s.mean_ms,
            s.p50_ms,
            s.p95_ms,
            s.max_ms,
            statuses.join(",")
        )
    }

    fn format_logs(&self, s: &LogSummary) -> String {
        let statuses: Vec<String> = s
            .status_counts
            .iter()
            .map(|(k, v)| format!("\"{k}\":{v}"))
            .collect();
        let paths: Vec<String> = s
            .top_paths
            .iter()
            .map(|(p, c)| format!("{{\"path\":\"{}\",\"count\":{c}}}", escape_json(p)))
            .collect();
        format!(
            "{{\"file\":\"{}\",\"total_lines\":{},\"parsed_entries\":{},\"slow_requests\":{},\"statuses\":{{{}}},\"top_paths\":[{}]}}",
            escape_json(&s.file_path),
            s.total_lines,
            s.parsed_entries,
            s.slow_requests,
            statuses.join(","),
            paths.join(",")
        )
    }
}

fn escape_json(input: &str) -> String {
    input
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_percentiles_accurately() {
        let mut counts = BTreeMap::new();
        counts.insert(200, 5);
        let summary = BenchSummary::from_samples(
            "http://127.0.0.1:8000/api/health/".to_string(),
            5,
            2,
            100.0,
            vec![50.0, 10.0, 30.0, 20.0, 40.0],
            500,
            counts,
            vec![],
        );
        assert_eq!(summary.min_ms, 10.0);
        assert_eq!(summary.p50_ms, 30.0);
        assert_eq!(summary.p95_ms, 50.0);
        assert_eq!(summary.max_ms, 50.0);
        assert_eq!(summary.mean_ms, 30.0);
    }

    #[test]
    fn formats_json_report() {
        let mut counts = BTreeMap::new();
        counts.insert(200, 2);
        let summary = BenchSummary::from_samples(
            "http://localhost/".to_string(),
            2,
            1,
            50.0,
            vec![12.0, 18.0],
            120,
            counts,
            vec![],
        );
        let json = JsonFormatter.format_bench(&summary);
        assert!(json.contains("\"total_requests\":2"));
        assert!(json.contains("\"200\":2"));
    }
}
