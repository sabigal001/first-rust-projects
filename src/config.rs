use crate::error::{PulseError, PulseResult};

/// Output format for reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Terminal,
    Json,
    Markdown,
    Csv,
}

/// Supported HTTP methods.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpMethod {
    Get,
    Post,
    Put,
    Delete,
    Head,
}

impl HttpMethod {
    pub fn parse(input: &str) -> PulseResult<Self> {
        match input.trim().to_ascii_uppercase().as_str() {
            "GET" => Ok(Self::Get),
            "POST" => Ok(Self::Post),
            "PUT" => Ok(Self::Put),
            "DELETE" => Ok(Self::Delete),
            "HEAD" => Ok(Self::Head),
            other => Err(PulseError::InvalidArgument(format!(
                "Unsupported HTTP method '{other}'. Use GET, POST, PUT, DELETE, or HEAD."
            ))),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Delete => "DELETE",
            Self::Head => "HEAD",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpHeader {
    pub name: String,
    pub value: String,
}

impl HttpHeader {
    pub fn parse(raw: &str) -> PulseResult<Self> {
        let (name, value) = raw.split_once(':').ok_or_else(|| {
            PulseError::InvalidArgument(format!(
                "Invalid header '{raw}'. Expected 'Name: Value' format."
            ))
        })?;
        let trimmed_name = name.trim();
        if trimmed_name.is_empty() {
            return Err(PulseError::InvalidArgument(
                "Header name cannot be empty".to_string(),
            ));
        }
        Ok(Self {
            name: trimmed_name.to_string(),
            value: value.trim().to_string(),
        })
    }
}

/// Parsed HTTP/HTTPS target components.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetUrl {
    pub raw: String,
    pub scheme: String,
    pub host: String,
    pub port: u16,
    pub path: String,
}

impl TargetUrl {
    pub fn parse(input: &str) -> PulseResult<Self> {
        let trimmed = input.trim();
        let (scheme, default_port, rest) = if let Some(stripped) = trimmed.strip_prefix("https://") {
            ("https".to_string(), 443, stripped)
        } else if let Some(stripped) = trimmed.strip_prefix("http://") {
            ("http".to_string(), 80, stripped)
        } else {
            ("https".to_string(), 443, trimmed)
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
            None => (authority.to_string(), default_port),
        };

        if host.is_empty() {
            return Err(PulseError::InvalidUrl("Missing host name".to_string()));
        }

        let normalized_raw = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
            trimmed.to_string()
        } else {
            format!("{scheme}://{trimmed}")
        };

        Ok(Self {
            raw: normalized_raw,
            scheme,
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
#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Bench {
        target: TargetUrl,
        method: HttpMethod,
        headers: Vec<HttpHeader>,
        body: Option<String>,
        requests: usize,
        concurrency: usize,
        timeout_ms: u64,
        format: OutputFormat,
        save_path: Option<String>,
        expect_status: Option<u16>,
        max_p95_ms: Option<f64>,
    },
    Watch {
        target: TargetUrl,
        interval_ms: u64,
        count: usize,
        timeout_ms: u64,
    },
    Matrix {
        file_path: String,
        timeout_ms: u64,
        format: OutputFormat,
    },
    Logs {
        file_path: String,
        slow_ms: u64,
        format: OutputFormat,
    },
    Diff {
        baseline_path: String,
        current_path: String,
        format: OutputFormat,
    },
    Serve {
        port: u16,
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
            "watch" => parse_watch_args(&items[2..]),
            "matrix" => parse_matrix_args(&items[2..]),
            "logs" => parse_logs_args(&items[2..]),
            "diff" => parse_diff_args(&items[2..]),
            "serve" => parse_serve_args(&items[2..]),
            other => Err(PulseError::InvalidArgument(format!(
                "Unknown subcommand '{other}'. Use 'bench', 'watch', 'matrix', 'logs', 'diff', 'serve', or 'help'."
            ))),
        }
    }
}

fn next_val<'a>(args: &'a [String], i: &mut usize, flag: &str) -> PulseResult<&'a str> {
    *i += 1;
    args.get(*i)
        .map(String::as_str)
        .ok_or_else(|| PulseError::InvalidArgument(format!("Missing value for {flag}")))
}

