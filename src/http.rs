use std::io::Read;
use std::time::{Duration, Instant};

use crate::config::{HttpHeader, HttpMethod, TargetUrl};
use crate::error::{PulseError, PulseResult};

/// Outcome of a single HTTP/HTTPS probe.
#[derive(Debug, Clone)]
pub struct ProbeOutcome {
    pub status_code: u16,
    pub latency_ms: f64,
    pub bytes_received: usize,
}

/// Sends a single HTTP or HTTPS request via `ureq` (pure-Rust `rustls` TLS)
/// and measures full round-trip latency.
pub fn send_http_request(
    target: &TargetUrl,
    method: HttpMethod,
    headers: &[HttpHeader],
    body: Option<&str>,
    timeout: Duration,
) -> PulseResult<ProbeOutcome> {
    let start = Instant::now();
    let agent = ureq::AgentBuilder::new().timeout(timeout).build();

    let mut req = agent
        .request(method.as_str(), &target.raw)
        .set("User-Agent", "pulsecheck/0.2");

    for h in headers {
        req = req.set(&h.name, &h.value);
    }

    let response = if let Some(payload) = body {
        req.send_string(payload)
    } else {
        req.call()
    };

    let (status_code, resp) = match response {
        Ok(r) => (r.status(), r),
        Err(ureq::Error::Status(code, r)) => (code, r),
        Err(ureq::Error::Transport(t)) => {
            return Err(PulseError::InvalidHttpResponse(t.to_string()));
        }
    };

    let mut reader = resp.into_reader();
    let mut buf = Vec::with_capacity(4096);
    reader.read_to_end(&mut buf)?;

    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
    Ok(ProbeOutcome {
        status_code,
        latency_ms: elapsed_ms,
        bytes_received: buf.len(),
    })
}

/// Extracts the HTTP status code from raw HTTP/1.1 response bytes (helper for raw status parsing).
pub fn parse_status_code(raw: &[u8]) -> PulseResult<u16> {
    let head = String::from_utf8_lossy(raw);
    let first_line = head
        .lines()
        .next()
        .ok_or_else(|| PulseError::InvalidHttpResponse("Empty response".to_string()))?;

    let mut parts = first_line.split_whitespace();
    let version = parts
        .next()
        .ok_or_else(|| PulseError::InvalidHttpResponse("Missing HTTP version".to_string()))?;

    if !version.starts_with("HTTP/") {
        return Err(PulseError::InvalidHttpResponse(format!(
            "Unexpected status line: {first_line}"
        )));
    }

    let code_str = parts
        .next()
        .ok_or_else(|| PulseError::InvalidHttpResponse("Missing status code".to_string()))?;

    let code: u16 = code_str.parse()?;
    Ok(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_http_status_line() {
        let raw = b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\r\n{\"ok\":true}";
        assert_eq!(parse_status_code(raw).unwrap(), 200);
    }

    #[test]
    fn rejects_non_http_response() {
        let raw = b"NOT_HTTP 200 OK\r\n";
        assert!(parse_status_code(raw).is_err());
    }
}
