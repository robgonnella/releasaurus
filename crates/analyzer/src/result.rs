//! Custom analyzer error types with improved type safety and error handling

use thiserror::Error as ThisError;

/// Main error type for Releasaurus operations.
#[derive(ThisError, Debug)]
pub enum Error {
    #[error("forge error: {0}")]
    ForgeError(#[from] releasaurus_forge::Error),

    #[error("regex error: {0}")]
    RegexError(#[from] regex::Error),

    #[error("semver error: {0}")]
    SemverError(#[from] semver::Error),

    #[error("tera error: {0}")]
    TeraError(#[from] tera::Error),
}

/// Result type alias using analyzer::Error
pub type Result<T> = std::result::Result<T, Error>;
