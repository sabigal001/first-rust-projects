use std::collections::BTreeMap;
use std::fmt::Write as _;

/// Trait demonstrating Rust polymorphism for formatting benchmark, log, matrix, and diff reports.
pub trait ReportFormatter {
    fn format_bench(&self, summary: &BenchSummary) -> String;
    fn format_logs(&self, summary: &LogSummary) -> String;
    fn format_matrix(&self, summary: &MatrixSummary) -> String;
    fn format_diff(&self, summary: &DiffSummary) -> String;
}

/// Input container passed to `BenchSummary::from_samples` (keeps argument count clean).
#[derive(Debug, Clone)]
pub struct BenchInput {
    pub target_url: String,
    pub total_requests: usize,
    pub concurrency: usize,
    pub total_wall_ms: f64,
    pub latencies_ms: Vec<f64>,
    pub total_bytes: usize,
    pub status_counts: BTreeMap<u16, usize>,
    pub sample_errors: Vec<String>,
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
    pub histogram_buckets: Vec<(String, usize)>,
}

impl BenchSummary {
    pub fn from_samples(mut input: BenchInput) -> Self {
        let succeeded = input.latencies_ms.len();
        let failed = input.total_requests.saturating_sub(succeeded);
        let rps = if input.total_wall_ms > 0.0 {
            (input.total_requests as f64) / (input.total_wall_ms / 1000.0)
        } else {
            0.0
        };

        input.latencies_ms.sort_by(|a, b| a.total_cmp(b));

        let (min_ms, mean_ms, p50_ms, p95_ms, max_ms) = if input.latencies_ms.is_empty() {
            (0.0, 0.0, 0.0, 0.0, 0.0)
        } else {
            let sum: f64 = input.latencies_ms.iter().sum();
            let mean = sum / (input.latencies_ms.len() as f64);
            (
                input.latencies_ms[0],
                mean,
                percentile(&input.latencies_ms, 0.50),
                percentile(&input.latencies_ms, 0.95),
                input.latencies_ms[input.latencies_ms.len() - 1],
            )
        };

        let histogram_buckets = build_histogram(&input.latencies_ms);

        Self {
            target_url: input.target_url,
            total_requests: input.total_requests,
            concurrency: input.concurrency,
            succeeded,
            failed,
            total_wall_ms: input.total_wall_ms,
            rps,
            min_ms,
            mean_ms,
            p50_ms,
            p95_ms,
            max_ms,
            total_bytes: input.total_bytes,
            status_counts: input.status_counts,
            sample_errors: input.sample_errors,
            histogram_buckets,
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

#[derive(Debug, Clone)]
pub struct MatrixEntry {
    pub url: String,
    pub ok: bool,
    pub status_code: Option<u16>,
    pub latency_ms: f64,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub struct MatrixSummary {
    pub entries: Vec<MatrixEntry>,
    pub healthy: usize,
    pub unhealthy: usize,
}

#[derive(Debug, Clone)]
pub struct DiffSummary {
    pub baseline_label: String,
    pub current_label: String,
    pub base_p50_ms: f64,
    pub curr_p50_ms: f64,
    pub base_p95_ms: f64,
    pub curr_p95_ms: f64,
    pub base_rps: f64,
    pub curr_rps: f64,
    pub base_failed: usize,
    pub curr_failed: usize,
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let idx = ((sorted.len() - 1) as f64 * p).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

fn build_histogram(sorted: &[f64]) -> Vec<(String, usize)> {
    let mut b1 = 0; // < 25ms
    let mut b2 = 0; // 25-100ms
    let mut b3 = 0; // 100-300ms
    let mut b4 = 0; // > 300ms
    for &ms in sorted {
        if ms < 25.0 {
            b1 += 1;
        } else if ms < 100.0 {
            b2 += 1;
        } else if ms < 300.0 {
            b3 += 1;
        } else {
            b4 += 1;
        }
    }
    vec![
        ("< 25ms".to_string(), b1),
        ("25-100ms".to_string(), b2),
        ("100-300ms".to_string(), b3),
        ("> 300ms".to_string(), b4),
    ]
}

pub fn render_sparkline(samples: &[f64]) -> String {
    if samples.is_empty() {
        return String::new();
    }
    const BARS: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let max_val = samples.iter().copied().fold(0.0_f64, f64::max).max(1.0);
    samples
        .iter()
        .map(|&v| {
            let norm = (v / max_val).clamp(0.0, 1.0);
            let idx = (norm * 7.0).round() as usize;
            BARS[idx.min(7)]
        })
        .collect()
}

pub struct TerminalFormatter;

impl ReportFormatter for TerminalFormatter {
    fn format_bench(&self, s: &BenchSummary) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "=== PulseCheck Benchmark Report ===");
        let _ = writeln!(out, "Target      : {}", s.target_url);
        let _ = writeln!(
            out,
            "Requests    : {} total ({} ok, {} failed) @ concurrency {}",
            s.total_requests, s.succeeded, s.failed, s.concurrency
        );
        let _ = writeln!(
            out,
            "Throughput  : {:.2} req/s  (wall: {:.1} ms, bytes: {})",
            s.rps, s.total_wall_ms, s.total_bytes
        );
        let _ = writeln!(
            out,
            "Latency (ms): min {:.2} | mean {:.2} | p50 {:.2} | p95 {:.2} | max {:.2}",
            s.min_ms, s.mean_ms, s.p50_ms, s.p95_ms, s.max_ms
        );

        if s.succeeded > 0 {
            let _ = writeln!(out, "Histogram:");
            for (label, count) in &s.histogram_buckets {
                let width = ((*count as f64 / s.succeeded as f64) * 20.0).round() as usize;
                let bar: String = "█".repeat(width);
                let _ = writeln!(out, "  {label:<9} | {bar:<20} {count}");
            }
        }

        if !s.status_counts.is_empty() {
            let _ = writeln!(out, "Status Codes:");
            for (code, count) in &s.status_counts {
                let _ = writeln!(out, "  HTTP {code}: {count}");
            }
        }

        if !s.sample_errors.is_empty() {
            let _ = writeln!(out, "Sample Errors:");
            for err in &s.sample_errors {
                let _ = writeln!(out, "  - {err}");
            }
        }
        out
    }

    fn format_logs(&self, s: &LogSummary) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "=== PulseCheck Log Analysis ===");
        let _ = writeln!(out, "File        : {}", s.file_path);
        let _ = writeln!(
            out,
            "Lines       : {} total ({} matched HTTP entries)",
            s.total_lines, s.parsed_entries
        );
        let _ = writeln!(
            out,
            "Slow (>{}ms): {}",
            s.slow_threshold_ms, s.slow_requests
        );

        if !s.status_counts.is_empty() {
            let _ = writeln!(out, "Status Distribution:");
            for (code, count) in &s.status_counts {
                let _ = writeln!(out, "  HTTP {code}: {count}");
            }
        }

        if !s.top_paths.is_empty() {
            let _ = writeln!(out, "Top Paths:");
            for (path, count) in &s.top_paths {
                let _ = writeln!(out, "  {count:>4}x  {path}");
            }
        }
        out
    }

    fn format_matrix(&self, s: &MatrixSummary) -> String {
        let mut out = String::new();
        let _ = writeln!(
            out,
            "=== PulseCheck Health Matrix ({} up, {} down) ===",
            s.healthy, s.unhealthy
        );
        for e in &s.entries {
            if let Some(code) = e.status_code {
                let tag = if e.ok { "UP  " } else { "WARN" };
                let _ = writeln!(out, "[{tag}] HTTP {code} ({:>6.1}ms)  {}", e.latency_ms, e.url);
            } else {
                let err = e.error.as_deref().unwrap_or("unreachable");
                let _ = writeln!(
                    out,
                    "[DOWN] ERROR    ({:>6.1}ms)  {} -> {err}",
                    e.latency_ms, e.url
                );
            }
        }
        out
    }

    fn format_diff(&self, d: &DiffSummary) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "=== PulseCheck Regression Diff ===");
        let _ = writeln!(out, "Baseline : {}", d.baseline_label);
        let _ = writeln!(out, "Current  : {}", d.current_label);
        let _ = writeln!(
            out,
            "p50 (ms) : {:.2} -> {:.2} ({:+.1}%)",
            d.base_p50_ms,
            d.curr_p50_ms,
            pct_delta(d.base_p50_ms, d.curr_p50_ms)
        );
        let _ = writeln!(
            out,
            "p95 (ms) : {:.2} -> {:.2} ({:+.1}%)",
            d.base_p95_ms,
            d.curr_p95_ms,
            pct_delta(d.base_p95_ms, d.curr_p95_ms)
        );
        let _ = writeln!(
            out,
            "RPS      : {:.2} -> {:.2} ({:+.1}%)",
            d.base_rps,
            d.curr_rps,
            pct_delta(d.base_rps, d.curr_rps)
        );
        let _ = writeln!(out, "Failed   : {} -> {}", d.base_failed, d.curr_failed);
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

