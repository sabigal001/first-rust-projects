use std::collections::{BTreeMap, HashMap};
use std::fs::File;
use std::io::{BufRead, BufReader};

use crate::error::PulseResult;
use crate::stats::LogSummary;

/// Streams a server log file line-by-line via `BufReader` (constant memory usage).
///
/// Expected log line format (flexible):
/// `[2026-12-31 12:00:00] GET /api/v2/questions/ 200 18ms`
pub fn analyze_log_file(file_path: &str, slow_threshold_ms: u64) -> PulseResult<LogSummary> {
    let file = File::open(file_path)?;
    let reader = BufReader::new(file);

    let mut total_lines = 0;
    let mut parsed_entries = 0;
    let mut slow_requests = 0;
    let mut status_counts: BTreeMap<u16, usize> = BTreeMap::new();
    let mut path_counts: HashMap<String, usize> = HashMap::new();

    for line_res in reader.lines() {
        let line = line_res?;
        total_lines += 1;

        if let Some(entry) = parse_log_line(&line) {
            parsed_entries += 1;
            *status_counts.entry(entry.status).or_insert(0) += 1;
            *path_counts.entry(entry.path).or_insert(0) += 1;
            if entry.duration_ms > slow_threshold_ms {
                slow_requests += 1;
            }
        }
    }

    let mut top_paths: Vec<(String, usize)> = path_counts.into_iter().collect();
    top_paths.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    top_paths.truncate(5);

    Ok(LogSummary {
        file_path: file_path.to_string(),
        total_lines,
        parsed_entries,
        slow_threshold_ms,
        slow_requests,
        status_counts,
        top_paths,
    })
}

struct ParsedLogEntry {
    path: String,
    status: u16,
    duration_ms: u64,
}

fn parse_log_line(line: &str) -> Option<ParsedLogEntry> {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    let path = tokens.iter().find(|t| t.starts_with('/'))?.to_string();

    let status = tokens
        .iter()
        .filter_map(|t| t.parse::<u16>().ok())
        .find(|code| (100..=599).contains(code))?;

    let duration_ms = tokens
        .iter()
        .find_map(|t| t.strip_suffix("ms").and_then(|num| num.parse::<u64>().ok()))
        .unwrap_or(0);

    Some(ParsedLogEntry {
        path,
        status,
        duration_ms,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_standard_log_entry() {
        let line = "[2026-12-31 14:00:00] GET /api/v2/questions/ 200 42ms";
        let parsed = parse_log_line(line).unwrap();
        assert_eq!(parsed.path, "/api/v2/questions/");
        assert_eq!(parsed.status, 200);
        assert_eq!(parsed.duration_ms, 42);
    }

    #[test]
    fn skips_non_http_log_lines() {
        assert!(parse_log_line("INFO server started on port 8000").is_none());
    }
}
