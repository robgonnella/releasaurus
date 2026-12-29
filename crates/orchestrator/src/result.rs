//! Custom analyzer error types with improved type safety and error handling

use thiserror::Error as ThisError;

/// Main error type for Releasaurus operations.
#[derive(ThisError, Debug)]
pub enum Error {
    #[error("invalid config: {0}")]
    InvalidConfig(String),

    #[error("invalid args: {0}")]
    InvalidArgs(String),

    #[error("JSON parse error: {0}")]
    JsonParseError(#[from] serde_json::Error),

    #[error("resolver error: {0}")]
    ResolverError(#[from] releasaurus_resolver::Error),

    #[error("forge error: {0}")]
    ForgeError(#[from] releasaurus_forge::Error),

    #[error("updater error: {0}")]
    UpdaterError(#[from] releasaurus_updater::Error),

    #[error("analyzer error: {0}")]
    AnalyzerError(#[from] releasaurus_analyzer::Error),

    #[error("tera error: {0}")]
    TeraError(#[from] tera::Error),

    #[error("error: {0}")]
    Other(String),

    #[error(
        "Found pending release (PR #{pr_number}) on branch '{branch}' that has not been tagged yet: cannot continue, must finish previous release first"
    )]
    PendingRelease { branch: String, pr_number: u64 },

    #[error(
        "`release-direct` only partially completed: release commit {sha} is on '{branch}' and tag(s) [{tags}] were created, but '{failed_tag}' failed to publish: {cause}. Re-running `release-direct` will not finish this release: check which of the tags listed above already have a published release and publish the rest manually"
    )]
    PartialDirectRelease {
        sha: String,
        branch: String,
        tags: String,
        failed_tag: String,
        cause: String,
    },

    #[error(
        "Tag '{tag}' was created at {sha} but publishing its release failed: {cause}. The release PR keeps its pending label, so re-running `releasaurus release` will retry the publish"
    )]
    ReleaseNotPublished {
        tag: String,
        sha: String,
        cause: String,
    },
}

impl Error {
    pub fn other(msg: impl Into<String>) -> Self {
        Self::Other(msg.into())
    }

    pub fn invalid_config(msg: impl Into<String>) -> Self {
        Self::InvalidConfig(msg.into())
    }

    /// Create a pending release error
    pub fn pending_release(branch: impl Into<String>, pr_number: u64) -> Self {
        Self::PendingRelease {
            branch: branch.into(),
            pr_number,
        }
    }

    /// Create an error for a tag that was created but whose release
    /// could not be published.
    pub fn release_not_published(
        tag: impl Into<String>,
        sha: impl Into<String>,
        cause: &Self,
    ) -> Self {
        Self::ReleaseNotPublished {
            tag: tag.into(),
            sha: sha.into(),
            cause: cause.to_string(),
        }
    }

    /// Create a partial `release-direct` error. `tags` are the tags that
    /// were created before `failed_tag` failed to publish.
    pub fn partial_direct_release(
        sha: impl Into<String>,
        branch: impl Into<String>,
        tags: &[&str],
        failed_tag: impl Into<String>,
        cause: &Error,
    ) -> Self {
        Self::PartialDirectRelease {
            sha: sha.into(),
            branch: branch.into(),
            tags: tags.join(", "),
            failed_tag: failed_tag.into(),
            cause: cause.to_string(),
        }
    }
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Self::other(e.to_string())
    }
}

/// Result type alias using orchestrator::Error
pub type Result<T> = std::result::Result<T, Error>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_error_helpers() {
        let err = Error::invalid_config("missing field");
        assert!(matches!(err, Error::InvalidConfig(_)));

        let err = Error::pending_release("main", 42);
        assert!(matches!(err, Error::PendingRelease { .. }));

        let cause = Error::other("some error");

        let err = Error::partial_direct_release(
            "abc123",
            "main",
            &["v1.0.0", "pkg-b-v2.0.0"],
            "pkg-b-v2.0.0",
            &cause,
        );
        assert!(matches!(err, Error::PartialDirectRelease { .. }));

        let err = Error::release_not_published("v1.0.0", "abc123", &cause);
        assert!(matches!(err, Error::ReleaseNotPublished { .. }));
    }
}
