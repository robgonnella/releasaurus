//! Custom cli error types with improved type safety and error handling

use releasaurus_core::{forge, orchestrator, resolver};
use thiserror::Error as ThisError;

/// Main error type for Releasaurus operations.
#[derive(ThisError, Debug)]
pub enum Error {
    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),

    #[error("Invalid arguments: {0}")]
    InvalidArgs(String),

    #[error("forge error: {0}")]
    Forge(#[from] forge::Error),

    #[error("resolver error: {0}")]
    Resolver(#[from] resolver::Error),

    #[error("orchestrator error: {0}")]
    Orchestrator(#[from] orchestrator::Error),

    #[error("JSON parse error: {0}")]
    JsonParse(#[from] serde_json::Error),

    #[error("error: {0}")]
    Other(String),
}

impl Error {
    /// Create an invalid config error
    pub fn invalid_config(msg: impl Into<String>) -> Self {
        Self::InvalidConfig(msg.into())
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::Other(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, Error>;