    fn format_matrix(&self, s: &MatrixSummary) -> String {
        let items: Vec<String> = s
            .entries
            .iter()
            .map(|e| {
                format!(
                    "{{\"url\":\"{}\",\"ok\":{},\"status\":{},\"latency_ms\":{:.2}}}",
                    escape_json(&e.url),
                    e.ok,
                    e.status_code.map_or("null".to_string(), |c| c.to_string()),
                    e.latency_ms
                )
            })
            .collect();
        format!(
            "{{\"healthy\":{},\"unhealthy\":{},\"entries\":[{}]}}",
            s.healthy,
            s.unhealthy,
            items.join(",")
        )
    }

    fn format_diff(&self, d: &DiffSummary) -> String {
        format!(
            "{{\"baseline\":\"{}\",\"current\":\"{}\",\"p50_delta_pct\":{:.1},\"p95_delta_pct\":{:.1},\"rps_delta_pct\":{:.1},\"failed_delta\":{}}}",
            escape_json(&d.baseline_label),
            escape_json(&d.current_label),
            pct_delta(d.base_p50_ms, d.curr_p50_ms),
            pct_delta(d.base_p95_ms, d.curr_p95_ms),
            pct_delta(d.base_rps, d.curr_rps),
            (d.curr_failed as isize) - (d.base_failed as isize)
        )
    }
}