fn parse_bench_args(args: &[String]) -> PulseResult<Command> {
    if args.is_empty() {
        return Err(PulseError::InvalidArgument(
            "Missing URL. Example: pulsecheck bench http://127.0.0.1:8000/api/health/ -n 40 -c 4"
                .to_string(),
        ));
    }

    let target = TargetUrl::parse(&args[0])?;
    let mut method = HttpMethod::Get;
    let mut headers = Vec::new();
    let mut body = None;
    let mut requests: usize = 20;
    let mut concurrency: usize = 4;
    let mut timeout_ms: u64 = 5000;
    let mut format = OutputFormat::Terminal;
    let mut save_path = None;
    let mut expect_status = None;
    let mut max_p95_ms = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-X" | "--method" => {
                method = HttpMethod::parse(next_val(args, &mut i, "--method")?)?;
            }
            "-H" | "--header" => {
                headers.push(HttpHeader::parse(next_val(args, &mut i, "--header")?)?);
            }
            "-d" | "--data" => {
                body = Some(next_val(args, &mut i, "--data")?.to_string());
            }
            "-n" | "--requests" => {
                requests = next_val(args, &mut i, "--requests")?.parse()?;
                if requests == 0 {
                    return Err(PulseError::InvalidArgument(
                        "--requests must be greater than 0".to_string(),
                    ));
                }
            }
            "-c" | "--concurrency" => {
                concurrency = next_val(args, &mut i, "--concurrency")?.parse()?;
                if concurrency == 0 {
                    return Err(PulseError::InvalidArgument(
                        "--concurrency must be greater than 0".to_string(),
                    ));
                }
            }
            "-t" | "--timeout" => {
                timeout_ms = next_val(args, &mut i, "--timeout")?.parse()?;
            }
            "--save" => {
                save_path = Some(next_val(args, &mut i, "--save")?.to_string());
            }
            "--expect-status" => {
                expect_status = Some(next_val(args, &mut i, "--expect-status")?.parse()?);
            }
            "--max-p95" => {
                let val = next_val(args, &mut i, "--max-p95")?;
                let parsed: f64 = val.parse().map_err(|_| {
                    PulseError::InvalidArgument(format!("Invalid float for --max-p95: '{val}'"))
                })?;
                max_p95_ms = Some(parsed);
            }
            "--json" => format = OutputFormat::Json,
            "--md" => format = OutputFormat::Markdown,
            "--csv" => format = OutputFormat::Csv,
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
        method,
        headers,
        body,
        requests,
        concurrency: concurrency.min(requests),
        timeout_ms,
        format,
        save_path,
        expect_status,
        max_p95_ms,
    })
}

fn parse_watch_args(args: &[String]) -> PulseResult<Command> {
    if args.is_empty() {
        return Err(PulseError::InvalidArgument(
            "Missing URL. Example: pulsecheck watch http://127.0.0.1:8000/api/health/ --interval 1500"
                .to_string(),
        ));
    }
    let target = TargetUrl::parse(&args[0])?;
    let mut interval_ms: u64 = 1500;
    let mut count: usize = 0; // 0 = infinite until Ctrl+C
    let mut timeout_ms: u64 = 4000;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--interval" => interval_ms = next_val(args, &mut i, "--interval")?.parse()?,
            "-n" | "--count" => count = next_val(args, &mut i, "--count")?.parse()?,
            "-t" | "--timeout" => timeout_ms = next_val(args, &mut i, "--timeout")?.parse()?,
            flag => {
                return Err(PulseError::InvalidArgument(format!(
                    "Unknown flag '{flag}' for watch"
                )));
            }
        }
        i += 1;
    }

    Ok(Command::Watch {
        target,
        interval_ms,
        count,
        timeout_ms,
    })
}

