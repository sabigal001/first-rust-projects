# Understanding Your First Rust Codebase (`PulseCheck`)

If you are coming from **TypeScript / JavaScript** and **Python**, Rust can look intimidating at first because of symbols like `&`, `&mut`, `Result<T, E>`, `match`, and `impl`.

This guide explains **every major concept in Rust** using the exact code inside `src/` so nothing feels like magic.

---

## 1. Why Rust Exists (and Why It Has No Garbage Collector)

- **Python & JavaScript** use a **Garbage Collector (GC)** at runtime to track and free unused memory. That makes coding easy, but adds runtime overhead and unpredictable pauses.
- **C / C++** let you manage memory manually (`malloc` / `free`), which is fast, but one mistake causes memory leaks or security crashes.
- **Rust** gives you C/C++ speed **without a garbage collector** by checking memory rules **at compile time** using **Ownership & Borrowing**. If your code compiles, it is guaranteed to be memory-safe and free of data races.

---

## 2. TypeScript / Python → Rust Mental Map

| Concept | TypeScript / Python | Rust in `PulseCheck` |
| :--- | :--- | :--- |
| Immutable variable | `const x = 10` | `let x = 10;` (immutable by default!) |
| Mutable variable | `let x = 10` / `x = 10` | `let mut x = 10;` |
| Object shape | `interface BenchSummary { ... }` | `pub struct BenchSummary { ... }` |
| Interface / Contract | `interface ReportFormatter` | `pub trait ReportFormatter` |
| Union / Algebraic type | `type Command = ...` | `pub enum Command { Bench { ... }, Logs { ... }, Help }` |
| Null / Undefined | `null` / `None` | `Option<T>` (`Some(value)` or `None`) — **no `null` in Rust!** |
| Exceptions | `try { ... } catch (e)` | `Result<T, E>` (`Ok(value)` or `Err(err)`) |
| Package manager | `npm` / `pip` | `cargo` (configured in `Cargo.toml`) |

---

## 3. Ownership & Borrowing (The #1 Rust Rule)

In Rust:
1. Every value has **one owner** (a variable).
2. When the owner goes out of scope, Rust **automatically frees** the memory immediately.
3. Passing a value without `&` **moves** ownership. Passing `&value` **borrows** it (read-only reference) without copying!

Look at `src/http.rs`:
```rust
pub fn send_http_get(target: &TargetUrl, timeout: Duration) -> PulseResult<ProbeOutcome>
```
- `target: &TargetUrl` is a **shared borrow**. Inside `bench.rs`, 8 worker threads can all read `&target` at the exact same time with **zero copying** and **zero risk of mutation**.
- Meanwhile, `String` (owned, heap-allocated, growable text) vs `&str` (borrowed read-only string slice):
  - `TargetUrl::parse(input: &str)` borrows the input string without allocating a copy just to inspect it.

---

## 4. No Exceptions: `Result<T, E>` and the `?` Operator

Look at `src/error.rs` and `src/http.rs`:
```rust
let mut stream = TcpStream::connect_timeout(&addr, timeout)?;
stream.write_all(request.as_bytes())?;
```
That tiny `?` at the end of a line means:
- If `connect_timeout` returns `Ok(stream)` → unwrap `stream` and keep going.
- If it returns `Err(io_err)` → **immediately return `Err(PulseError::Io(io_err))`** from the function!

Because `impl From<io::Error> for PulseError` exists in `src/error.rs`, Rust automatically converts `io::Error` and `ParseIntError` into `PulseError`. You never forget to handle an error, and there are no hidden crashes.

---

## 5. Enums & Exhaustive `match` (`src/config.rs` & `src/main.rs`)

In TypeScript, an enum is basically a number or string. In Rust, each enum variant can **hold completely different data**:
```rust
pub enum Command {
    Bench {
        target: TargetUrl,
        requests: usize,
        concurrency: usize,
        timeout_ms: u64,
        format: OutputFormat,
    },
    Logs {
        file_path: String,
        slow_ms: u64,
        format: OutputFormat,
    },
    Help,
}
```
And in `src/main.rs`, `match command { ... }` **forces** you at compile time to handle every single variant (`Bench`, `Logs`, `Help`). If you add a new subcommand later and forget to handle it in `main.rs`, the code simply won't compile until you fix it.

