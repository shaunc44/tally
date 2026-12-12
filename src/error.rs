//! One error type for the whole program.
//!
//! Each variant is a distinct way things can go wrong. Functions return
//! `Result<T, LedgerError>` and use `?` to pass failures up to `main`,
//! which is the only place that prints them.

use std::fmt;
use std::io;

use crate::money::Money;

#[derive(Debug)]
pub enum LedgerError {
    Io {
        path: String,
        source: io::Error,
    },
    Parse {
        line: usize,
        message: String,
    },
    Unbalanced {
        line: usize,
        description: String,
        off_by: Money,
    },
    Usage(String),
}

impl LedgerError {
    pub fn parse(line: usize, message: impl Into<String>) -> Self {
        LedgerError::Parse {
            line,
            message: message.into(),
        }
    }
}

impl fmt::Display for LedgerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LedgerError::Io { path, source } => write!(f, "cannot read '{path}': {source}"),
            LedgerError::Parse { line, message } => write!(f, "line {line}: {message}"),
            LedgerError::Unbalanced {
                line,
                description,
                off_by,
            } => write!(
                f,
                "line {line}: transaction '{description}' does not balance (off by {off_by})"
            ),
            LedgerError::Usage(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for LedgerError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            LedgerError::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}
