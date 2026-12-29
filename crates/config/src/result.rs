//! Custom config error types with improved type safety and error handling

use thiserror::Error as ThisError;

/// Main error type for Releasaurus operations.
#[derive(ThisError, Debug)]
pub enum Error {
    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),

    #[error("Base branch not configured")]
    BaseBranchNotConfigured,

    #[error("chrono parse error: {0}")]
    Other(#[from] chrono::ParseError),
}

impl Error {
    /// Create an invalid config error
    pub fn invalid_config(msg: impl Into<String>) -> Self {
        Self::InvalidConfig(msg.into())
    }
}

/// Result type alias using config::Error
pub type Result<T> = std::result::Result<T, Error>;
