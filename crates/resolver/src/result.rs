//! Error type for resolving configuration.

use thiserror::Error as ThisError;

/// Errors from resolving configuration.
#[derive(ThisError, Debug)]
#[non_exhaustive]
pub enum Error {
    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),

    #[error("regex error: {0}")]
    RegexError(#[from] regex::Error),
}

impl Error {
    pub fn invalid_config(msg: impl Into<String>) -> Self {
        Self::InvalidConfig(msg.into())
    }
}

/// Result type alias using resolver::Error
pub type Result<T> = std::result::Result<T, Error>;
