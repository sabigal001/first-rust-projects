use std::io::{Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, Instant};

use crate::config::TargetUrl;
use crate::error::{PulseError, PulseResult};

/// Outcome of a single HTTP probe.
#[derive(Debug, Clone)]
pub struct ProbeOutcome {
    pub status_code: u16,
    pub latency_ms: f64,
    pub bytes_received: usize,
}

/// Sends a single HTTP/1.1 GET request over a raw TCP socket and measures
/// round-trip latency from connect start to response read completion.
pub fn send_http_get(target: &TargetUrl, timeout: Duration) -> PulseResult<ProbeOutcome> {
    let start = Instant::now();
    let addr = target
        .socket_addr()
        .to_socket_addrs()?
        .next()
        .ok_or_else(|| PulseError::InvalidUrl(format!("Could not resolve {}", target.host)))?;

    let mut stream = TcpStream::connect_timeout(&addr, timeout)?;
    stream.set_read_timeout(Some(timeout))?;
    stream.set_write_timeout(Some(timeout))?;

    let request = format!(
        "GET {} HTTP/1.1\r\nHost: {}\r\nUser-Agent: pulsecheck/0.1\r\nAccept: */*\r\nConnection: close\r\n\r\n",
        target.path, target.host
    );

    stream.write_all(request.as_bytes())?;
    stream.flush()?;

    let mut buffer = Vec::with_capacity(4096);
    stream.read_to_end(&mut buffer)?;

    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
    let status_code = parse_status_code(&buffer)?;

    Ok(ProbeOutcome {
        status_code,
        latency_ms: elapsed_ms,
        bytes_received: buffer.len(),
    })
}

/// Extracts the HTTP status code from raw response bytes without allocating a full String
/// for the entire body (zero-copy slice inspection on the first line).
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
    fn parses_404_status_line() {
        let raw = b"HTTP/1.1 404 Not Found\r\n\r\n";
        assert_eq!(parse_status_code(raw).unwrap(), 404);
    }

    #[test]
    fn rejects_non_http_response() {
        let raw = b"NOT_HTTP 200 OK\r\n";
        assert!(parse_status_code(raw).is_err());
    }
}
