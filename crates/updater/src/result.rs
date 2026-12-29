//! Custom updater error types with improved type safety and error handling

use thiserror::Error as ThisError;

/// Main error type for Releasaurus operations.
#[derive(ThisError, Debug)]
pub enum Error {
    /// The [`FileLoader`][releasaurus_types::FileLoader] failed to read a
    /// manifest. Downcast to its error type for the specific cause.
    #[error(transparent)]
    LoadFile(Box<dyn std::error::Error + Send + Sync>),

    #[error("JSON parse error: {0}")]
    JsonParseError(#[from] serde_json::Error),

    #[error("TOML edit error: {0}")]
    TomlEditError(#[from] toml_edit::TomlError),

    #[error("XML parse error: {0}")]
    XmlError(#[from] quick_xml::Error),

    #[error("UTF-8 conversion error: {0}")]
    Utf8Error(#[from] std::string::FromUtf8Error),

    #[error("Regular expression error: {0}")]
    RegexError(#[from] regex::Error),

    #[error("error: {0}")]
    Other(String),
}

// Implement From for std::io::Error - uses Other variant for generic I/O errors
impl From<std::io::Error> for Error {
    fn from(err: std::io::Error) -> Self {
        Self::Other(err.to_string())
    }
}

/// Result type alias using updater::Error
pub type Result<T> = std::result::Result<T, Error>;
