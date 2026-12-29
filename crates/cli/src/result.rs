//! Error type for the command line interface.

use releasaurus_core::{forge, orchestrator, resolver};
use thiserror::Error as ThisError;

/// Errors from parsing arguments and running commands.
#[derive(ThisError, Debug)]
#[non_exhaustive]
pub enum Error {
    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),

    #[error("Invalid arguments: {0}")]
    InvalidArgs(String),

    #[error(transparent)]
    Forge(#[from] forge::Error),

    #[error(transparent)]
    Resolver(#[from] resolver::Error),

    #[error(transparent)]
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

#[cfg(test)]
mod tests {
    use super::*;
    use releasaurus_core::updater;

    /// Every link in the source chain is printed as its own line, so a
    /// wrapper that adds a link repeats its cause.
    #[test]
    fn wrapped_errors_are_reported_once() {
        let api_error = || forge::Error::api("boom");

        let errors: [orchestrator::Error; 3] = [
            api_error().into(),
            updater::Error::LoadFile(Box::new(api_error())).into(),
            resolver::Error::invalid_config("boom").into(),
        ];

        for err in errors.map(Error::from) {
            let first: &dyn std::error::Error = &err;
            let links =
                std::iter::successors(Some(first), |e| e.source()).count();
            assert_eq!(links, 1, "{err:?}");
        }
    }
}
