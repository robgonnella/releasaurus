//! CLI top-level definition for release automation workflow.

use crate::result::{Error, Result};
use clap::{Args, Parser, Subcommand, ValueEnum};
use percent_encoding::percent_decode_str;
use releasaurus_core::{
    config::{
        merge::Merge,
        overrides::{CommitModifiers, GlobalOverrides, PackageOverrides},
        prerelease::PrereleaseStrategy,
        repository::RewordedCommit,
        versioning::VersionType,
    },
    forge::{
        azure_devops::{AzureDevops, url_parse::azure_git_url_to_repo_url},
        config::{RepoUrl, Scheme, TokenVar, resolve_token},
        forgejo::Forgejo,
        gitea::Gitea,
        github::Github,
        gitlab::Gitlab,
        local::{LocalRepo, Remote},
        signing::Signer,
        traits::Forge,
    },
    resolver::validate_sha,
};
use secrecy::SecretString;
use serde::Deserialize;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    str::FromStr,
    sync::Arc,
};
use url::Url;

pub mod get;
mod signing;

/// Global CLI arguments for forge configuration and debugging.
#[derive(Parser, Debug)]
#[command(version, about)]
pub struct Cli {
    #[command(flatten)]
    pub forge_args: ForgeArgs,

    /// Enable debug logging
    #[arg(long, default_value_t = false, global = true)]
    pub debug: bool,

    /// Base branch for releases. Defaults to repository's default branch
    #[arg(long, global = true)]
    pub base_branch: Option<String>,

    /// Path to the configuration file, relative to the repository root.
    /// Defaults to the first "releasaurus.toml" found in the repository root,
    /// ".config/", or the forge's own directory (e.g. ".github/")
    #[arg(long, global = true, env = "RELEASAURUS_CONFIG")]
    pub config: Option<PathBuf>,

    /// Subcommand to execute
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Clone, Args)]
pub struct ForgeArgs {
    /// Targets a specific forge: github, gitlab, gitea, forgejo,
    /// azure-devops, or local. Falls back to env var: RELEASAURUS_FORGE
    #[arg(short, long, value_enum, global = true, env = "RELEASAURUS_FORGE")]
    pub forge: Option<ForgeType>,

    /// Repository URL. Falls back to env var: RELEASAURUS_REPO
    #[arg(short, long, global = true, env = "RELEASAURUS_REPO")]
    pub repo: Option<String>,

    /// Optional path to local repository. Performs local git operations for
    /// commit analysis, file updates, commits, tagging, pushing, and only uses
    /// remote forge for PR and release creation.
    /// Falls back to env var: RELEASAURUS_LOCAL_PATH
    #[arg(long, global = true, env = "RELEASAURUS_LOCAL_PATH")]
    pub local_path: Option<PathBuf>,

    /// Authentication token. Falls back to env vars:
    /// GITHUB_TOKEN, GITLAB_TOKEN, GITEA_TOKEN, FORGEJO_TOKEN,
    /// AZURE_DEVOPS_TOKEN
    #[arg(short, long, global = true)]
    pub token: Option<SecretString>,

    /// Path to an OpenSSH private key that signs commits and tags. Needs
    /// --local-path. Falls back to env var: RELEASAURUS_SIGNING_KEY_FILE.
    /// To pass the key itself, set RELEASAURUS_SIGNING_KEY instead. If the
    /// key has a passphrase, set RELEASAURUS_SIGNING_KEY_PASSPHRASE
    #[arg(
        long,
        global = true,
        env = "RELEASAURUS_SIGNING_KEY_FILE",
        hide_env_values = true
    )]
    pub signing_key_file: Option<PathBuf>,
}

