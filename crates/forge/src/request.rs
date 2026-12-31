use releasaurus_types::FileChange;
use serde::{Deserialize, Serialize};

/// Forge-specific encoding of PR metadata: content to embed inside the div
/// and an optional extra HTML attribute on the div tag.
#[derive(Debug)]
pub struct PrMetadataBlock {
    /// Content to embed inside the metadata div (e.g. an HTML comment).
    /// Empty when the forge strips HTML comments.
    pub inline_content: String,
    /// Extra HTML attribute to add to the div tag (e.g. `data-meta="..."`).
    /// Empty for forges that preserve inline HTML.
    pub div_attribute: String,
}

impl PrMetadataBlock {
    /// Embeds `json` as an HTML comment inside the div.
    pub fn html_comment(json: &str) -> Self {
        Self {
            inline_content: format!("<!--{json}-->"),
            div_attribute: String::new(),
        }
    }
}

/// Release pull request information with PR number, sha, and body
#[allow(unused)]
#[derive(Debug)]
pub struct PullRequest {
    pub number: u64,
    pub sha: String,
    pub body: String,
}

/// Request to get content for a file path in the remote repo
#[derive(Debug, PartialEq)]
pub struct GetFileContentRequest {
    pub branch: Option<String>,
    pub path: String,
}

/// Request to find a pull request by comparing head and base branch names.
#[derive(Debug)]
pub struct GetPrRequest {
    pub head_branch: String,
    pub base_branch: String,
}

/// Request to create a new pull request with title and description.
#[derive(Debug)]
pub struct CreatePrRequest {
    pub head_branch: String,
    pub base_branch: String,
    pub title: String,
    pub body: String,
}

/// Request to update an existing pull request's title and body.
#[derive(Debug)]
pub struct UpdatePrRequest {
    pub pr_number: u64,
    pub title: String,
    pub body: String,
}

/// Response data for retrieving release by tag.
#[derive(Debug, Default, Serialize)]
pub struct TagResponse {
    pub tag: String,
    pub sha: String,
}

/// Response data for retrieving a release.
#[derive(Debug, Default, Serialize)]
pub struct ReleaseResponse {
    pub tag: String,
    pub sha: String,
    pub notes: String,
}

/// Request to replace all labels on a pull request.
#[derive(Debug)]
pub struct PrLabelsRequest {
    pub pr_number: u64,
    pub labels: Vec<String>,
}

/// Request to publish a release on the forge.
#[derive(Debug)]
pub struct CreateReleaseRequest {
    pub tag: String,
    pub sha: String,
    pub notes: String,
    /// Marks the release as a prerelease on forges that support it.
    /// Derived from the version's semver pre-release field, not config.
    pub prerelease: bool,
}

#[derive(Debug, Copy, Clone)]
pub enum ResolvedFileChangeAction {
    Create,
    Update,
}

#[derive(Debug)]
pub struct ResolvedFileChange {
    pub repo_path: String,
    pub full_content: String,
    pub action: ResolvedFileChangeAction,
}

/// Request to create a branch using base_branch as starting point
#[derive(Debug)]
pub struct CreateReleaseBranchRequest {
    pub base_branch: String,
    pub release_branch: String,
    pub message: String,
    pub file_changes: Vec<FileChange>,
}

/// Request to create a branch using base_branch as starting point
#[derive(Debug)]
pub struct ResolvedCreateReleaseBranchRequest {
    pub base_branch: String,
    pub release_branch: String,
    pub message: String,
    pub file_changes: Vec<ResolvedFileChange>,
}

/// Request to create a new commit on a branch with file changes
#[derive(Debug)]
pub struct CreateCommitRequest {
    pub target_branch: String,
    pub message: String,
    pub file_changes: Vec<FileChange>,
}

/// Request to create a new commit on a branch with file changes
#[derive(Debug)]
pub struct ResolvedCreateCommitRequest {
    pub target_branch: String,
    pub message: String,
    pub file_changes: Vec<ResolvedFileChange>,
}

/// Minimal commit information returned from forge API responses.
#[derive(Debug, Deserialize)]
pub struct Commit {
    pub sha: String,
}