fn parse_matrix_args(args: &[String]) -> PulseResult<Command> {
    if args.is_empty() {
        return Err(PulseError::InvalidArgument(
            "Missing targets file. Example: pulsecheck matrix ./targets.example.txt".to_string(),
        ));
    }
    let file_path = args[0].clone();
    let mut timeout_ms: u64 = 4000;
    let mut format = OutputFormat::Terminal;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-t" | "--timeout" => timeout_ms = next_val(args, &mut i, "--timeout")?.parse()?,
            "--json" => format = OutputFormat::Json,
            "--md" => format = OutputFormat::Markdown,
            "--csv" => format = OutputFormat::Csv,
            flag => {
                return Err(PulseError::InvalidArgument(format!(
                    "Unknown flag '{flag}' for matrix"
                )));
            }
        }
        i += 1;
    }

    Ok(Command::Matrix {
        file_path,
        timeout_ms,
        format,
    })
}

fn parse_logs_args(args: &[String]) -> PulseResult<Command> {
    if args.is_empty() {
        return Err(PulseError::InvalidArgument(
            "Missing log file path. Example: pulsecheck logs ./sample.log --slow 250".to_string(),
        ));
    }

    let file_path = args[0].clone();
    let mut slow_ms: u64 = 200;
    let mut format = OutputFormat::Terminal;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--slow" => slow_ms = next_val(args, &mut i, "--slow")?.parse()?,
            "--json" => format = OutputFormat::Json,
            "--md" => format = OutputFormat::Markdown,
            "--csv" => format = OutputFormat::Csv,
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

fn parse_diff_args(args: &[String]) -> PulseResult<Command> {
    if args.len() < 2 {
        return Err(PulseError::InvalidArgument(
            "Missing snapshot paths. Example: pulsecheck diff baseline.json current.json".to_string(),
        ));
    }
    let baseline_path = args[0].clone();
    let current_path = args[1].clone();
    let mut format = OutputFormat::Terminal;

    for flag in &args[2..] {
        match flag.as_str() {
            "--json" => format = OutputFormat::Json,
            "--md" => format = OutputFormat::Markdown,
            "--csv" => format = OutputFormat::Csv,
            other => {
                return Err(PulseError::InvalidArgument(format!(
                    "Unknown flag '{other}' for diff"
                )));
            }
        }
    }

    Ok(Command::Diff {
        baseline_path,
        current_path,
        format,
    })
}

fn parse_serve_args(args: &[String]) -> PulseResult<Command> {
    let mut port: u16 = 7878;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "-p" | "--port" => port = next_val(args, &mut i, "--port")?.parse()?,
            flag => {
                return Err(PulseError::InvalidArgument(format!(
                    "Unknown flag '{flag}' for serve"
                )));
            }
        }
        i += 1;
    }
    Ok(Command::Serve { port })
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
    fn parses_post_bench_with_headers_and_assertions() {
        let args = vec![
            "pulsecheck",
            "bench",
            "http://localhost:8000/api/v2/auth/login/",
            "-X",
            "POST",
            "-H",
            "Content-Type: application/json",
            "-d",
            "{\"email\":\"a\"}",
            "-n",
            "3",
            "-c",
            "10",
            "--expect-status",
            "200",
            "--max-p95",
            "150.5",
            "--md",
        ]
        .into_iter()
        .map(String::from);

        let cmd = Command::from_args(args).unwrap();
        assert_eq!(
            cmd,
            Command::Bench {
                target: TargetUrl::parse("http://localhost:8000/api/v2/auth/login/").unwrap(),
                method: HttpMethod::Post,
                headers: vec![HttpHeader {
                    name: "Content-Type".to_string(),
                    value: "application/json".to_string()
                }],
                body: Some("{\"email\":\"a\"}".to_string()),
                requests: 3,
                concurrency: 3,
                timeout_ms: 5000,
                format: OutputFormat::Markdown,
                save_path: None,
                expect_status: Some(200),
                max_p95_ms: Some(150.5),
            }
        );
    }

    #[test]
    fn parses_https_url_with_default_port() {
        let target = TargetUrl::parse("https://lambda.pythonanywhere.com/api/health/").unwrap();
        assert_eq!(target.scheme, "https");
        assert_eq!(target.host, "lambda.pythonanywhere.com");
        assert_eq!(target.port, 443);
        assert_eq!(target.path, "/api/health/");
    }
}
