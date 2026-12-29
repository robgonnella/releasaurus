//! Error type for commit analysis and changelog generation.

use thiserror::Error as ThisError;

/// Errors from commit analysis and changelog generation.
#[derive(ThisError, Debug)]
#[non_exhaustive]
pub enum Error {
    #[error(transparent)]
    TypesError(#[from] releasaurus_types::Error),

    #[error("regex error: {0}")]
    RegexError(#[from] regex::Error),

    #[error("semver error: {0}")]
    SemverError(#[from] semver::Error),

    #[error("tera error: {0}")]
    TeraError(#[from] tera::Error),
}

/// Result type alias using analyzer::Error
pub type Result<T> = std::result::Result<T, Error>;