impl ForgeArgs {
    /// Connects to the forge. In hybrid mode, `signer` signs the commits and
    /// tags it creates.
    pub async fn forge(
        &self,
        signer: Option<Box<dyn Signer>>,
    ) -> Result<Box<dyn Forge>> {
        let inferred_forge = self
            .forge
            .or_else(|| self.repo.as_deref().and_then(infer_forge_from_url));
        if let Some(forge_type) = inferred_forge.as_ref()
            && let Some(git_url) = self.repo.as_ref()
        {
            let forge: Box<dyn Forge> = match forge_type {
                ForgeType::Github => {
                    let repo = git_url_to_repo_url(git_url)?;
                    let github =
                        Github::new(repo.clone(), self.token.clone()).await?;
                    if let Some(local_path) = self.local_path.as_ref() {
                        self.resolve_hybrid_forge(
                            Arc::new(github),
                            local_path,
                            &repo,
                            vec![TokenVar::ReleasaurusGithub, TokenVar::Github],
                            signer,
                        )
                        .await?
                    } else {
                        Box::new(github)
                    }
                }
                ForgeType::Gitlab => {
                    let repo = git_url_to_repo_url(git_url)?;
                    let gitlab =
                        Gitlab::new(repo.clone(), self.token.clone()).await?;
                    if let Some(local_path) = self.local_path.as_ref() {
                        self.resolve_hybrid_forge(
                            Arc::new(gitlab),
                            local_path,
                            &repo,
                            vec![TokenVar::ReleasaurusGitlab, TokenVar::Gitlab],
                            signer,
                        )
                        .await?
                    } else {
                        Box::new(gitlab)
                    }
                }
                ForgeType::Gitea => {
                    let repo = git_url_to_repo_url(git_url)?;
                    let gitea =
                        Gitea::new(repo.clone(), self.token.clone(), None)
                            .await?;
                    if let Some(local_path) = self.local_path.as_ref() {
                        self.resolve_hybrid_forge(
                            Arc::new(gitea),
                            local_path,
                            &repo,
                            vec![TokenVar::ReleasaurusGitea, TokenVar::Gitea],
                            signer,
                        )
                        .await?
                    } else {
                        Box::new(gitea)
                    }
                }
                ForgeType::Forgejo => {
                    let repo = git_url_to_repo_url(git_url)?;
                    let forgejo =
                        Forgejo::new(repo.clone(), self.token.clone()).await?;
                    if let Some(local_path) = self.local_path.as_ref() {
                        self.resolve_hybrid_forge(
                            Arc::new(forgejo),
                            local_path,
                            &repo,
                            vec![
                                TokenVar::ReleasaurusForgejo,
                                TokenVar::Forgejo,
                            ],
                            signer,
                        )
                        .await?
                    } else {
                        Box::new(forgejo)
                    }
                }
                ForgeType::AzureDevops => {
                    let repo = azure_git_url_to_repo_url(git_url)?;
                    let azure =
                        AzureDevops::new(repo.clone(), self.token.clone())
                            .await?;
                    if let Some(local_path) = self.local_path.as_ref() {
                        self.resolve_hybrid_forge(
                            Arc::new(azure),
                            local_path,
                            &repo,
                            vec![
                                TokenVar::ReleasaurusAzureDevops,
                                TokenVar::AzureDevops,
                            ],
                            signer,
                        )
                        .await?
                    } else {
                        Box::new(azure)
                    }
                }
                ForgeType::Local => {
                    Box::new(LocalRepo::new(Path::new(git_url), None).await?)
                }
            };

            Ok(forge)
        } else if self.repo.is_none() {
            Err(Error::InvalidArgs(
                "--repo is required (or set RELEASAURUS_REPO)".into(),
            ))
        } else {
            Err(Error::InvalidArgs(
                "could not infer --forge from repo URL; \
                 pass --forge explicitly (or set RELEASAURUS_FORGE)."
                    .into(),
            ))
        }
    }

    async fn resolve_hybrid_forge(
        &self,
        forge: Arc<dyn Forge>,
        local_path: &Path,
        repo: &RepoUrl,
        token_vars: Vec<TokenVar>,
        signer: Option<Box<dyn Signer>>,
    ) -> Result<Box<dyn Forge>> {
        let token =
            resolve_token(self.token.clone(), repo.token.as_ref(), token_vars)?;

        let mut local_repo = LocalRepo::new(
            local_path,
            Some(Remote {
                forge,
                token,
                url: repo.clone(),
            }),
        )
        .await?;

        if let Some(signer) = signer {
            local_repo.set_signer(signer);
        }

        Ok(Box::new(local_repo))
    }
}

/// Infer the forge type from a cloud-hosted repository URL. Returns
/// `None` for self-hosted instances or unparseable URLs — those require
/// `--forge` to be passed explicitly.
fn infer_forge_from_url(url: &str) -> Option<ForgeType> {
    let host = Url::parse(url).ok()?.host()?.to_string().to_lowercase();
    match host.as_str() {
        "github.com" => Some(ForgeType::Github),
        "gitlab.com" => Some(ForgeType::Gitlab),
        "gitea.com" => Some(ForgeType::Gitea),
        "codeberg.org" => Some(ForgeType::Forgejo),
        "dev.azure.com" => Some(ForgeType::AzureDevops),
        _ => None,
    }
}

