use crate::error::{PulseError, PulseResult};

/// Output format for benchmark and log reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Terminal,
    Json,
}

/// Parsed HTTP target components (host, port, and request path).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetUrl {
    pub raw: String,
    pub host: String,
    pub port: u16,
    pub path: String,
}

impl TargetUrl {
    /// Parses an `http://host[:port][/path]` URL into owned components.
    ///
    /// Note: Standard-library `TcpStream` handles raw TCP (HTTP). HTTPS/TLS
    /// intentionally requires an external TLS crate such as `rustls`.
    pub fn parse(input: &str) -> PulseResult<Self> {
        let trimmed = input.trim();
        let rest = if let Some(stripped) = trimmed.strip_prefix("http://") {
            stripped
        } else if trimmed.starts_with("https://") {
            return Err(PulseError::InvalidUrl(
                "Only plain http:// URLs are supported in zero-dependency std mode (e.g. http://127.0.0.1:8000/api/health/)"
                    .to_string(),
            ));
        } else {
            trimmed
        };

        if rest.is_empty() {
            return Err(PulseError::InvalidUrl("URL cannot be empty".to_string()));
        }

        let (authority, path) = match rest.split_once('/') {
            Some((auth, p)) => (auth, format!("/{p}")),
            None => (rest, "/".to_string()),
        };

        let (host, port) = match authority.split_once(':') {
            Some((h, p)) => {
                if h.is_empty() {
                    return Err(PulseError::InvalidUrl("Missing host name".to_string()));
                }
                let parsed_port: u16 = p.parse()?;
                (h.to_string(), parsed_port)
            }
            None => (authority.to_string(), 80),
        };

        if host.is_empty() {
            return Err(PulseError::InvalidUrl("Missing host name".to_string()));
        }

        Ok(Self {
            raw: trimmed.to_string(),
            host,
            port,
            path,
        })
    }

    pub fn socket_addr(&self) -> String {
        format!("{}:{}", self.host, self.port)
    }
}

/// Supported CLI subcommands.
#[derive(Debug, Clone, PartialEq, Eq)]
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

impl Command {
    pub fn from_args<I>(args: I) -> PulseResult<Self>
    where
        I: IntoIterator<Item = String>,
    {
        let items: Vec<String> = args.into_iter().collect();
        if items.len() <= 1 {
            return Ok(Self::Help);
        }

        match items[1].as_str() {
            "help" | "-h" | "--help" => Ok(Self::Help),
            "bench" => parse_bench_args(&items[2..]),
            "logs" => parse_logs_args(&items[2..]),
            other => Err(PulseError::InvalidArgument(format!(
                "Unknown subcommand '{other}'. Use 'bench', 'logs', or 'help'."
            ))),
        }
    }
}

fn parse_bench_args(args: &[String]) -> PulseResult<Command> {
    if args.is_empty() {
        return Err(PulseError::InvalidArgument(
            "Missing URL. Example: pulsecheck bench http://127.0.0.1:8000/api/health/ -n 40 -c 4"
                .to_string(),
        ));
    }

    let target = TargetUrl::parse(&args[0])?;
    let mut requests: usize = 20;
    let mut concurrency: usize = 4;
    let mut timeout_ms: u64 = 5000;
    let mut format = OutputFormat::Terminal;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-n" | "--requests" => {
                i += 1;
                let val = args.get(i).ok_or_else(|| {
                    PulseError::InvalidArgument("Missing value for --requests".to_string())
                })?;
                requests = val.parse()?;
                if requests == 0 {
                    return Err(PulseError::InvalidArgument(
                        "--requests must be greater than 0".to_string(),
                    ));
                }
            }
            "-c" | "--concurrency" => {
                i += 1;
                let val = args.get(i).ok_or_else(|| {
                    PulseError::InvalidArgument("Missing value for --concurrency".to_string())
                })?;
                concurrency = val.parse()?;
                if concurrency == 0 {
                    return Err(PulseError::InvalidArgument(
                        "--concurrency must be greater than 0".to_string(),
                    ));
                }
            }
            "-t" | "--timeout" => {
                i += 1;
                let val = args.get(i).ok_or_else(|| {
                    PulseError::InvalidArgument("Missing value for --timeout".to_string())
                })?;
                timeout_ms = val.parse()?;
            }
            "--json" => {
                format = OutputFormat::Json;
            }
            flag => {
                return Err(PulseError::InvalidArgument(format!(
                    "Unknown flag '{flag}' for bench"
                )));
            }
        }
        i += 1;
    }

    Ok(Command::Bench {
        target,
        requests,
        concurrency: concurrency.min(requests),
        timeout_ms,
        format,
    })
}

fn parse_logs_args(args: &[String]) -> PulseResult<Command> {
    if args.is_empty() {
        return Err(PulseError::InvalidArgument(
            "Missing log file path. Example: pulsecheck logs ./server.log --slow 250".to_string(),
        ));
    }

    let file_path = args[0].clone();
    let mut slow_ms: u64 = 200;
    let mut format = OutputFormat::Terminal;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--slow" => {
                i += 1;
                let val = args.get(i).ok_or_else(|| {
                    PulseError::InvalidArgument("Missing value for --slow".to_string())
                })?;
                slow_ms = val.parse()?;
            }
            "--json" => {
                format = OutputFormat::Json;
            }
            flag => {
                return Err(PulseError::InvalidArgument(format!(
                    "Unknown flag '{flag}' for logs"
                )));
            }
        }
        i += 1;
    }

    Ok(Command::Logs {
        file_path,
        slow_ms,
        format,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_http_url_with_port_and_path() {
        let target = TargetUrl::parse("http://127.0.0.1:8000/api/health/").unwrap();
        assert_eq!(target.host, "127.0.0.1");
        assert_eq!(target.port, 8000);
        assert_eq!(target.path, "/api/health/");
        assert_eq!(target.socket_addr(), "127.0.0.1:8000");
    }

    #[test]
    fn parses_bench_command_and_clamps_concurrency() {
        let args = vec![
            "pulsecheck",
            "bench",
            "http://localhost:3000/dashboard",
            "-n",
            "3",
            "-c",
            "10",
            "--json",
        ]
        .into_iter()
        .map(String::from);

        let cmd = Command::from_args(args).unwrap();
        assert_eq!(
            cmd,
            Command::Bench {
                target: TargetUrl::parse("http://localhost:3000/dashboard").unwrap(),
                requests: 3,
                concurrency: 3,
                timeout_ms: 5000,
                format: OutputFormat::Json,
            }
        );
    }

    #[test]
    fn rejects_https_in_std_only_mode() {
        let err = TargetUrl::parse("https://example.com").unwrap_err();
        assert!(err.to_string().contains("http://"));
    }
}
