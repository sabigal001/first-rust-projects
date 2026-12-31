# PulseCheck — Pure Rust HTTP Benchmarker, Watcher, Web Dashboard & Log Analyzer

A zero-dependency, multi-threaded **HTTP endpoint benchmarker, live watcher, health matrix runner, regression diff tool, local web dashboard, and server log analyzer** written in pure Rust (`std` only).

## Architecture

```text
src/
├── lib.rs      # Library exports for binary + integration tests
├── main.rs     # CLI entry point, assertions (--expect-status, --max-p95)
├── config.rs   # CLI parser (bench, watch, matrix, logs, diff, serve)
├── error.rs    # Custom PulseError enum (Display, Error, From)
├── http.rs     # Raw HTTP/1.1 client (GET/POST/PUT/DELETE/HEAD + headers/body)
├── bench.rs    # Multi-threaded load runner (thread::scope + AtomicUsize + mpsc)
├── watch.rs    # Live terminal monitor with rolling latency sparkline
├── matrix.rs   # Concurrent multi-endpoint health checker
├── diff.rs     # Snapshot save & regression diff comparison
├── serve.rs    # Built-in pure-Rust HTTP/1.1 Web Dashboard server (TcpListener)
├── stats.rs    # Percentiles, histogram, sparkline & Terminal/JSON/Markdown formatters
└── logs.rs     # Constant-memory streaming log analyzer (BufReader)
tests/
└── integration_test.rs  # End-to-end tests against a live in-process TcpListener
```

## Commands

```bash
# 1. Run unit + integration tests
cargo test

# 2. Concurrent benchmark with custom method, headers, snapshot save, and CI gates
cargo run -- bench http://127.0.0.1:8000/api/health/ -n 40 -c 8 --save baseline.json --expect-status 200 --max-p95 250

# 3. Live terminal watcher with rolling sparkline
cargo run -- watch http://127.0.0.1:8000/api/health/ --interval 1500

# 4. Probe multiple endpoints concurrently
cargo run -- matrix ./targets.example.txt --md

# 5. Compare two saved benchmark runs for regressions
cargo run -- diff baseline.json current.json

# 6. Stream and analyze a server log file
cargo run -- logs ./sample.log --slow 150

# 7. Launch the built-in Rust Web Dashboard on http://127.0.0.1:7878
cargo run -- serve -p 7878
```

New to Rust? Read **[RUST_GUIDE.md](./RUST_GUIDE.md)** for a complete technical walkthrough connecting TypeScript/Python concepts directly to every file in this repository.