fn git_url_to_repo_url(url: &str) -> Result<RepoUrl> {
    let git_url = Url::parse(url).map_err(|e| {
        Error::InvalidArgs(format!(
            "failed to parse repo url as git url: {}",
            e
        ))
    })?;

    let scheme = match git_url.scheme() {
        "https" => Ok(Scheme::Https),
        "http" => Ok(Scheme::Http),
        _ => Err(Error::InvalidArgs(
            "only https and http schemes are supported for repo urls".into(),
        )),
    }?;

    let host = git_url
        .host()
        .ok_or(Error::InvalidArgs(
            "failed to parse host from repo url".into(),
        ))?
        .to_string();

    let path = git_url.path();
    let path = path.strip_suffix(".git").unwrap_or(path).to_string();
    let path_buf = Path::new(&path);

    let name = path_buf
        .file_name()
        .ok_or(Error::InvalidArgs(
            "failed to parse repo name from repo url".into(),
        ))?
        .to_string_lossy()
        .to_string();

    let owner = path_buf.parent().ok_or(Error::InvalidArgs(
        "failed to parse owner from repo url".into(),
    ))?;
    let owner = owner
        .strip_prefix("/")
        .unwrap_or(owner)
        .to_string_lossy()
        .to_string();

    if owner.is_empty() {
        return Err(Error::InvalidArgs(
            "failed to parse owner from repo url".into(),
        ));
    }

    let port = git_url.port();

    // `Url` keeps the password percent-encoded
    let token = git_url
        .password()
        .map(|password| percent_decode_str(password).decode_utf8())
        .transpose()
        .map_err(|_| {
            Error::InvalidArgs("token in repo url is not valid utf-8".into())
        })?
        .map(|token| SecretString::from(token.into_owned()));

    Ok(RepoUrl {
        host,
        owner,
        name,
        path,
        port,
        scheme,
        token,
    })
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
pub enum ForgeType {
    /// Targets Github as the remote forge
    Github,
    /// Targets Gitlab as the remote forge
    Gitlab,
    /// Targets Gitea as the remote forge
    Gitea,
    /// Targets Forgejo as the remote forge
    Forgejo,
    /// Targets Azure DevOps as the remote forge (EXPERIMENTAL —
    /// release step only pushes the git tag; Azure DevOps has no
    /// native release object)
    AzureDevops,
    /// Targets a local repo for testing / debugging
    Local,
}

#[derive(Debug, Clone)]
pub struct PackagePathOverride {
    pub package_name: String,
    pub path: String,
    pub value: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CliPackageOverrides {
    pub tag_prefix: Option<String>,
    #[serde(rename = "versioning.version_type")]
    pub version_type: Option<VersionType>,
    #[serde(rename = "versioning.prerelease.suffix")]
    pub prerelease_suffix: Option<String>,
    #[serde(rename = "versioning.prerelease.strategy")]
    pub prerelease_strategy: Option<PrereleaseStrategy>,
}

impl Merge for CliPackageOverrides {
    fn merge(self, fallback: Self) -> Self {
        Self {
            tag_prefix: self.tag_prefix.or(fallback.tag_prefix),
            version_type: self.version_type.or(fallback.version_type),
            prerelease_suffix: self
                .prerelease_suffix
                .or(fallback.prerelease_suffix),
            prerelease_strategy: self
                .prerelease_strategy
                .or(fallback.prerelease_strategy),
        }
    }
}

impl From<CliPackageOverrides> for PackageOverrides {
    fn from(value: CliPackageOverrides) -> Self {
        Self {
            prerelease_strategy: value.prerelease_strategy,
            prerelease_suffix: value.prerelease_suffix,
            tag_prefix: value.tag_prefix,
            version_type: value.version_type,
        }
    }
}

#[derive(Debug, Clone, Args)]
pub struct SharedCommandOverrides {
    /// Override package properties using dot notation
    /// Example: "--set-package my-pkg.versioning.prerelease.suffix=beta".
    /// To disable prerelease for a package:
    /// --set-package my-pkg.versioning.prerelease.suffix=""
    #[arg(
        long = "set-package",
        value_parser = parse_package_override,
        value_name = "KEY=VALUE"
    )]
    package_overrides: Vec<PackagePathOverride>,

    /// Global override for tag_prefix. Overrides package config. Can
    /// be overridden via explicit "--set-package" override
    #[arg(long)]
    tag_prefix: Option<String>,

    /// Global override for version_type. Overrides package config. Can
    /// be overridden via explicit "--set-package" override
    #[arg(long, value_parser = VersionType::from_str)]
    version_type: Option<VersionType>,

    /// Global override for prerelease suffix. Overrides package config. Can
    /// be overridden via explicit "--set-package" override. To disable
    /// prerelease for all packages use --prerelease-suffix="". To disable
    /// prerelease for a specific package use
    /// --set-package my-pkg.versioning.prerelease.suffix=""
    #[arg(long)]
    prerelease_suffix: Option<String>,

    /// Global override for prerelease strategy. Overrides package config. Can
    /// be overridden via explicit "--set-package" override
    #[arg(long, value_parser = parse_prerelease_strategy)]
    prerelease_strategy: Option<PrereleaseStrategy>,
}

#[derive(Debug, Clone, Default, Args)]
pub struct CliCommitModifiers {
    /// Commit sha (or prefix) to skip when calculating next version and
    /// generating changelog. Matches any commit whose SHA starts with the
    /// provided value. Can be provided more than once to skip multiple commits
    #[arg(
        long = "skip-sha",
        value_parser = validate_sha,
        value_name = "SKIP_SHA"
    )]
    pub skip_shas: Vec<String>,

    /// Rewords a commit message when generating changelog. Must be in the
    /// form "sha=message". The SHA can be a prefix - matches any commit whose
    /// SHA starts with the provided value. Can be provided more than once to
    /// reword multiple commits
    /// Example: --reword "abc123de=fix: a new message\n\nMore content"
    #[arg(long, value_parser = parse_reworded_commit, value_name = "KEY=VALUE")]
    pub reword: Vec<RewordedCommit>,
}

impl From<CommitModifiers> for CliCommitModifiers {
    fn from(value: CommitModifiers) -> Self {
        Self {
            reword: value.reword,
            skip_shas: value.skip_shas,
        }
    }
}

impl From<CliCommitModifiers> for CommitModifiers {
    fn from(value: CliCommitModifiers) -> Self {
        Self {
            reword: value.reword,
            skip_shas: value.skip_shas,
        }
    }
}

fn parse_prerelease_strategy(s: &str) -> Result<PrereleaseStrategy> {
    s.parse::<PrereleaseStrategy>().map_err(|_| {
        Error::invalid_config(format!(
            "Invalid prerelease strategy: '{}'. \
             Valid values: versioned, static",
            s
        ))
    })
}

fn parse_package_override(s: &str) -> Result<PackagePathOverride> {
    let parts: Vec<&str> = s.splitn(2, '=').collect();
    if parts.len() != 2 {
        return Err(Error::invalid_config(format!(
            "Invalid format: '{}'. Expected package_name.path=value",
            s
        )));
    }

    let key = parts[0];
    let value = parts[1];
    let key_parts: Vec<&str> = key.split('.').collect();

    if key_parts.len() < 2 {
        return Err(Error::invalid_config(format!(
            "Invalid key: '{}'. Expected package_name.path",
            key
        )));
    }

    Ok(PackagePathOverride {
        package_name: key_parts[0].to_string(),
        // Support nested like "versioning.prerelease.suffix"
        path: key_parts[1..].join("."),
        value: value.to_string(),
    })
}

