//! Error type for loading and validating configuration.

use thiserror::Error as ThisError;

/// Errors from loading and validating configuration.
#[derive(ThisError, Debug)]
#[non_exhaustive]
pub enum Error {
    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),

    #[error("Base branch not configured")]
    BaseBranchNotConfigured,

    #[error("Datetime parse error: {0}")]
    ChronoParseError(#[from] chrono::ParseError),
}

impl Error {
    /// Create an invalid config error
    pub fn invalid_config(msg: impl Into<String>) -> Self {
        Self::InvalidConfig(msg.into())
    }
}

/// Result type alias using config::Error
pub type Result<T> = std::result::Result<T, Error>;
