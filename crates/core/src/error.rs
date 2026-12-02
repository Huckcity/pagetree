//! Errors carried across component boundaries.

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// The input is not a PDF or is truncated beyond repair.
    Parse { offset: usize, message: String },
    /// A legal PDF feature Pagetree does not implement yet.
    Unsupported(String),
    /// A configured limit (pages, size, time) was hit.
    Limit(String),
    /// A component was used without its prerequisite analysis.
    State(String),
    /// I/O from a caller-supplied stream or path.
    Io(String),
    /// A bug or an invariant broken inside Pagetree.
    Internal(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Parse { offset, message } => {
                write!(f, "parse error at byte {offset}: {message}")
            }
            Error::Unsupported(m) => write!(f, "unsupported: {m}"),
            Error::Limit(m) => write!(f, "limit reached: {m}"),
            Error::State(m) => write!(f, "invalid state: {m}"),
            Error::Io(m) => write!(f, "io: {m}"),
            Error::Internal(m) => write!(f, "internal: {m}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T, E = Error> = std::result::Result<T, E>;