fn parse_reworded_commit(s: &str) -> Result<RewordedCommit> {
    let parts: Vec<&str> = s.splitn(2, '=').collect();
    if parts.len() != 2 {
        return Err(Error::invalid_config(format!(
            "Invalid --reword format: '{}'. Expected \
             'commit_sha=new_message'. Example: \
             --reword 'abc123de=fix: corrected message'",
            s
        )));
    }

    let sha = parts[0];
    let message = parts[1];

    // Validate the commit SHA format and get the trimmed version
    let validated_sha = validate_sha(sha)?;

    Ok(RewordedCommit {
        sha: validated_sha,
        message: message.into(),
    })
}

#[derive(Subcommand, Debug, Clone)]
pub enum GetCommand {
    /// Outputs the projected next release in json
    NextRelease {
        /// Output projected-release json directly to file
        #[arg(short, long)]
        out_file: Option<String>,

        /// Optionally restrict output to just 1 specific package
        #[arg(short, long)]
        package: Option<String>,

        #[command(flatten)]
        commit_modifiers: CliCommitModifiers,

        #[command(flatten)]
        overrides: SharedCommandOverrides,
    },

    /// Outputs most recent releases
    CurrentRelease {
        /// Output release json data directly to file
        #[arg(short, long)]
        out_file: Option<String>,

        /// Optionally restrict output to just 1 specific package
        #[arg(short, long)]
        package: Option<String>,
    },

    /// Outputs the release data associated with a given tag
    Release {
        /// Output release json data directly to file
        #[arg(short, long)]
        out_file: Option<String>,

        /// Gets release notes associated with specific tag
        #[arg(long, required = true)]
        tag: String,
    },

    /// Ingests json file generated from "get next-release" and converts
    /// from release json to notes json using configured tera template.
    /// Outputs a  json array of package name and associated notes. This
    /// enables the ability to generate json for next release, perform custom
    /// transformations (like replacing author names with slack userIDs), then
    /// recompile into markdown notes.
    #[command(visible_alias = "notes")]
    RecompiledNotes {
        /// The json file generated by "get next-release" to ingest
        #[arg(long)]
        file: String,

        /// Output notes json directly to file
        #[arg(short, long)]
        out_file: Option<String>,
    },
}

/// Release operation subcommands.
#[derive(Subcommand, Debug)]
pub enum Command {
    /// Analyze commits and create a release pull request
    ReleasePR {
        #[command(flatten)]
        commit_modifiers: CliCommitModifiers,

        #[command(flatten)]
        overrides: SharedCommandOverrides,

        /// Targets a specific package in config for release PR generation
        #[arg(short, long)]
        package: Option<String>,

        /// Execute in dry-run mode
        #[arg(long, default_value_t = false)]
        dry_run: bool,
    },

    /// Create a git tag and publish release after PR merge
    Release {
        /// Targets a specific package in config for release generation
        #[arg(short, long)]
        package: Option<String>,

        /// Execute in dry-run mode
        #[arg(long, default_value_t = false)]
        dry_run: bool,
    },

    /// Outputs info about projected and previous releases
    #[command(visible_alias = "show")]
    Get {
        #[command(subcommand)]
        command: GetCommand,
    },

    /// Performs patch version update in manifest version files to start next
    /// release. This does not create any PRs or perform any tagging. It updates
    /// the version files and commits the changes to the targeted base branch
    /// as a "chore" commit
    StartNext {
        #[command(flatten)]
        overrides: SharedCommandOverrides,

        /// Optional comma separated list of package names to target
        #[arg(long, value_delimiter(','))]
        packages: Option<Vec<String>>,

        /// Execute in dry-run mode
        #[arg(long, default_value_t = false)]
        dry_run: bool,
    },

    /// Releases directly to the base branch with no PR: commit analysis,
    /// version bump, tagging, and releasing all happen in a single pass
    ReleaseDirect {
        #[command(flatten)]
        commit_modifiers: CliCommitModifiers,

        #[command(flatten)]
        overrides: SharedCommandOverrides,

        /// Targets a specific package in config for the direct release
        #[arg(short, long)]
        package: Option<String>,

        /// Skip the confirmation prompt. Required when stdin is not a
        /// terminal, such as in CI
        #[arg(long, default_value_t = false)]
        auto_approve: bool,

        /// Execute in dry-run mode
        #[arg(long, default_value_t = false)]
        dry_run: bool,
    },
}

impl Cli {
    pub fn get_commit_modifiers(&self) -> CliCommitModifiers {
        match &self.command {
            Command::ReleasePR {
                commit_modifiers, ..
            } => commit_modifiers.to_owned(),
            Command::Get {
                command:
                    GetCommand::NextRelease {
                        commit_modifiers, ..
                    },
            } => commit_modifiers.to_owned(),
            Command::ReleaseDirect {
                commit_modifiers, ..
            } => commit_modifiers.to_owned(),
            Command::Get { .. } => CliCommitModifiers::default(),
            Command::StartNext { .. } => CliCommitModifiers::default(),
            Command::Release { .. } => CliCommitModifiers::default(),
        }
    }

