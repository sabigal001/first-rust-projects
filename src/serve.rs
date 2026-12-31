use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

use crate::bench::{run_benchmark, BenchConfig};
use crate::config::{HttpMethod, TargetUrl};
use crate::error::PulseResult;
use crate::stats::{JsonFormatter, ReportFormatter};

const DASHBOARD_HTML: &str = r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width,initial-scale=1" />
  <title>PulseCheck — Rust HTTP Benchmarker</title>
  <style>
    :root { color-scheme: dark; }
    body { margin: 0; font-family: system-ui, -apple-system, sans-serif; background: #0a0a0c; color: #f1f5f9; }
    .wrap { max-width: 820px; margin: 40px auto; padding: 0 20px; }
    .card { background: #121216; border: 1px solid #24242c; border-radius: 16px; padding: 24px; margin-bottom: 20px; }
    h1 { margin: 0 0 6px; font-size: 24px; }
    p.sub { margin: 0 0 20px; color: #94a3b8; font-size: 14px; }
    .row { display: flex; gap: 10px; flex-wrap: wrap; }
    input, button { padding: 10px 14px; border-radius: 10px; border: 1px solid #2e2e38; background: #0a0a0c; color: #fff; font-size: 14px; }
    input.url { flex: 1; min-width: 240px; }
    button { background: #4f46e5; border-color: #4f46e5; font-weight: 600; cursor: pointer; }
    button:hover { background: #4338ca; }
    .grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(140px, 1fr)); gap: 12px; margin-top: 16px; }
    .stat { background: #0e0e12; border: 1px solid #24242c; border-radius: 12px; padding: 14px; }
    .stat span { display: block; font-size: 11px; color: #94a3b8; text-transform: uppercase; }
    .stat strong { font-size: 20px; margin-top: 4px; display: block; }
    pre { background: #0e0e12; border: 1px solid #24242c; border-radius: 12px; padding: 14px; overflow-x: auto; font-size: 12px; color: #a5b4fc; }
  </style>
</head>
<body>
  <div class="wrap">
    <div class="card">
      <h1>PulseCheck Local Dashboard</h1>
      <p class="sub">Served directly from pure Rust std::net::TcpListener — benchmark any local HTTP endpoint.</p>
      <div class="row">
        <input id="url" class="url" value="http://127.0.0.1:8000/api/health/" placeholder="http://127.0.0.1:8000/api/health/" />
        <input id="n" type="number" value="20" min="1" max="200" style="width:80px" title="Requests" />
        <input id="c" type="number" value="4" min="1" max="32" style="width:80px" title="Concurrency" />
        <button onclick="runProbe()">Run Benchmark</button>
      </div>
      <div class="grid" id="stats" style="display:none">
        <div class="stat"><span>Throughput</span><strong id="rps">-</strong></div>
        <div class="stat"><span>p50 Latency</span><strong id="p50">-</strong></div>
        <div class="stat"><span>p95 Latency</span><strong id="p95">-</strong></div>
        <div class="stat"><span>Succeeded / Total</span><strong id="ok">-</strong></div>
      </div>
    </div>
    <div class="card">
      <h2 style="margin-top:0;font-size:16px">Raw JSON Output</h2>
      <pre id="raw">Click "Run Benchmark" to probe an endpoint...</pre>
    </div>
  </div>
  <script>
    async function runProbe() {
      const url = encodeURIComponent(document.getElementById('url').value);
      const n = document.getElementById('n').value || 20;
      const c = document.getElementById('c').value || 4;
      document.getElementById('raw').textContent = 'Running concurrent Rust threads...';
      try {
        const res = await fetch('/api/bench?url=' + url + '&n=' + n + '&c=' + c);
        const data = await res.json();
        document.getElementById('stats').style.display = 'grid';
        document.getElementById('rps').textContent = data.rps + ' req/s';
        document.getElementById('p50').textContent = data.latency_ms.p50 + ' ms';
        document.getElementById('p95').textContent = data.latency_ms.p95 + ' ms';
        document.getElementById('ok').textContent = data.succeeded + ' / ' + data.total_requests;
        document.getElementById('raw').textContent = JSON.stringify(data, null, 2);
      } catch (err) {
        document.getElementById('raw').textContent = 'Error: ' + err.message;
      }
    }
  </script>
</body>
</html>
"#;

/// Starts a lightweight pure-Rust HTTP/1.1 server on `127.0.0.1:<port>` serving
/// the PulseCheck interactive web dashboard and `/api/bench` endpoint.
pub fn run_server(port: u16) -> PulseResult<()> {
    let addr = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&addr)?;
    println!("PulseCheck Web Dashboard running at http://{addr} (Ctrl+C to stop)");

    for stream_res in listener.incoming() {
        match stream_res {
            Ok(stream) => {
                thread::spawn(|| handle_client(stream));
            }
            Err(err) => eprintln!("Connection error: {err}"),
        }
    }
    Ok(())
}

fn handle_client(mut stream: TcpStream) {
    let mut buf = [0_u8; 2048];
    let Ok(n) = stream.read(&mut buf) else {
        return;
    };
    let req_text = String::from_utf8_lossy(&buf[..n]);
    let path = req_text
        .lines()
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .unwrap_or("/");

    if path.starts_with("/api/bench") {
        let query = path.split_once('?').map_or("", |(_, q)| q);
        let url_raw = get_param(query, "url")
            .map(percent_decode)
            .unwrap_or_else(|| "http://127.0.0.1:8000/".to_string());
        let requests = get_param(query, "n")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(20)
            .clamp(1, 500);
        let concurrency = get_param(query, "c")
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(4)
            .clamp(1, requests);

        match TargetUrl::parse(&url_raw) {
            Ok(target) => {
                let summary = run_benchmark(&BenchConfig {
                    target: &target,
                    method: HttpMethod::Get,
                    headers: &[],
                    body: None,
                    total_requests: requests,
                    concurrency,
                    timeout_ms: 4000,
                });
                let json = JsonFormatter.format_bench(&summary);
                write_http(&mut stream, "200 OK", "application/json", &json);
            }
            Err(err) => {
                let msg = crate::stats::escape_json(&err.to_string());
                let body = format!("{{\"error\":\"{msg}\"}}");
                write_http(&mut stream, "400 Bad Request", "application/json", &body);
            }
        }
    } else {
        write_http(&mut stream, "200 OK", "text/html; charset=utf-8", DASHBOARD_HTML);
    }
}

fn write_http(stream: &mut TcpStream, status: &str, content_type: &str, body: &str) {
    let header = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(header.as_bytes());
    let _ = stream.write_all(body.as_bytes());
    let _ = stream.flush();
}

fn get_param<'a>(query: &'a str, key: &str) -> Option<&'a str> {
    query.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        if k == key {
            Some(v)
        } else {
            None
        }
    })
}

fn percent_decode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(val) = u8::from_str_radix(hex, 16) {
                    out.push(val as char);
                    i += 3;
                    continue;
                }
            }
        } else if bytes[i] == b'+' {
            out.push(' ');
            i += 1;
            continue;
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}