pub struct MarkdownFormatter;

impl ReportFormatter for MarkdownFormatter {
    fn format_bench(&self, s: &BenchSummary) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "## PulseCheck Benchmark: `{}`\n", s.target_url);
        let _ = writeln!(out, "| Metric | Value |");
        let _ = writeln!(out, "| :--- | :--- |");
        let _ = writeln!(
            out,
            "| Requests | {} ({} ok, {} failed) |",
            s.total_requests, s.succeeded, s.failed
        );
        let _ = writeln!(out, "| Throughput | {:.2} req/s |", s.rps);
        let _ = writeln!(out, "| p50 Latency | {:.2} ms |", s.p50_ms);
        let _ = writeln!(out, "| p95 Latency | {:.2} ms |", s.p95_ms);
        let _ = writeln!(out, "| Max Latency | {:.2} ms |", s.max_ms);
        out
    }

    fn format_logs(&self, s: &LogSummary) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "## Log Analysis: `{}`\n", s.file_path);
        let _ = writeln!(
            out,
            "- Total lines: **{}** ({} parsed HTTP entries)\n- Slow requests (>{}ms): **{}**",
            s.total_lines, s.parsed_entries, s.slow_threshold_ms, s.slow_requests
        );
        out
    }

    fn format_matrix(&self, s: &MatrixSummary) -> String {
        let mut out = String::new();
        let _ = writeln!(
            out,
            "## Endpoint Health Matrix ({} up, {} down)\n",
            s.healthy, s.unhealthy
        );
        let _ = writeln!(out, "| Endpoint | Status | Latency |");
        let _ = writeln!(out, "| :--- | :--- | :--- |");
        for e in &s.entries {
            let status = e
                .status_code
                .map_or("DOWN".to_string(), |c| format!("HTTP {c}"));
            let _ = writeln!(out, "| `{}` | {status} | {:.1} ms |", e.url, e.latency_ms);
        }
        out
    }

    fn format_diff(&self, d: &DiffSummary) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "## Regression Diff\n");
        let _ = writeln!(out, "| Metric | Baseline | Current | Delta |");
        let _ = writeln!(out, "| :--- | :--- | :--- | :--- |");
        let _ = writeln!(
            out,
            "| p50 | {:.2} ms | {:.2} ms | {:+.1}% |",
            d.base_p50_ms,
            d.curr_p50_ms,
            pct_delta(d.base_p50_ms, d.curr_p50_ms)
        );
        let _ = writeln!(
            out,
            "| p95 | {:.2} ms | {:.2} ms | {:+.1}% |",
            d.base_p95_ms,
            d.curr_p95_ms,
            pct_delta(d.base_p95_ms, d.curr_p95_ms)
        );
        let _ = writeln!(
            out,
            "| Throughput | {:.2} req/s | {:.2} req/s | {:+.1}% |",
            d.base_rps,
            d.curr_rps,
            pct_delta(d.base_rps, d.curr_rps)
        );
        out
    }
}

