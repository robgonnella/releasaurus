//! Error type for parsing versions and building links.

use thiserror::Error as ThisError;

/// Errors from parsing versions and building links.
#[derive(ThisError, Debug)]
#[non_exhaustive]
pub enum Error {
    #[error(transparent)]
    ConfigError(#[from] releasaurus_config::Error),

    #[error("Invalid version format: {0}")]
    InvalidVersion(#[from] semver::Error),

    #[error("tag version {0} is not a semantic version")]
    NotSemantic(String),

    #[error("URL parse error: {0}")]
    UrlError(#[from] url::ParseError),
}

/// Result type alias using types::Error
pub type Result<T> = std::result::Result<T, Error>;