    /// Gathers the list of provided path override options, like
    /// `--set-package my-pkg.versioning.prerelease.suffix=beta`, and
    /// collects them into a single struct of all allowed overrides
    /// properties for each package name. Returns a `HashMap` keyed by
    /// package name, each value a [`CliPackageOverrides`] merged from
    /// every flag naming that package.
    pub fn get_package_overrides(
        &self,
    ) -> Result<HashMap<String, CliPackageOverrides>> {
        let mut map: HashMap<String, CliPackageOverrides> = HashMap::new();

        let mut map_overrides =
            |overrides: &SharedCommandOverrides| -> Result<()> {
                for path_override in overrides.package_overrides.clone() {
                    let value = serde_json::json!({
                      path_override.path.clone(): path_override.value
                    });

                    let mut overrides: CliPackageOverrides =
                        serde_json::from_value(value).map_err(|err| {
                            Error::invalid_config(format!(
                                "Invalid --set-package override \
                                 '{}.{}': {}",
                                path_override.package_name,
                                path_override.path,
                                err
                            ))
                        })?;

                    // The newer flag wins when a path is repeated.
                    if let Some(existing) =
                        map.remove(&path_override.package_name)
                    {
                        overrides = overrides.merge(existing);
                    }

                    map.insert(path_override.package_name.clone(), overrides);
                }

                Ok(())
            };

        match &self.command {
            Command::ReleasePR { overrides, .. } => {
                map_overrides(overrides)?;
            }
            Command::StartNext { overrides, .. } => {
                map_overrides(overrides)?;
            }
            Command::Get {
                command: GetCommand::NextRelease { overrides, .. },
            } => {
                map_overrides(overrides)?;
            }
            Command::ReleaseDirect { overrides, .. } => {
                map_overrides(overrides)?;
            }
            Command::Get { .. } => {}
            Command::Release { .. } => {}
        };

        Ok(map)
    }