---

## 6. Fearless Concurrency (`src/bench.rs`)

In Python, threads are limited by the GIL; in Node.js, JS runs on a single event loop. In Rust, `bench.rs` spawns real OS threads safely:

```rust
let next_index = AtomicUsize::new(0);
let (tx, rx) = mpsc::channel::<Result<ProbeOutcome, String>>();

thread::scope(|scope| {
    for _ in 0..concurrency {
        let worker_tx = tx.clone();
        let index_ref = &next_index;
        scope.spawn(move || loop {
            let current = index_ref.fetch_add(1, Ordering::Relaxed);
            if current >= total_requests {
                break;
            }
            let outcome = send_http_get(target, timeout).map_err(|e| e.to_string());
            let _ = worker_tx.send(outcome);
        });
    }
});
```

Three cool things happening here:
1. **`AtomicUsize::fetch_add`**: All worker threads atomically claim the next request number (`0, 1, 2, ...`) in CPU hardware without needing a `Mutex` lock.
2. **`thread::scope`**: Guarantees all spawned threads finish before `thread::scope` exits — that's why workers are allowed to borrow `&target` safely.
3. **`mpsc::channel`**: Multi-producer, single-consumer channel. Workers send results into `tx`; the main thread reads them from `rx` cleanly with zero shared-memory race conditions.

---

## 7. Traits & Polymorphism (`src/stats.rs`)

Rust doesn't have classes or inheritance. Instead, it has **structs** (data) and **traits** (shared behavior):
```rust
pub trait ReportFormatter {
    fn format_bench(&self, summary: &BenchSummary) -> String;
    fn format_logs(&self, summary: &LogSummary) -> String;
}
```
Both `TerminalFormatter` and `JsonFormatter` implement `ReportFormatter`. In `main.rs`, we pick `&dyn ReportFormatter` based on `--json` without duplicating any printing logic.

---

## 8. Constant-Memory File Streaming (`src/logs.rs`)

Instead of `fs.readFileSync()` (which loads an entire 2 GB log file into RAM), `analyze_log_file` wraps `File` in `BufReader`:
```rust
for line_res in reader.lines() {
    let line = line_res?;
    ...
}
```
It reads one line at a time, counts status codes in a `BTreeMap<u16, usize>` (sorted keys!) and paths in a `HashMap<String, usize>`, keeping memory usage tiny no matter how large the log file gets.

---

## 9. Built-In Pure-Rust HTTP Server (`src/serve.rs`)

Most web developers use Express, FastAPI, or Django — which sit on top of TCP sockets. In `src/serve.rs`, PulseCheck builds its own HTTP/1.1 server directly on `std::net::TcpListener`:

```rust
let listener = TcpListener::bind(&addr)?;
for stream_res in listener.incoming() {
    if let Ok(stream) = stream_res {
        thread::spawn(|| handle_client(stream));
    }
}
```
- Each incoming TCP connection is handed to a fresh OS thread via `thread::spawn`.
- If the request starts with `/api/bench`, it parses the query string (`?url=...&n=20&c=4`), runs `run_benchmark(...)` concurrently, and writes an `application/json` response.
- Otherwise it serves `DASHBOARD_HTML` directly from a `const &str` embedded inside the compiled binary (zero external HTML files needed at runtime!).

---

## 10. Built-In Unit Tests, Integration Tests & CI

Every module has `#[cfg(test)] mod tests { ... }` right inside the same file, **and** `tests/integration_test.rs` spins up a real `TcpListener` on `127.0.0.1:0` (OS-assigned ephemeral port) to benchmark a live local socket end-to-end.
- `#[cfg(test)]` tells the compiler: **strip all test code out of production builds**, and only compile it when running `cargo test`.
- `.github/workflows/rust.yml` automatically runs `cargo clippy -- -D warnings`, `cargo build --release`, `cargo test`, and `cargo fmt --check` on GitHub every time you push!
