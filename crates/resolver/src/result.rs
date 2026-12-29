//! Custom resolver error types with improved type safety and error handling

// use releasaurus_config::result::Error as ConfigError;
use thiserror::Error as ThisError;

/// Main error type for Releasaurus operations.
#[derive(ThisError, Debug)]
pub enum Error {
    #[error("invalid config: {0}")]
    InvalidConfig(String),

    #[error("regex error: {0}")]
    RegexError(#[from] regex::Error),
}

impl Error {
    pub fn invalid_config(msg: impl Into<String>) -> Self {
        Self::InvalidConfig(msg.into())
    }
}

/// Result type alias using analyzer::Error
pub type Result<T> = std::result::Result<T, Error>;
