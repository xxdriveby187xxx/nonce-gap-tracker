use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TxRecord {
    pub address: String,
    pub nonce: u64,
}

pub fn parse_record(line: &str, line_no: usize) -> Result<TxRecord, AppError> {
    let address = extract_string_field(line, "address")
        .ok_or(AppError::MissingField { line: line_no, field: "address" })?;
    let nonce_text = extract_number_field(line, "nonce")
        .ok_or(AppError::MissingField { line: line_no, field: "nonce" })?;
    let nonce = nonce_text.parse::<u64>().map_err(|_| AppError::InvalidNonce {
        line: line_no,
        value: nonce_text,
    })?;
    if !address.starts_with("0x") || address.len() < 3 {
        return Err(AppError::InvalidAddress { line: line_no, value: address });
    }
    Ok(TxRecord { address, nonce })
}

fn extract_string_field(line: &str, key: &str) -> Option<String> {
    let needle = format!(r#""{key}""#);
    let key_at = line.find(&needle)?;
    let after_key = &line[key_at + needle.len()..];
    let colon = after_key.find(':')?;
    let rest = after_key[colon + 1..].trim_start();
    let mut chars = rest.char_indices();
    let (_, first) = chars.next()?;
    if first != '"' {
        return None;
    }
    let mut value = String::new();
    let mut escaped = false;
    for (_, ch) in chars {
        if escaped {
            value.push(ch);
            escaped = false;
            continue;
        }
        if ch == char::from(92) {
            escaped = true;
            continue;
        }
        if ch == '"' {
            return Some(value);
        }
        value.push(ch);
    }
    None
}

fn extract_number_field(line: &str, key: &str) -> Option<String> {
    let needle = format!(r#""{key}""#);
    let key_at = line.find(&needle)?;
    let after_key = &line[key_at + needle.len()..];
    let colon = after_key.find(':')?;
    let rest = after_key[colon + 1..].trim_start();
    let end = rest.find(|ch: char| !ch.is_ascii_digit()).unwrap_or(rest.len());
    if end == 0 {
        None
    } else {
        Some(rest[..end].to_string())
    }
}

pub fn load_records(path: &Path) -> Result<Vec<TxRecord>, AppError> {
    let text = fs::read_to_string(path)?;
    let mut records = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line_no = index + 1;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if !trimmed.starts_with('{') || !trimmed.ends_with('}') {
            return Err(AppError::InvalidJson {
                line: line_no,
                detail: "expected a JSON object".to_string(),
            });
        }
        records.push(parse_record(trimmed, line_no)?);
    }
    Ok(records)
}

pub fn nonce_gaps(records: &[TxRecord], address: &str) -> Result<Vec<(u64, u64)>, AppError> {
    let mut nonces: Vec<u64> = records
        .iter()
        .filter(|record| record.address.eq_ignore_ascii_case(address))
        .map(|record| record.nonce)
        .collect();
    if nonces.is_empty() {
        return Err(AppError::NoMatchingAddress(address.to_string()));
    }
    nonces.sort_unstable();
    nonces.dedup();
    let mut gaps = Vec::new();
    for pair in nonces.windows(2) {
        let previous = pair[0];
        let next = pair[1];
        if let Some(expected) = previous.checked_add(1) {
            if next > expected {
                gaps.push((expected, next - 1));
            }
        }
    }
    Ok(gaps)
}
