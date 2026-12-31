# PulseCheck — First Rust Project

A zero-dependency, multi-threaded **HTTP endpoint benchmarker & server log analyzer** written in pure Rust (`std` only).

Built as a practical first Rust project: fast, memory-safe, and directly useful for benchmarking your own local/staging APIs (Django, Next.js, etc.) and inspecting server logs.

## Architecture

```text
src/
├── main.rs     # Entry point, module tree, ExitCode handling
├── config.rs   # CLI parser (Command enum) & TargetUrl parser
├── error.rs    # Custom PulseError enum, Display/Error/From traits
├── http.rs     # Raw HTTP/1.1 client over std::net::TcpStream
├── bench.rs    # Multi-threaded load runner (thread::scope + mpsc)
├── stats.rs    # Percentile math (p50/p95) & ReportFormatter trait
└── logs.rs     # Constant-memory streaming log analyzer (BufReader)
```

## Quick Start (Once Rust is Installed)

Install Rust on Windows via [rustup.rs](https://rustup.rs/), then run:

```bash
# Run all unit tests
cargo test

# Analyze the included sample log
cargo run -- logs ./sample.log --slow 150

# Benchmark a local Django/Next.js server concurrently
cargo run -- bench http://127.0.0.1:8000/api/health/ -n 40 -c 8

# Build an optimized native release binary
cargo build --release
```

New to Rust? Read **[RUST_GUIDE.md](./RUST_GUIDE.md)** for a complete, line-by-line technical breakdown connecting TypeScript/Python concepts to Rust.
