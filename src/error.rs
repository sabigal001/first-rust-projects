use std::fmt;
use std::io;
use std::num::ParseIntError;

/// Unified error type for PulseCheck.
///
/// Unlike exceptions in Python or JavaScript, Rust forces every fallible
/// function to declare errors explicitly in its return type via `Result<T, PulseError>`.
#[derive(Debug)]
pub enum PulseError {
    InvalidArgument(String),
    InvalidUrl(String),
    Io(io::Error),
    ParseNumber(ParseIntError),
    InvalidHttpResponse(String),
}

pub type PulseResult<T> = Result<T, PulseError>;

impl fmt::Display for PulseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidArgument(msg) => write!(f, "Invalid argument: {msg}"),
            Self::InvalidUrl(msg) => write!(f, "Invalid URL: {msg}"),
            Self::Io(err) => write!(f, "I/O error: {err}"),
            Self::ParseNumber(err) => write!(f, "Number parse error: {err}"),
            Self::InvalidHttpResponse(msg) => write!(f, "Invalid HTTP response: {msg}"),
        }
    }
}

impl std::error::Error for PulseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            Self::ParseNumber(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for PulseError {
    fn from(err: io::Error) -> Self {
        Self::Io(err)
    }
}

impl From<ParseIntError> for PulseError {
    fn from(err: ParseIntError) -> Self {
        Self::ParseNumber(err)
    }
}
