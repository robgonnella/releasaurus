//! Error type for forge and git operations.

use thiserror::Error as ThisError;

/// Result type alias using forge::Error
pub type Result<T> = std::result::Result<T, Error>;

/// Errors from forge and git operations.
#[derive(ThisError, Debug)]
#[non_exhaustive]
pub enum Error {
    // Forge/Git errors
    #[error("Forge operation failed: {0}")]
    ApiError(String),

    #[error("Invalid arguments: {0}")]
    InvalidArgs(String),

    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),

    #[error("Git operation failed: {0}")]
    GitError(#[from] git2::Error),

    #[error("Git operation failed: {0}")]
    GitOther(String),

    #[error("Push of '{reference}' was rejected: {reason}")]
    PushRejected { reference: String, reason: String },

    #[error(
        "'{branch}' must be checked out, but HEAD is detached: run `git switch -C {branch} origin/{branch}` first"
    )]
    DetachedHead { branch: String },

    #[error(
        "'{branch}' must be checked out, but '{current}' is: run `git switch {branch}` first"
    )]
    WrongBranch { branch: String, current: String },

    // Network/API errors
    #[error("Network request failed: {0}")]
    NetworkError(String),

    #[error("API authentication failed: {0}")]
    AuthenticationError(String),

    #[error("API rate limit exceeded")]
    RateLimitExceeded,

    // Gitlab errors
    #[error("gitlab error: {0}")]
    GitLabError(String),

    #[error("Datetime parse error: {0}")]
    ChronoParseError(#[from] chrono::ParseError),

    #[error("Base64 decode error: {0}")]
    Base64DecodeError(#[from] base64::DecodeError),

    #[error("UTF-8 conversion error: {0}")]
    Utf8Error(#[from] std::string::FromUtf8Error),

    #[error("URL parse error: {0}")]
    UrlError(#[from] url::ParseError),

    #[error("error: {0}")]
    Other(String),
}

impl Error {
    /// Create a forge error with context
    pub fn api(msg: impl Into<String>) -> Self {
        Self::ApiError(msg.into())
    }

    /// Create an invalid config error
    pub fn invalid_config(msg: impl Into<String>) -> Self {
        Self::InvalidConfig(msg.into())
    }

    /// Create a git error with context
    pub fn git_other(msg: impl Into<String>) -> Self {
        Self::GitOther(msg.into())
    }

    pub fn other(msg: impl Into<String>) -> Self {
        Self::Other(msg.into())
    }
}

// Implement From for reqwest errors (network/API)
impl From<reqwest::Error> for Error {
    fn from(err: reqwest::Error) -> Self {
        if err.is_timeout() || err.is_connect() {
            Self::NetworkError(err.to_string())
        } else if err.is_status() {
            if let Some(status) = err.status() {
                if status.as_u16() == 401 || status.as_u16() == 403 {
                    Self::AuthenticationError(err.to_string())
                } else if status.as_u16() == 429 {
                    Self::RateLimitExceeded
                } else {
                    Self::NetworkError(err.to_string())
                }
            } else {
                Self::NetworkError(err.to_string())
            }
        } else {
            Self::NetworkError(err.to_string())
        }
    }
}

// Implement From for reqwest header errors (needs custom message)
impl From<reqwest::header::InvalidHeaderValue> for Error {
    fn from(err: reqwest::header::InvalidHeaderValue) -> Self {
        Self::AuthenticationError(format!("Invalid header value: {}", err))
    }
}

// Implement From for octocrab errors (GitHub API)
impl From<octocrab::Error> for Error {
    fn from(err: octocrab::Error) -> Self {
        match &err {
            octocrab::Error::GitHub { source, .. }
                if source.message.contains("rate limit") =>
            {
                Self::RateLimitExceeded
            }
            _ => Self::ApiError(format!("GitHub API error: {}", err)),
        }
    }
}

// Implement From for gitlab errors
impl From<gitlab::api::ApiError<gitlab::RestError>> for Error {
    fn from(err: gitlab::api::ApiError<gitlab::RestError>) -> Self {
        Self::ApiError(format!("GitLab API error: {}", err))
    }
}

impl From<gitlab::GitlabError> for Error {
    fn from(err: gitlab::GitlabError) -> Self {
        Self::ApiError(format!("GitLab error: {}", err))
    }
}

// Implement From for various builder errors from derive_builder
// These are used by octocrab and gitlab crates

impl From<gitlab::api::projects::merge_requests::MergeRequestsBuilderError>
    for Error
{
    fn from(
        err: gitlab::api::projects::merge_requests::MergeRequestsBuilderError,
    ) -> Self {
        Self::GitLabError(format!("Builder error: {}", err))
    }
}

impl From<gitlab::api::projects::repository::commits::CreateCommitBuilderError>
    for Error
{
    fn from(
        err: gitlab::api::projects::repository::commits::CreateCommitBuilderError,
    ) -> Self {
        Self::GitLabError(format!("Builder error: {}", err))
    }
}

impl From<gitlab::api::projects::repository::commits::CommitActionBuilderError>
    for Error
{
    fn from(
        err: gitlab::api::projects::repository::commits::CommitActionBuilderError,
    ) -> Self {
        Self::GitLabError(format!("Builder error: {}", err))
    }
}

impl From<gitlab::api::projects::repository::files::FileBuilderError>
    for Error
{
    fn from(
        err: gitlab::api::projects::repository::files::FileBuilderError,
    ) -> Self {
        Self::GitLabError(format!("Builder error: {}", err))
    }
}

impl From<gitlab::api::projects::merge_requests::CreateMergeRequestBuilderError>
    for Error
{
    fn from(
        err: gitlab::api::projects::merge_requests::CreateMergeRequestBuilderError,
    ) -> Self {
        Self::GitLabError(format!("Builder error: {}", err))
    }
}

impl From<gitlab::api::projects::merge_requests::EditMergeRequestBuilderError>
    for Error
{
    fn from(
        err: gitlab::api::projects::merge_requests::EditMergeRequestBuilderError,
    ) -> Self {
        Self::GitLabError(format!("Builder error: {}", err))
    }
}

impl From<gitlab::api::projects::labels::CreateLabelBuilderError> for Error {
    fn from(
        err: gitlab::api::projects::labels::CreateLabelBuilderError,
    ) -> Self {
        Self::GitLabError(format!("Builder error: {}", err))
    }
}

impl From<gitlab::api::projects::repository::tags::TagsBuilderError> for Error {
    fn from(
        err: gitlab::api::projects::repository::tags::TagsBuilderError,
    ) -> Self {
        Self::GitLabError(format!("Builder error: {}", err))
    }
}

impl From<gitlab::api::projects::repository::tags::TagBuilderError> for Error {
    fn from(
        err: gitlab::api::projects::repository::tags::TagBuilderError,
    ) -> Self {
        Self::GitLabError(format!("Builder error: {}", err))
    }
}

impl From<gitlab::api::projects::repository::tags::CreateTagBuilderError>
    for Error
{
    fn from(
        err: gitlab::api::projects::repository::tags::CreateTagBuilderError,
    ) -> Self {
        Self::GitLabError(format!("Builder error: {}", err))
    }
}

impl From<gitlab::api::projects::releases::CreateReleaseBuilderError>
    for Error
{
    fn from(
        err: gitlab::api::projects::releases::CreateReleaseBuilderError,
    ) -> Self {
        Self::GitLabError(format!("Builder error: {}", err))
    }
}

impl From<gitlab::api::projects::ProjectBuilderError> for Error {
    fn from(err: gitlab::api::projects::ProjectBuilderError) -> Self {
        Self::GitLabError(format!("Builder error: {}", err))
    }
}

impl From<gitlab::api::projects::labels::LabelsBuilderError> for Error {
    fn from(err: gitlab::api::projects::labels::LabelsBuilderError) -> Self {
        Self::GitLabError(format!("Builder error: {}", err))
    }
}

impl From<gitlab::api::projects::repository::commits::CommitsBuilderError>
    for Error
{
    fn from(
        err: gitlab::api::projects::repository::commits::CommitsBuilderError,
    ) -> Self {
        Self::GitLabError(format!("Builder error: {}", err))
    }
}

impl From<crate::gitlab::GitlabCommitMergeRequestsBuilderError> for Error {
    fn from(err: crate::gitlab::GitlabCommitMergeRequestsBuilderError) -> Self {
        Self::GitLabError(format!("Builder error: {}", err))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_display_formats() {
        let err = Error::api("API call failed");
        assert_eq!(err.to_string(), "Forge operation failed: API call failed");

        let err = Error::invalid_config("missing field");
        assert_eq!(err.to_string(), "Invalid configuration: missing field");
    }

    #[test]
    fn test_error_helpers() {
        let err = Error::api("API call failed");
        assert!(matches!(err, Error::ApiError(_)));

        let err = Error::invalid_config("missing field");
        assert!(matches!(err, Error::InvalidConfig(_)));
    }

    #[test]
    fn test_from_conversions() {
        let err: Error = url::Url::parse("invalid").unwrap_err().into();
        assert!(matches!(err, Error::UrlError(_)));
    }
}
