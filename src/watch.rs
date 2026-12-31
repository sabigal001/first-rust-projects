use std::thread;
use std::time::Duration;

use crate::config::{HttpMethod, TargetUrl};
use crate::http::send_http_request;
use crate::stats::render_sparkline;

/// Live terminal endpoint watcher with rolling latency sparkline and uptime counter.
pub fn run_watch(target: &TargetUrl, interval_ms: u64, count: usize, timeout_ms: u64) {
    let timeout = Duration::from_millis(timeout_ms);
    let interval = Duration::from_millis(interval_ms);
    let mut history: Vec<f64> = Vec::new();
    let mut ok_count: usize = 0;
    let mut tick: usize = 0;

    println!("Watching {} every {}ms (Ctrl+C to stop)...", target.raw, interval_ms);

    loop {
        tick += 1;
        match send_http_request(target, HttpMethod::Get, &[], None, timeout) {
            Ok(probe) => {
                if (200..400).contains(&probe.status_code) {
                    ok_count += 1;
                }
                history.push(probe.latency_ms);
                if history.len() > 24 {
                    history.remove(0);
                }
                let uptime = (ok_count as f64 / tick as f64) * 100.0;
                let spark = render_sparkline(&history);
                println!(
                    "#{tick:<4} HTTP {}  {:>6.1}ms  uptime {:>5.1}%  {spark}",
                    probe.status_code, probe.latency_ms, uptime
                );
            }
            Err(err) => {
                let uptime = (ok_count as f64 / tick as f64) * 100.0;
                println!("#{tick:<4} ERROR     --     uptime {:>5.1}%  ({err})", uptime);
            }
        }

        if count > 0 && tick >= count {
            break;
        }
        thread::sleep(interval);
    }
}
