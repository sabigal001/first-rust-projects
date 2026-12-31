mod bench;
mod config;
mod error;
mod http;
mod logs;
mod stats;

use std::env;
use std::process::ExitCode;

use config::{Command, OutputFormat};
use logs::analyze_log_file;
use stats::{JsonFormatter, ReportFormatter, TerminalFormatter};

const HELP_TEXT: &str = "\
PulseCheck v0.1.0 — Concurrent HTTP Benchmarker & Log Analyzer (Pure Rust)

USAGE:
  pulsecheck bench <http://host[:port][/path]> [-n 20] [-c 4] [-t 5000] [--json]
  pulsecheck logs  <path/to/server.log> [--slow 200] [--json]
  pulsecheck help

EXAMPLES:
  pulsecheck bench http://127.0.0.1:8000/api/health/ -n 40 -c 8
  pulsecheck bench http://127.0.0.1:3000/ --json
  pulsecheck logs  ./sample.log --slow 150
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

fn run() -> error::PulseResult<()> {
    let command = Command::from_args(env::args())?;

    match command {
        Command::Help => {
            print!("{HELP_TEXT}");
        }
        Command::Bench {
            target,
            requests,
            concurrency,
            timeout_ms,
            format,
        } => {
            let summary = bench::run_benchmark(&target, requests, concurrency, timeout_ms);
            let formatter: &dyn ReportFormatter = match format {
                OutputFormat::Terminal => &TerminalFormatter,
                OutputFormat::Json => &JsonFormatter,
            };
            println!("{}", formatter.format_bench(&summary));
        }
        Command::Logs {
            file_path,
            slow_ms,
            format,
        } => {
            let summary = analyze_log_file(&file_path, slow_ms)?;
            let formatter: &dyn ReportFormatter = match format {
                OutputFormat::Terminal => &TerminalFormatter,
                OutputFormat::Json => &JsonFormatter,
            };
            println!("{}", formatter.format_logs(&summary));
        }
    }

    Ok(())
}
