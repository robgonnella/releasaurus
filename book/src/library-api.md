# Library API

The `releasaurus-core` crate exposes the full release pipeline as a
public Rust API — use it to embed release automation in your own tooling
instead of shelling out to the CLI. (For CI/CD and simple automation, the
CLI is the better choice.)

## Adding the Dependency

```toml
[dependencies]
releasaurus-core = "x.x.x"
tokio = { version = "1", features = ["full"] }  # async-first, built on Tokio
```

## Using a Single Crate

`releasaurus-core` re-exports the crates below, each as a module named after
the part following `releasaurus-`. If you only need one part, depend on that
crate directly:

| Crate                      | What it does                            |
| -------------------------- | --------------------------------------- |
| `releasaurus-config`       | `releasaurus.toml` types and overrides  |
| `releasaurus-types`        | Tags, commits, and file changes         |
| `releasaurus-analyzer`     | Next version and notes from commits     |
| `releasaurus-updater`      | Versions in manifest and lock files     |
| `releasaurus-forge`        | GitHub, GitLab, and other forge clients |
| `releasaurus-resolver`     | Merges config, overrides, and defaults  |
| `releasaurus-orchestrator` | Runs the release pipeline               |

The analyzer and updater don't depend on the forge clients, so they build
without them. All crates share one version; use the same version for each
one you depend on.

## Architecture

```text
Orchestrator            (pipeline entry point)
  └─ ResolvedConfig     (merged settings)
       └─ ResolvedPackageHash (resolved package configs)
  └─ ForgeManager       (caching + dry-run wrapper)
       └─ Forge         (GitHub / GitLab / Gitea / Local)
```

All operations go through `Orchestrator`, which needs two pieces:

1. A **`ForgeManager`** wrapping a concrete `Forge`.
2. A **`ResolvedConfig`** — built by `Resolver::builder()` from the
   loaded TOML plus any runtime overrides, then produced by
   `Resolver::resolve()`. It carries the base branch, the PR-splitting
   flag, and a `ResolvedPackageHash` of the resolved packages.

See the [crate-level quick start on docs.rs][docs-rs] for the full builder
chain with per-step comments.

Internally each call drives packages through typed stages —
`ResolvedPackage → PreparedPackage → AnalyzedPackage → ReleasablePackage
→ ReleasePRPackage`.

## Constructing a RepoUrl

Forge constructors (`Github::new`, `Gitlab::new`, `Gitea::new`) take a
`RepoUrl` defined by this project rather than a third-party URL type, so
your dependency tree stays stable. Build it from your parsed URL's
components:

```rust,no_run
use releasaurus_core::forge::config::{RepoUrl, Scheme};

let url = RepoUrl {
    scheme: Scheme::Https,
    host: "github.com".into(),
    owner: "my-org".into(),
    name: "my-repo".into(),
    // Full project path — nested GitLab groups may be "group/subgroup/repo"
    path: "my-org/my-repo".into(),
    port: None,
    token: None,
};
```