    pub fn get_global_overrides(&self) -> GlobalOverrides {
        let mut global_overrides = GlobalOverrides {
            base_branch: self.base_branch.clone(),
            ..GlobalOverrides::default()
        };

        let cmd_overrides = match &self.command {
            Command::ReleasePR { overrides, .. } => Some(overrides),
            Command::StartNext { overrides, .. } => Some(overrides),
            Command::Get {
                command: GetCommand::NextRelease { overrides, .. },
            } => Some(overrides),
            Command::ReleaseDirect { overrides, .. } => Some(overrides),
            Command::Get { .. } => None,
            Command::Release { .. } => None,
        };

        if let Some(overrides) = cmd_overrides {
            global_overrides.tag_prefix = overrides.tag_prefix.clone();
            global_overrides.version_type = overrides.version_type.clone();
            global_overrides.prerelease_suffix =
                overrides.prerelease_suffix.clone();
            global_overrides.prerelease_strategy =
                overrides.prerelease_strategy;
        }

        global_overrides
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use getrandom::{SysRng, rand_core::UnwrapErr};
    use releasaurus_core::{
        config::repository::GitUserConfig,
        forge::{
            request::{
                ResolvedCreateCommitRequest, ResolvedFileChange,
                ResolvedFileChangeAction,
            },
            signing::SshSigner,
        },
        resolver,
    };
    use secrecy::ExposeSecret;
    use ssh_key::{Algorithm, LineEnding, PrivateKey};
    use tempfile::TempDir;

    #[tokio::test]
    async fn forge_args_errors_if_missing_forge_type_and_url_unrecognized() {
        // Self-hosted URLs can't be auto-detected; --forge must be explicit.
        let repo = "https://git.self-hosted.example/owner/repo";

        let token = SecretString::from("token");

        let forge_args = ForgeArgs {
            forge: None,
            repo: Some(repo.to_string()),
            token: Some(token),
            local_path: None,
            signing_key_file: None,
        };

        let result = forge_args.forge(None).await;

        match result {
            Ok(_) => {
                unreachable!("missing forge type should have resulted in error")
            }
            Err(err) => {
                assert!(matches!(err, Error::InvalidArgs(_)))
            }
        }
    }

    #[tokio::test]
    async fn hybrid_forge_signs_commits() {
        let dir = TempDir::new().unwrap();
        let git_repo = git2::Repository::init(dir.path()).unwrap();
        let sig = git2::Signature::now("Test", "test@example.com").unwrap();
        let tree = git_repo.index().unwrap().write_tree().unwrap();
        let tree = git_repo.find_tree(tree).unwrap();
        git_repo
            .commit(Some("HEAD"), &sig, &sig, "initial commit", &tree, &[])
            .unwrap();
        let branch = git_repo.head().unwrap().shorthand().unwrap().to_string();

        // Pushes go to a path that doesn't exist. They fail, but the commit
        // is kept.
        let repo = git_url_to_repo_url("https://host/owner/repo").unwrap();
        let missing = dir.path().join("missing");
        git_repo
            .config()
            .unwrap()
            .set_str(
                &format!("url.{}.insteadOf", missing.display()),
                &repo.to_string(),
            )
            .unwrap();

        let key =
            PrivateKey::random(&mut UnwrapErr(SysRng), Algorithm::Ed25519)
                .unwrap();
        let pem = key.to_openssh(LineEnding::LF).unwrap();
        let signer = SshSigner::new(&pem.as_str().into(), None).unwrap();
        let forge_args = ForgeArgs {
            forge: None,
            repo: None,
            token: Some(SecretString::from("token")),
            local_path: None,
            signing_key_file: None,
        };
        let api = LocalRepo::new(dir.path(), None).await.unwrap();

        let mut forge = forge_args
            .resolve_hybrid_forge(
                Arc::new(api),
                dir.path(),
                &repo,
                vec![],
                Some(Box::new(signer)),
            )
            .await
            .unwrap();
        forge.set_git_user(Some(GitUserConfig {
            name: "Test".into(),
            email: "test@example.com".into(),
        }));
        forge
            .create_commit(ResolvedCreateCommitRequest {
                target_branch: branch,
                message: "chore: release".into(),
                file_changes: vec![ResolvedFileChange {
                    repo_path: "CHANGELOG.md".into(),
                    full_content: "content".into(),
                    action: ResolvedFileChangeAction::Update,
                }],
            })
            .await
            .unwrap_err();

        let head = git_repo.head().unwrap().target().unwrap();
        let (signature, content) =
            git_repo.extract_signature(&head, None).unwrap();
        key.public_key()
            .verify(
                "git",
                &content,
                &signature.as_str().unwrap().parse().unwrap(),
            )
            .unwrap();
    }

    /// The accepted `--set-package` paths exist only as serde `rename`
    /// attributes on [`CliPackageOverrides`], so they must mirror the
    /// TOML layout they override: `tag_prefix` is a direct package key,
    /// prerelease options live under the package's `versioning` table.
    #[test]
    fn get_package_overrides_accepts_documented_paths() {
        let cli = Cli::try_parse_from([
            "releasaurus",
            "release-pr",
            "--set-package",
            "frontend.tag_prefix=fe-v",
            "--set-package",
            "frontend.versioning.version_type=year.month.day",
            "--set-package",
            "frontend.versioning.prerelease.suffix=beta",
            "--set-package",
            "frontend.versioning.prerelease.strategy=versioned",
        ])
        .expect("documented override paths should parse");

        let overrides = cli
            .get_package_overrides()
            .expect("documented override paths should deserialize");

        let frontend = overrides
            .get("frontend")
            .expect("overrides should be keyed by package name");

        assert_eq!(frontend.tag_prefix.as_deref(), Some("fe-v"));
        assert_eq!(frontend.version_type, Some(VersionType::SemanticDate));
        assert_eq!(frontend.prerelease_suffix.as_deref(), Some("beta"));
        assert_eq!(
            frontend.prerelease_strategy,
            Some(PrereleaseStrategy::Versioned)
        );
    }

    #[test]
    fn get_package_overrides_keys_each_package_separately() {
        let cli = Cli::try_parse_from([
            "releasaurus",
            "release-pr",
            "--set-package",
            "frontend.versioning.prerelease.suffix=beta",
            "--set-package",
            "backend.tag_prefix=api-v",
        ])
        .expect("per-package overrides should parse");

        let overrides = cli.get_package_overrides().unwrap();

        assert_eq!(overrides.len(), 2);
        assert_eq!(
            overrides["frontend"].prerelease_suffix.as_deref(),
            Some("beta")
        );
        assert!(overrides["frontend"].tag_prefix.is_none());
        assert_eq!(overrides["backend"].tag_prefix.as_deref(), Some("api-v"));
    }

    #[test]
    fn get_package_overrides_last_value_wins_for_a_repeated_path() {
        let cli = Cli::try_parse_from([
            "releasaurus",
            "release-pr",
            "--set-package",
            "frontend.tag_prefix=fe-v",
            "--set-package",
            "frontend.versioning.prerelease.suffix=alpha",
            "--set-package",
            "frontend.versioning.prerelease.suffix=beta",
        ])
        .expect("repeated override paths should parse");

        let overrides = cli.get_package_overrides().unwrap();

        assert_eq!(
            overrides["frontend"].prerelease_suffix.as_deref(),
            Some("beta")
        );
        assert_eq!(
            overrides["frontend"].tag_prefix.as_deref(),
            Some("fe-v"),
            "repeating one path must not drop the others"
        );
    }

    /// An empty suffix disables prerelease for a single package, so it
    /// must survive as `Some("")` rather than being dropped.
    #[test]
    fn get_package_overrides_preserves_empty_suffix() {
        let cli = Cli::try_parse_from([
            "releasaurus",
            "release-pr",
            "--set-package",
            "frontend.versioning.prerelease.suffix=",
        ])
        .expect("empty suffix should parse");

        let overrides = cli.get_package_overrides().unwrap();

        assert_eq!(
            overrides["frontend"].prerelease_suffix.as_deref(),
            Some("")
        );
    }

    /// The pre-`versioning` path is no longer accepted; it must fail as a
    /// config error rather than being silently ignored.
    #[test]
    fn get_package_overrides_rejects_unknown_path() {
        let cli = Cli::try_parse_from([
            "releasaurus",
            "release-pr",
            "--set-package",
            "frontend.prerelease.suffix=beta",
        ])
        .expect("clap accepts any dot path; validation happens later");

        let result = cli.get_package_overrides();

        match result {
            Ok(_) => unreachable!("stale override path should have errored"),
            Err(err) => {
                assert!(matches!(err, Error::InvalidConfig(_)))
            }
        }
    }

    #[test]
    fn version_type_flag_accepts_strftime_and_rejects_unknown() {
        let cli = Cli::try_parse_from([
            "releasaurus",
            "release-pr",
            "--version-type",
            "%Y.%m.%d",
        ])
        .expect("strftime version type should parse");
        assert_eq!(
            cli.get_global_overrides().version_type,
            Some(VersionType::Strftime("%Y.%m.%d".into()))
        );

        let cli = Cli::try_parse_from([
            "releasaurus",
            "release-pr",
            "--set-package",
            "frontend.versioning.version_type=%Y.%m",
        ])
        .expect("strftime package override should parse");
        let overrides = cli.get_package_overrides().unwrap();
        assert_eq!(
            overrides["frontend"].version_type,
            Some(VersionType::Strftime("%Y.%m".into()))
        );

        for bad in ["year.month.dya", "%Q", "%Y %m"] {
            assert!(
                Cli::try_parse_from([
                    "releasaurus",
                    "release-pr",
                    "--version-type",
                    bad,
                ])
                .is_err(),
                "{bad:?} should be rejected"
            );
        }
    }

    #[test]
    fn parse_package_override_splits_package_from_nested_path() {
        let parsed = parse_package_override(
            "frontend.versioning.prerelease.suffix=beta",
        )
        .unwrap();

        assert_eq!(parsed.package_name, "frontend");
        assert_eq!(parsed.path, "versioning.prerelease.suffix");
        assert_eq!(parsed.value, "beta");
    }

    /// Values may contain `=`, so only the first one separates key from
    /// value.
    #[test]
    fn parse_package_override_splits_on_first_equals_only() {
        let parsed = parse_package_override("frontend.tag_prefix=v=1").unwrap();

        assert_eq!(parsed.path, "tag_prefix");
        assert_eq!(parsed.value, "v=1");
    }

    #[test]
    fn parse_package_override_rejects_missing_equals() {
        let result = parse_package_override("frontend.tag_prefix");

        match result {
            Ok(_) => unreachable!("missing '=' should have errored"),
            Err(err) => {
                assert!(matches!(err, Error::InvalidConfig(_)))
            }
        }
    }

    #[test]
    fn parse_package_override_rejects_missing_package_name() {
        let result = parse_package_override("tag_prefix=v");

        match result {
            Ok(_) => unreachable!("missing package name should have errored"),
            Err(err) => {
                assert!(matches!(err, Error::InvalidConfig(_)))
            }
        }
    }

    #[test]
    fn infer_forge_recognizes_cloud_hosts() {
        assert_eq!(
            infer_forge_from_url("https://github.com/o/r"),
            Some(ForgeType::Github),
        );
        assert_eq!(
            infer_forge_from_url("https://gitlab.com/o/r"),
            Some(ForgeType::Gitlab),
        );
        assert_eq!(
            infer_forge_from_url("https://gitea.com/o/r"),
            Some(ForgeType::Gitea),
        );
        assert_eq!(
            infer_forge_from_url("https://codeberg.org/o/r"),
            Some(ForgeType::Forgejo),
        );
        assert_eq!(
            infer_forge_from_url("https://dev.azure.com/org/proj/_git/r"),
            Some(ForgeType::AzureDevops),
        );
    }

    #[test]
    fn git_url_to_repo_url_parses_gitlab_subgroup() {
        let repo =
            git_url_to_repo_url("https://gitlab.com/group/subgroup/project")
                .unwrap();

        assert_eq!(repo.host, "gitlab.com");
        assert_eq!(repo.owner, "group/subgroup");
        assert_eq!(repo.name, "project");
        assert_eq!(repo.path, "/group/subgroup/project");
    }

    #[test]
    fn git_url_to_repo_url_parses_deeply_nested_gitlab_groups() {
        let repo = git_url_to_repo_url("https://gitlab.com/a/b/c/project.git")
            .unwrap();

        assert_eq!(repo.owner, "a/b/c");
        assert_eq!(repo.name, "project");
        assert_eq!(repo.path, "/a/b/c/project");
    }

    #[test]
    fn git_url_to_repo_url_parses_two_segment_path() {
        let repo =
            git_url_to_repo_url("https://github.com/owner/repo").unwrap();

        assert_eq!(repo.host, "github.com");
        assert_eq!(repo.owner, "owner");
        assert_eq!(repo.name, "repo");
        assert_eq!(repo.path, "/owner/repo");
        assert!(matches!(repo.scheme, Scheme::Https));
        assert_eq!(repo.port, None);
        assert!(repo.token.is_none());
    }

    #[test]
    fn git_url_to_repo_url_strips_dot_git_suffix() {
        let repo =
            git_url_to_repo_url("https://github.com/owner/repo.git").unwrap();

        assert_eq!(repo.owner, "owner");
        assert_eq!(repo.name, "repo");
        assert_eq!(repo.path, "/owner/repo");
    }

    #[test]
    fn git_url_to_repo_url_preserves_dot_git_inside_name() {
        let repo =
            git_url_to_repo_url("https://github.com/owner/foo.github.io")
                .unwrap();

        assert_eq!(repo.name, "foo.github.io");
        assert_eq!(repo.path, "/owner/foo.github.io");
    }

    #[test]
    fn git_url_to_repo_url_parses_subgroup_with_port_and_http() {
        let repo = git_url_to_repo_url(
            "http://gitlab.internal:8443/group/sub/project",
        )
        .unwrap();

        assert!(matches!(repo.scheme, Scheme::Http));
        assert_eq!(repo.host, "gitlab.internal");
        assert_eq!(repo.port, Some(8443));
        assert_eq!(repo.owner, "group/sub");
        assert_eq!(repo.name, "project");
        assert_eq!(repo.path, "/group/sub/project");
    }

    #[test]
    fn git_url_to_repo_url_extracts_embedded_token() {
        let cases = [
            // plain: used as is
            ("glpat-abc_123.x", "glpat-abc_123.x"),
            // reserved characters: kept as typed
            ("abc==", "abc=="),
            ("abc;1+2", "abc;1+2"),
            // percent-encoded: decoded
            ("abc%3D%3D", "abc=="),
            ("p%40ss", "p@ss"),
        ];

        for (embedded, expected) in cases {
            let repo = git_url_to_repo_url(&format!(
                "https://user:{embedded}@git.example.com/owner/repo"
            ))
            .unwrap();

            assert_eq!(repo.token.unwrap().expose_secret(), expected);
            assert_eq!(repo.host, "git.example.com");
        }
    }

    #[test]
    fn git_url_to_repo_url_rejects_token_with_invalid_utf8() {
        let result =
            git_url_to_repo_url("https://user:%FF@git.example.com/owner/repo");

        assert!(matches!(result, Err(Error::InvalidArgs(_))));
    }

    #[test]
    fn git_url_to_repo_url_rejects_single_segment_path() {
        let result = git_url_to_repo_url("https://github.com/repo");

        match result {
            Ok(_) => unreachable!("single segment path should have errored"),
            Err(err) => {
                assert!(matches!(err, Error::InvalidArgs(_)))
            }
        }
    }

    #[test]
    fn infer_forge_returns_none_for_self_hosted() {
        assert_eq!(infer_forge_from_url("https://git.example.com/o/r"), None,);
        assert_eq!(
            infer_forge_from_url("https://gitlab.self-hosted.io/o/r"),
            None,
        );
    }

    #[tokio::test]
    async fn forge_args_errors_if_missing_repo() {
        let token = SecretString::from("github_token");

        let forge_args = ForgeArgs {
            forge: Some(ForgeType::Github),
            repo: None,
            token: Some(token),
            local_path: None,
            signing_key_file: None,
        };

        let result = forge_args.forge(None).await;

        match result {
            Ok(_) => {
                unreachable!("missing repo should have resulted in error")
            }
            Err(err) => {
                assert!(matches!(err, Error::InvalidArgs(_)))
            }
        }
    }

    #[tokio::test]
    async fn forge_args_local_forge_accepts_local_path_as_repo() {
        use std::process::Command;
        use tempfile::TempDir;

        let dir = TempDir::new().unwrap();
        let path = dir.path();

        // Initialise a bare-minimum git repo so LocalRepo::new succeeds
        Command::new("git")
            .args(["init"])
            .current_dir(path)
            .output()
            .unwrap();
        Command::new("git")
            .args(["config", "commit.gpgsign", "false"])
            .current_dir(path)
            .output()
            .unwrap();
        Command::new("git")
            .args(["config", "user.email", "test@test.com"])
            .current_dir(path)
            .output()
            .unwrap();
        Command::new("git")
            .args(["config", "user.name", "Test"])
            .current_dir(path)
            .output()
            .unwrap();
        std::fs::write(path.join("README"), "init").unwrap();
        Command::new("git")
            .args(["add", "."])
            .current_dir(path)
            .output()
            .unwrap();
        Command::new("git")
            .args(["commit", "-m", "initial"])
            .current_dir(path)
            .output()
            .unwrap();

        let forge_args = ForgeArgs {
            forge: Some(ForgeType::Local),
            repo: Some(path.to_string_lossy().to_string()),
            token: None,
            local_path: None,
            signing_key_file: None,
        };

        forge_args.forge(None).await.unwrap();
    }

    #[test]
    fn validate_sha_accepts_valid_short_sha() {
        validate_sha("abc123d").unwrap();
    }

    #[test]
    fn validate_sha_accepts_valid_full_sha() {
        validate_sha("abc123def456789012345678901234567890abcd").unwrap();
    }

    #[test]
    fn validate_sha_rejects_too_short() {
        let result = validate_sha("abc123");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            resolver::Error::InvalidConfig(_)
        ));
    }

    #[test]
    fn validate_sha_rejects_too_long() {
        let result = validate_sha("abc123def456789012345678901234567890abcdef");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            resolver::Error::InvalidConfig(_)
        ));
    }

    #[test]
    fn validate_sha_rejects_non_hex_characters() {
        let result = validate_sha("abc123g");
        assert!(result.is_err());
        assert!(matches!(
            result.unwrap_err(),
            resolver::Error::InvalidConfig(_)
        ));
    }

    #[test]
    fn validate_sha_accepts_uppercase_hex() {
        validate_sha("ABC123D").unwrap();
    }

    #[test]
    fn validate_sha_trims_whitespace() {
        validate_sha("  abc123d  ").unwrap();
    }

    #[test]
    fn parse_reworded_commit_succeeds_with_valid_sha() {
        let reworded =
            parse_reworded_commit("abc123d=fix: new message").unwrap();
        assert_eq!(reworded.sha, "abc123d");
        assert_eq!(reworded.message, "fix: new message");
    }

    #[test]
    fn parse_reworded_commit_fails_with_invalid_sha() {
        let result = parse_reworded_commit("abc=fix: new message");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), Error::Resolver(_)));
    }

    #[test]
    fn parse_reworded_commit_fails_with_missing_equals() {
        let result = parse_reworded_commit("abc123dfix: new message");
        assert!(result.is_err());
        assert!(matches!(result.unwrap_err(), Error::InvalidConfig(_)));
    }

    #[test]
    fn parse_reworded_commit_handles_multiline_message() {
        let reworded =
            parse_reworded_commit("abc123d=fix: new message\n\nMore content")
                .unwrap();
        assert_eq!(reworded.message, "fix: new message\n\nMore content");
    }

    #[test]
    fn parse_reworded_commit_trims_sha_whitespace() {
        let reworded =
            parse_reworded_commit("  abc123d  =fix: new message").unwrap();
        assert_eq!(reworded.sha, "abc123d");
    }
}
