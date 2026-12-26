//! Configuration and URL types for Git forge platform connections.
use secrecy::SecretString;
use std::{env, sync::LazyLock};

use crate::result::{ReleasaurusError, Result};

pub(crate) static USER_AGENT: LazyLock<String> =
    LazyLock::new(|| format!("Releasaurus/{}", env!("CARGO_PKG_VERSION")));

/// URL scheme for a remote repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scheme {
    Http,
    Https,
}

impl std::fmt::Display for Scheme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Scheme::Http => write!(f, "http"),
            Scheme::Https => write!(f, "https"),
        }
    }
}

/// A repository URL with its parsed components.
///
/// Construct this directly from the components of your parsed URL.
/// The CLI crate uses `git_url_parse` to populate it; library
/// consumers can use any URL parser they prefer.
///
/// `Display` produces `scheme://host[:port]/path`.
#[derive(Debug, Clone)]
pub struct RepoUrl {
    /// Remote forge host (e.g. `"github.com"`).
    pub host: String,
    /// Repository owner or organisation.
    pub owner: String,
    /// Repository name.
    pub name: String,
    /// Full project path (e.g. `"owner/repo"` or
    /// `"group/subgroup/repo"` for nested GitLab groups).
    pub path: String,
    /// Optional port for self-hosted instances.
    pub port: Option<u16>,
    /// URL scheme.
    pub scheme: Scheme,
    /// Token embedded in the URL (e.g.
    /// `https://TOKEN@github.com/...`). Set to `None` if the URL
    /// contains no embedded token. [`SecretString`] comes from the
    /// [`secrecy`](https://docs.rs/secrecy) crate.
    pub token: Option<SecretString>,
}

impl RepoUrl {
    pub fn link_base_url(&self) -> String {
        match self.port {
            Some(port) => format!("{}://{}:{}", self.scheme, self.host, port),
            None => format!("{}://{}", self.scheme, self.host),
        }
    }
}

impl std::fmt::Display for RepoUrl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.port {
            Some(port) => write!(
                f,
                "{}://{}:{}/{}",
                self.scheme, self.host, port, self.path
            ),
            None => write!(f, "{}://{}/{}", self.scheme, self.host, self.path),
        }
    }
}

/// Default page size for paginated commit queries
pub const DEFAULT_PAGE_SIZE: u8 = 50;
/// Default branch name prefix for release PRs.
pub const DEFAULT_PR_BRANCH_PREFIX: &str = "releasaurus-release";
/// Default color for releasaurus labels in hex format.
pub const DEFAULT_LABEL_COLOR: &str = "a47dab";
/// Label applied to release PRs after tagging is complete.
/// Uses the GitLab scoped-label separator `::` so that applying
/// this label automatically removes `PENDING_LABEL` on GitLab.
/// On GitHub and Gitea the `::` is treated as literal characters.
pub const TAGGED_LABEL: &str = "releasaurus::tagged";
/// Label applied to release PRs while waiting for merge.
/// Uses the GitLab scoped-label separator `::` so that applying
/// this label automatically removes `TAGGED_LABEL` on GitLab.
/// On GitHub and Gitea the `::` is treated as literal characters.
pub const PENDING_LABEL: &str = "releasaurus::pending";

/// Directory GitHub reads its own repository files from.
pub const GITHUB_CONFIG_DIR: &str = ".github";
/// Directory GitLab reads its own repository files from.
pub const GITLAB_CONFIG_DIR: &str = ".gitlab";
/// Directory Gitea reads its own repository files from.
pub const GITEA_CONFIG_DIR: &str = ".gitea";
/// Directory Forgejo reads its own repository files from.
pub const FORGEJO_CONFIG_DIR: &str = ".forgejo";
/// Directory Azure DevOps reads its own repository files from.
pub const AZURE_DEVOPS_CONFIG_DIR: &str = ".azuredevops";

/// Represents the default token variable names that are checked for
/// authenticating each forge type
#[derive(Clone, Copy, strum::Display)]
pub enum TokenVar {
    #[strum(to_string = "RELEASAURUS_GITHUB_TOKEN")]
    ReleasaurusGithub,
    #[strum(to_string = "GITHUB_TOKEN")]
    Github,
    #[strum(to_string = "RELEASAURUS_GITLAB_TOKEN")]
    ReleasaurusGitlab,
    #[strum(to_string = "GITLAB_TOKEN")]
    Gitlab,
    #[strum(to_string = "RELEASAURUS_GITEA_TOKEN")]
    ReleasaurusGitea,
    #[strum(to_string = "GITEA_TOKEN")]
    Gitea,
    #[strum(to_string = "RELEASAURUS_FORGEJO_TOKEN")]
    ReleasaurusForgejo,
    #[strum(to_string = "FORGEJO_TOKEN")]
    Forgejo,
    #[strum(to_string = "RELEASAURUS_AZURE_DEVOPS_TOKEN")]
    ReleasaurusAzureDevops,
    #[strum(to_string = "AZURE_DEVOPS_TOKEN")]
    AzureDevops,
}

