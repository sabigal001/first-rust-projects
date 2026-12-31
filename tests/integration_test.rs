use std::io::{Read, Write};
use std::net::TcpListener;
use std::thread;

use pulsecheck::bench::{run_benchmark, BenchConfig};
use pulsecheck::config::{HttpHeader, HttpMethod, TargetUrl};
use pulsecheck::logs::analyze_log_file;

fn spawn_test_server(expected_requests: usize) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();

    thread::spawn(move || {
        for _ in 0..expected_requests {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buf = [0_u8; 1024];
                let _ = stream.read(&mut buf);
                let body = "{\"status\":\"ok\"}";
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(resp.as_bytes());
                let _ = stream.flush();
            }
        }
    });

    format!("http://127.0.0.1:{}/api/health/", addr.port())
}

#[test]
fn end_to_end_concurrent_benchmark_against_local_tcp_server() {
    let url = spawn_test_server(8);
    let target = TargetUrl::parse(&url).unwrap();
    let headers = vec![HttpHeader {
        name: "X-Test".to_string(),
        value: "pulsecheck".to_string(),
    }];

    let summary = run_benchmark(&BenchConfig {
        target: &target,
        method: HttpMethod::Post,
        headers: &headers,
        body: Some("{\"ping\":true}"),
        total_requests: 8,
        concurrency: 4,
        timeout_ms: 3000,
    });

    assert_eq!(summary.total_requests, 8);
    assert_eq!(summary.succeeded, 8);
    assert_eq!(summary.failed, 0);
    assert_eq!(summary.status_counts.get(&200).copied(), Some(8));
}

#[test]
fn analyzes_sample_log_file() {
    let summary = analyze_log_file("sample.log", 150).unwrap();
    assert_eq!(summary.total_lines, 7);
    assert_eq!(summary.parsed_entries, 7);
    assert_eq!(summary.slow_requests, 2);
}
