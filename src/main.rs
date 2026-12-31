use std::env;
use std::process::ExitCode;

use pulsecheck::bench::{run_benchmark, BenchConfig};
use pulsecheck::config::{Command, OutputFormat};
use pulsecheck::diff::{diff_snapshots, save_snapshot};
use pulsecheck::error::{PulseError, PulseResult};
use pulsecheck::logs::analyze_log_file;
use pulsecheck::matrix::run_matrix;
use pulsecheck::serve::run_server;
use pulsecheck::stats::{
    CsvFormatter, JsonFormatter, MarkdownFormatter, ReportFormatter, TerminalFormatter,
};
use pulsecheck::watch::run_watch;

const HELP_TEXT: &str = "\
PulseCheck v0.2.0 — Concurrent HTTP Benchmarker, Watcher, Web Dashboard & Log Analyzer (Pure Rust)

USAGE:
  pulsecheck bench  <http://host[:port][/path]> [-X GET|POST] [-H \"K: V\"] [-d body] [-n 20] [-c 4] [--save out.json] [--expect-status 200] [--max-p95 250] [--json|--md]
  pulsecheck watch  <http://host[:port][/path]> [--interval 1500] [-n 0] [-t 4000]
  pulsecheck matrix <targets.txt> [-t 4000] [--json|--md]
  pulsecheck logs   <path/to/server.log> [--slow 200] [--json|--md]
  pulsecheck diff   <baseline.json> <current.json> [--json|--md]
  pulsecheck serve  [-p 7878]
  pulsecheck help
";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Error: {err}");
            ExitCode::FAILURE
        }
    }
}

fn select_formatter(format: OutputFormat) -> &'static dyn ReportFormatter {
    match format {
        OutputFormat::Terminal => &TerminalFormatter,
        OutputFormat::Json => &JsonFormatter,
        OutputFormat::Markdown => &MarkdownFormatter,
        OutputFormat::Csv => &CsvFormatter,
    }
}

fn run() -> PulseResult<()> {
    let command = Command::from_args(env::args())?;

    match command {
        Command::Help => print!("{HELP_TEXT}"),
        Command::Bench {
            target,
            method,
            headers,
            body,
            requests,
            concurrency,
            timeout_ms,
            format,
            save_path,
            expect_status,
            max_p95_ms,
        } => {
            let summary = run_benchmark(&BenchConfig {
                target: &target,
                method,
                headers: &headers,
                body: body.as_deref(),
                total_requests: requests,
                concurrency,
                timeout_ms,
            });
            println!("{}", select_formatter(format).format_bench(&summary));

            if let Some(path) = save_path {
                save_snapshot(&path, &summary)?;
                eprintln!("Saved snapshot to {path}");
            }

            if let Some(code) = expect_status {
                let matched = summary.status_counts.get(&code).copied().unwrap_or(0);
                if matched != summary.total_requests {
                    return Err(PulseError::AssertionFailed(format!(
                        "Expected all {} requests to return HTTP {code}",
                        summary.total_requests
                    )));
                }
            }

            if let Some(limit) = max_p95_ms {
                if summary.p95_ms > limit {
                    return Err(PulseError::AssertionFailed(format!(
                        "p95 latency {:.2}ms exceeded threshold {:.2}ms",
                        summary.p95_ms, limit
                    )));
                }
            }
        }
        Command::Watch {
            target,
            interval_ms,
            count,
            timeout_ms,
        } => run_watch(&target, interval_ms, count, timeout_ms),
        Command::Matrix {
            file_path,
            timeout_ms,
            format,
        } => {
            let summary = run_matrix(&file_path, timeout_ms)?;
            println!("{}", select_formatter(format).format_matrix(&summary));
        }
        Command::Logs {
            file_path,
            slow_ms,
            format,
        } => {
            let summary = analyze_log_file(&file_path, slow_ms)?;
            println!("{}", select_formatter(format).format_logs(&summary));
        }
        Command::Diff {
            baseline_path,
            current_path,
            format,
        } => {
            let summary = diff_snapshots(&baseline_path, &current_path)?;
            println!("{}", select_formatter(format).format_diff(&summary));
        }
        Command::Serve { port } => run_server(port)?,
    }

    Ok(())
}