/// Resolve authentication token from multiple sources in priority order:
/// 1. Explicitly provided token (CLI argument)
/// 2. Token embedded in the URL
/// 3. Environment variable (forge-specific)
///
/// Returns an error if no token is found from any source.
pub fn resolve_token(
    cli_token: Option<SecretString>,
    url_token: Option<&SecretString>,
    token_vars: Vec<TokenVar>,
) -> Result<SecretString> {
    cli_token
        .or_else(|| url_token.cloned())
        .or_else(|| {
            token_vars.iter().find_map(|v| {
                env::var(v.to_string()).ok().map(SecretString::from)
            })
        })
        .ok_or_else(|| {
            ReleasaurusError::AuthenticationError(
                "Token not provided".to_string(),
            )
        })
}

#[cfg(test)]
mod tests {
    use secrecy::ExposeSecret;

    use super::*;

    #[test]
    fn resolve_token_prefers_cli_token() {
        let cli_token = Some(SecretString::from("cli_token"));
        let url_token = SecretString::from("url_token");

        let result =
            resolve_token(cli_token, Some(&url_token), vec![TokenVar::Github]);

        assert_eq!(result.unwrap().expose_secret(), "cli_token");
    }

    #[test]
    fn resolve_token_falls_back_to_url_token() {
        let url_token = SecretString::from("url_token");

        let result =
            resolve_token(None, Some(&url_token), vec![TokenVar::Gitlab]);

        assert_eq!(result.unwrap().expose_secret(), "url_token");
    }

    #[test]
    fn resolve_token_falls_back_to_env_var() {
        temp_env::with_var(
            TokenVar::Github.to_string(),
            Some("env_token"),
            || {
                let result = resolve_token(None, None, vec![TokenVar::Github]);
                assert_eq!(result.unwrap().expose_secret(), "env_token");
            },
        );
    }

    #[test]
    fn resolve_token_prefers_releasaurus_prefixed_env_var() {
        // When both the RELEASAURUS_-prefixed var and the bare forge var
        // are set, the prefixed one wins. This lets users authenticate via
        // env on CI runners (Gitea/Forgejo) that auto-inject their own
        // value into the bare `*_TOKEN` name.
        temp_env::with_vars(
            [
                (
                    TokenVar::ReleasaurusForgejo.to_string(),
                    Some("releasaurus_token"),
                ),
                (TokenVar::Forgejo.to_string(), Some("injected_token")),
            ],
            || {
                let result = resolve_token(
                    None,
                    None,
                    vec![TokenVar::ReleasaurusForgejo, TokenVar::Forgejo],
                );
                assert_eq!(
                    result.unwrap().expose_secret(),
                    "releasaurus_token"
                );
            },
        );
    }

    #[test]
    fn resolve_token_falls_back_to_bare_env_var_when_prefixed_unset() {
        temp_env::with_vars(
            [
                (TokenVar::ReleasaurusForgejo.to_string(), None::<&str>),
                (TokenVar::Forgejo.to_string(), Some("bare_token")),
            ],
            || {
                let result = resolve_token(
                    None,
                    None,
                    vec![TokenVar::ReleasaurusForgejo, TokenVar::Forgejo],
                );
                assert_eq!(result.unwrap().expose_secret(), "bare_token");
            },
        );
    }

    #[test]
    fn resolve_token_errors_when_no_token_available() {
        temp_env::with_var_unset(TokenVar::Gitea.to_string(), || {
            let result = resolve_token(None, None, vec![TokenVar::Gitea]);
            assert!(result.is_err());
            let err = result.unwrap_err();
            assert!(matches!(err, ReleasaurusError::AuthenticationError(_)));
        });
    }

    #[test]
    fn link_base_url_without_port() {
        let url = RepoUrl {
            scheme: Scheme::Https,
            host: "gitea.example.com".to_string(),
            owner: "org".to_string(),
            name: "repo".to_string(),
            path: "/org/repo".to_string(),
            port: None,
            token: None,
        };
        assert_eq!(url.link_base_url(), "https://gitea.example.com");
    }

    #[test]
    fn link_base_url_with_port() {
        let url = RepoUrl {
            scheme: Scheme::Https,
            host: "gitea.example.com".to_string(),
            owner: "org".to_string(),
            name: "repo".to_string(),
            path: "/org/repo".to_string(),
            port: Some(3000),
            token: None,
        };
        assert_eq!(url.link_base_url(), "https://gitea.example.com:3000");
    }

    #[test]
    fn resolve_token_cli_takes_precedence_over_env() {
        temp_env::with_var(
            TokenVar::Gitea.to_string(),
            Some("env_token"),
            || {
                let cli_token = Some(SecretString::from("cli_token"));
                let result =
                    resolve_token(cli_token, None, vec![TokenVar::Gitea]);
                assert_eq!(result.unwrap().expose_secret(), "cli_token");
            },
        );
    }

    #[test]
    fn resolve_token_url_takes_precedence_over_env() {
        temp_env::with_var(
            TokenVar::Gitlab.to_string(),
            Some("env_token"),
            || {
                let url_token = SecretString::from("url_token");
                let result = resolve_token(
                    None,
                    Some(&url_token),
                    vec![TokenVar::Gitlab],
                );
                assert_eq!(result.unwrap().expose_secret(), "url_token");
            },
        );
    }
}