Set `token` only when the credential is embedded in the URL
(`https://TOKEN@host/...`); otherwise leave it `None` and pass the token
as `Option<secrecy::SecretString>` to the forge constructor (add
[`secrecy`](https://docs.rs/secrecy) to construct one).

For Azure DevOps, build the `RepoUrl` with
`forge::azure_devops::url_parse::azure_git_url_to_repo_url` instead. Its
`owner` and `path` have a different form from the other forges.

## The Forge Trait

`Forge` is the extension point for platform support. The crate ships the
following implementations:

| Type                               | When to use                     |
| ---------------------------------- | ------------------------------- |
| `forge::github::Github`            | GitHub (cloud or Enterprise)    |
| `forge::gitlab::Gitlab`            | GitLab (cloud or self-hosted)   |
| `forge::gitea::Gitea`              | Gitea (cloud or self-hosted)    |
| `forge::forgejo::Forgejo`          | Forgejo, including Codeberg     |
| `forge::azure_devops::AzureDevops` | Azure DevOps (experimental)     |
| `forge::local::LocalRepo`          | Local git2 operations (testing) |

To target a custom platform, implement `Forge` from
`releasaurus_core::forge::traits` and pass it to
`ForgeManager::new(Box::new(my_forge), ...)`:

```rust,no_run
use async_trait::async_trait;
use releasaurus_core::{
    forge::{Result, request::GetFileContentRequest, traits::Forge},
};
use url::Url;
# use releasaurus_core::{
#     config::{repository::GitUserConfig, versioning::VersionType},
#     forge::request::{
#         Commit, CreatePrRequest, CreateReleaseRequest, GetPrRequest,
#         PrLabelsRequest, PullRequest, ReleaseByTagResponse,
#         ResolvedCreateCommitRequest, ResolvedCreateReleaseBranchRequest,
#         TagResponse, UpdatePrRequest,
#     },
#     types::{ForgeCommit, ForgeCommitPR, Tag},
# };

pub struct MyForge { /* ... */ }

#[async_trait]
impl Forge for MyForge {
    fn repo_name(&self) -> String { todo!() }
    fn release_link_base_url(&self) -> Url { todo!() }
    fn compare_link_base_url(&self) -> Url { todo!() }
    fn default_branch(&self) -> String { todo!() }

    // Optional: extra directories that may hold releasaurus.toml
    fn config_dirs(&self) -> &'static [&'static str] { &[".my-forge"] }

    async fn get_file_content(
        &self,
        req: GetFileContentRequest,
    ) -> Result<Option<String>> { todo!() }

    // ... remaining trait methods (see docs.rs for the full list)
    # fn set_commit_search_depth(&mut self, _: usize) { todo!() }
    # fn set_tag_search_depth(&mut self, _: usize) { todo!() }
    # fn set_git_user(&mut self, _: Option<GitUserConfig>) { todo!() }
    # async fn get_release_by_tag(&self, _: &str)
    #     -> Result<ReleaseByTagResponse> { todo!() }
    # async fn create_release_branch(
    #     &self,
    #     _: ResolvedCreateReleaseBranchRequest,
    # ) -> Result<Commit> { todo!() }
    # async fn create_commit(&self, _: ResolvedCreateCommitRequest)
    #     -> Result<Commit> { todo!() }
    # async fn tag_commit(&self, _: &str, _: &str)
    #     -> Result<()> { todo!() }
    # async fn get_tag(&self, _: &str)
    #     -> Result<Option<TagResponse>> { todo!() }
    # async fn get_latest_tags_for_prefix(
    #     &self,
    #     _: &str,
    #     _: &str,
    #     _: &VersionType,
    #     _: Option<String>,
    # ) -> Result<Vec<Tag>> { todo!() }
    # async fn get_commits(&self, _: Option<String>, _: Option<String>)
    #     -> Result<Vec<ForgeCommit>> { todo!() }
    # async fn get_merged_pull_request_for_commit(
    #     &self,
    #     _: &str,
    #     _: Option<String>,
    # ) -> Result<Option<ForgeCommitPR>> { todo!() }
    # async fn get_open_release_pr(&self, _: GetPrRequest)
    #     -> Result<Option<PullRequest>> { todo!() }
    # async fn get_merged_release_pr(&self, _: GetPrRequest)
    #     -> Result<Option<PullRequest>> { todo!() }
    # async fn create_pr(&self, _: CreatePrRequest)
    #     -> Result<PullRequest> { todo!() }
    # async fn update_pr(&self, _: UpdatePrRequest)
    #     -> Result<()> { todo!() }
    # async fn replace_pr_labels(&self, _: PrLabelsRequest)
    #     -> Result<()> { todo!() }
    # async fn create_release(&self, _: CreateReleaseRequest)
    #     -> Result<()> { todo!() }
}
```

`config_dirs` is optional. It names the directories searched for
`releasaurus.toml` after the repository root and `.config/`.

## Dry-Run & Testing

Pass `ForgeOptions { dry_run: true }` to `ForgeManager::new` to skip all
write operations (logged at `WARN`) while read operations proceed
normally.

For tests, `LocalRepo` without a remote reads files, commits, and tags from
a local git repository. It only logs writes, and it never finds a release
PR. To test those, mock a forge: enable the `test-support` feature of
`releasaurus-forge`, using the same version as `releasaurus-core`:

```toml
[dev-dependencies]
releasaurus-forge = { version = "x.x.x", features = ["test-support"] }
```

This adds `MockForge`, generated by
[`mockall`](https://docs.rs/mockall), to
`releasaurus_core::forge::traits`.

[docs-rs]: https://docs.rs/releasaurus-core
