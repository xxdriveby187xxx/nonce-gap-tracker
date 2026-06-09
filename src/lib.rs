use std::fmt;
use std::io;

#[derive(Debug)]
pub enum AppError {
    Io(io::Error),
    InvalidJson { line: usize, detail: String },
    MissingField { line: usize, field: &'static str },
    InvalidNonce { line: usize, value: String },
    InvalidAddress { line: usize, value: String },
    NoMatchingAddress(String),
    Usage(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Io(err) => write!(f, "i/o error: {err}"),
            AppError::InvalidJson { line, detail } => write!(f, "line {line}: invalid json: {detail}"),
            AppError::MissingField { line, field } => write!(f, "line {line}: missing field `{field}`"),
            AppError::InvalidNonce { line, value } => write!(f, "line {line}: invalid nonce `{value}`"),
            AppError::InvalidAddress { line, value } => write!(f, "line {line}: invalid address `{value}`"),
            AppError::NoMatchingAddress(address) => write!(f, "no records for address {address}"),
            AppError::Usage(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for AppError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            AppError::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for AppError {
    fn from(err: io::Error) -> Self {
        AppError::Io(err)
    }
}