pub struct CsvFormatter;

impl ReportFormatter for CsvFormatter {
    fn format_bench(&self, s: &BenchSummary) -> String {
        format!(
            "target,requests,succeeded,failed,rps,min_ms,mean_ms,p50_ms,p95_ms,max_ms\n\"{}\",{},{},{},{:.2},{:.2},{:.2},{:.2},{:.2},{:.2}",
            s.target_url,
            s.total_requests,
            s.succeeded,
            s.failed,
            s.rps,
            s.min_ms,
            s.mean_ms,
            s.p50_ms,
            s.p95_ms,
            s.max_ms
        )
    }

    fn format_logs(&self, s: &LogSummary) -> String {
        format!(
            "file,total_lines,parsed_entries,slow_threshold_ms,slow_requests\n\"{}\",{},{},{},{}",
            s.file_path, s.total_lines, s.parsed_entries, s.slow_threshold_ms, s.slow_requests
        )
    }

    fn format_matrix(&self, s: &MatrixSummary) -> String {
        let mut out = String::from("url,ok,status,latency_ms\n");
        for e in &s.entries {
            let code = e.status_code.map_or(String::new(), |c| c.to_string());
            let _ = writeln!(out, "\"{}\",{},{},{:.2}", e.url, e.ok, code, e.latency_ms);
        }
        out
    }

    fn format_diff(&self, d: &DiffSummary) -> String {
        format!(
            "metric,baseline,current,delta_pct\np50_ms,{:.2},{:.2},{:+.1}\np95_ms,{:.2},{:.2},{:+.1}\nrps,{:.2},{:.2},{:+.1}",
            d.base_p50_ms,
            d.curr_p50_ms,
            pct_delta(d.base_p50_ms, d.curr_p50_ms),
            d.base_p95_ms,
            d.curr_p95_ms,
            pct_delta(d.base_p95_ms, d.curr_p95_ms),
            d.base_rps,
            d.curr_rps,
            pct_delta(d.base_rps, d.curr_rps)
        )
    }
}

fn pct_delta(base: f64, curr: f64) -> f64 {
    if base.abs() < f64::EPSILON {
        0.0
    } else {
        ((curr - base) / base) * 100.0
    }
}

pub fn escape_json(input: &str) -> String {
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
        let summary = BenchSummary::from_samples(BenchInput {
            target_url: "http://127.0.0.1:8000/api/health/".to_string(),
            total_requests: 5,
            concurrency: 2,
            total_wall_ms: 100.0,
            latencies_ms: vec![50.0, 10.0, 30.0, 20.0, 40.0],
            total_bytes: 500,
            status_counts: counts,
            sample_errors: vec![],
        });
        assert!((summary.min_ms - 10.0).abs() < f64::EPSILON);
        assert!((summary.p50_ms - 30.0).abs() < f64::EPSILON);
        assert!((summary.p95_ms - 50.0).abs() < f64::EPSILON);
        assert!((summary.max_ms - 50.0).abs() < f64::EPSILON);
        assert!((summary.mean_ms - 30.0).abs() < f64::EPSILON);
    }

    #[test]
    fn renders_sparkline_and_markdown() {
        let spark = render_sparkline(&[10.0, 50.0, 100.0]);
        assert_eq!(spark.chars().count(), 3);

        let md = MarkdownFormatter.format_bench(&BenchSummary::from_samples(BenchInput {
            target_url: "http://localhost/".to_string(),
            total_requests: 1,
            concurrency: 1,
            total_wall_ms: 20.0,
            latencies_ms: vec![15.0],
            total_bytes: 100,
            status_counts: BTreeMap::new(),
            sample_errors: vec![],
        }));
        assert!(md.contains("| p50 Latency |"));
    }
}
