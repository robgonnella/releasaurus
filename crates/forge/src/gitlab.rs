//! Implements the Forge trait for Gitlab
use crate::{
    config::{
        DEFAULT_LABEL_COLOR, DEFAULT_PAGE_SIZE, GITLAB_CONFIG_DIR,
        PENDING_LABEL, RepoUrl, Scheme, TokenVar, resolve_token,
    },
    gitlab::{
        graphql::{CommitDiffQuery, CommitDiffQueryVars},
        types::{
            CreatedCommit, FileInfo, GitlabCommit, GitlabCommitMergeRequest,
            GitlabCommitMergeRequests, GitlabRelease, GitlabTag, LabelInfo,
            MergeRequestInfo,
        },
    },
    request::{
        Commit, CreatePrRequest, CreateReleaseRequest, GetFileContentRequest,
        GetPrRequest, PrLabelsRequest, PullRequest, ReleaseResponse,
        ResolvedCreateCommitRequest, ResolvedCreateReleaseBranchRequest,
        ResolvedFileChangeAction, TagResponse, UpdatePrRequest,
    },
    result::{Error, Result},
    traits::Forge,
};
use async_trait::async_trait;
use base64::{Engine, prelude::BASE64_STANDARD};
use chrono::DateTime;
use gitlab::{
    AsyncGitlab,
    api::{
        AsyncQuery, Pagination,
        common::{SortOrder, path_escaped},
        ignore,
        merge_requests::MergeRequestState,
        paged,
        projects::{
            Project,
            labels::{CreateLabel, Labels},
            merge_requests::{
                CreateMergeRequest, EditMergeRequest, MergeRequests,
            },
            releases::{CreateRelease, ProjectReleaseByTag},
            repository::{
                commits::CompareCommits,
                commits::{
                    CommitAction, CommitActionType, Commits, CommitsOrder,
                    CreateCommit,
                },
                files::File,
                tags::{CreateTag, Tag as GitlabTagBuilder, Tags, TagsOrderBy},
            },
        },
    },
};
use graphql_client::GraphQLQuery;
use releasaurus_config::{
    repository::{
        DEFAULT_COMMIT_SEARCH_DEPTH, DEFAULT_TAG_SEARCH_DEPTH, GitUserConfig,
    },
    versioning::VersionType,
};
use releasaurus_types::{ForgeCommit, ForgeCommitPR, Tag, TagVersion};
use reqwest::StatusCode;
use secrecy::{ExposeSecret, SecretString};
use std::cmp;
use url::Url;

mod graphql;
mod types;
pub use types::GitlabCommitMergeRequestsBuilderError;

/// GitLab forge implementation using gitlab crate for API interactions with
/// commit history, tags, merge requests, and releases.
pub struct Gitlab {
    url: RepoUrl,
    commit_search_depth: usize,
    tag_search_depth: usize,
    git_user: Option<GitUserConfig>,
    gl: AsyncGitlab,
    project_id: String,
    default_branch: String,
    release_link_base_url: Url,
    compare_link_base_url: Url,
}

impl Gitlab {
    /// Create GitLab client with personal access token authentication and
    /// project ID resolution.
    pub async fn new(
        url: RepoUrl,
        token: Option<SecretString>,
    ) -> Result<Self> {
        rustls::crypto::aws_lc_rs::default_provider()
            .install_default()
            .ok();

        let token = resolve_token(
            token,
            url.token.as_ref(),
            vec![TokenVar::ReleasaurusGitlab, TokenVar::Gitlab],
        )?;

        let link_base_url = url.link_base_url();
        let path = url.path.trim_start_matches('/');

        let release_link_base_url =
            Url::parse(&format!("{}/{}/-/releases/", link_base_url, path))?;

        let compare_link_base_url =
            Url::parse(&format!("{}/{}/-/compare/", link_base_url, path))?;

        let project_id = path.to_string();

        let host = match url.port {
            Some(port) => format!("{}:{}", url.host, port),
            None => url.host.clone(),
        };

        let mut gl_builder =
            gitlab::GitlabBuilder::new(host, token.expose_secret());

        if matches!(url.scheme, Scheme::Http) {
            gl_builder.insecure();
        }

        let gl = gl_builder.build_async().await?;

        let endpoint = Project::builder().project(&project_id).build()?;
        let gl_project: serde_json::Value = endpoint.query_async(&gl).await?;

        let default_branch = gl_project["default_branch"]
            .as_str()
            .ok_or(Error::api("failed to find default branch"))?
            .to_string();

        Ok(Self {
            url,
            commit_search_depth: DEFAULT_COMMIT_SEARCH_DEPTH,
            tag_search_depth: DEFAULT_TAG_SEARCH_DEPTH,
            git_user: None,
            gl,
            project_id,
            default_branch,
            release_link_base_url,
            compare_link_base_url,
        })
    }

    /// Fetch all labels currently defined in the GitLab repository.
    async fn get_repo_labels(&self) -> Result<Vec<LabelInfo>> {
        let endpoint = Labels::builder().project(&self.project_id).build()?;

        let labels: Vec<LabelInfo> = paged(
            endpoint,
            Pagination::AllPerPageLimit(DEFAULT_PAGE_SIZE.into()),
        )
        .query_async(&self.gl)
        .await?;

        Ok(labels)
    }

    /// Create a new label in the GitLab repository with default color.
    async fn create_label(&self, label_name: String) -> Result<LabelInfo> {
        let endpoint = CreateLabel::builder()
            .project(&self.project_id)
            .name(label_name)
            .color(format!("#{}", DEFAULT_LABEL_COLOR))
            .description("".to_string())
            .build()?;

        let label: LabelInfo = endpoint.query_async(&self.gl).await?;

        Ok(label)
    }

    /// Returns true if `tag_sha` is an ancestor of `branch`. Uses the
    /// GitLab compare API: commits in tag (to) not in branch (from) is
    /// empty when the tag is fully contained within the branch's history.
    async fn is_tag_ancestor_of_branch(
        &self,
        tag_sha: &str,
        branch: &str,
    ) -> Result<bool> {
        let endpoint = CompareCommits::builder()
            .project(&self.project_id)
            .from(branch)
            .to(tag_sha)
            .build()
            .map_err(|e| Error::api(e.to_string()))?;
        let result: serde_json::Value = endpoint.query_async(&self.gl).await?;
        let commits = result["commits"].as_array();
        Ok(commits.map(|c| c.is_empty()).unwrap_or(false))
    }
}

#[async_trait]
impl Forge for Gitlab {
    fn repo_name(&self) -> String {
        self.url.name.clone()
    }

    fn release_link_base_url(&self) -> Url {
        self.release_link_base_url.clone()
    }

    fn compare_link_base_url(&self) -> Url {
        self.compare_link_base_url.clone()
    }

    fn config_dirs(&self) -> &'static [&'static str] {
        &[GITLAB_CONFIG_DIR]
    }

    fn default_branch(&self) -> String {
        self.default_branch.clone()
    }

    fn set_commit_search_depth(&mut self, depth: usize) {
        self.commit_search_depth = if depth == 0 { usize::MAX } else { depth }
    }

    fn set_tag_search_depth(&mut self, depth: usize) {
        self.tag_search_depth = if depth == 0 { usize::MAX } else { depth }
    }

    fn set_git_user(&mut self, user: Option<GitUserConfig>) {
        self.git_user = user;
    }

    async fn get_file_content(
        &self,
        req: GetFileContentRequest,
    ) -> Result<Option<String>> {
        let r#ref = req.branch.unwrap_or("HEAD".into());

        let endpoint = File::builder()
            .project(&self.project_id)
            .file_path(&req.path)
            .ref_(&r#ref)
            .build()?;

        let result: std::result::Result<
            FileInfo,
            gitlab::api::ApiError<gitlab::RestError>,
        > = endpoint.query_async(&self.gl).await;

        match result {
            Ok(file_info) => {
                let decoded = BASE64_STANDARD.decode(file_info.content)?;
                let content = String::from_utf8(decoded)?;
                return Ok(Some(content));
            }
            Err(gitlab::api::ApiError::GitlabService { status, data }) => {
                if status == StatusCode::NOT_FOUND {
                    return Ok(None);
                }
                let msg = format!(
                    "failed to file content from repo: status: {status}, data: {}",
                    String::from_utf8(data).unwrap()
                );
                Err(Error::api(msg))
            }
            Err(gitlab::api::ApiError::GitlabWithStatus { status, msg }) => {
                if status == StatusCode::NOT_FOUND {
                    return Ok(None);
                }
                let msg = format!(
                    "failed to file content from repo: status: {status}, msg: {}",
                    msg
                );
                Err(Error::api(msg))
            }
            Err(err) => {
                Err(Error::api(format!("failed to get file from repo: {err}")))
            }
        }
    }

    async fn get_release(&self, tag: &str) -> Result<Option<ReleaseResponse>> {
        let Some(TagResponse { sha, .. }) = self.get_tag(tag).await? else {
            return Ok(None);
        };

        let endpoint = ProjectReleaseByTag::builder()
            .project(&self.project_id)
            // The endpoint builder escapes the project but not the tag.
            .tag(path_escaped(tag).to_string())
            .build()
            .map_err(|e| Error::other(format!("Builder error: {}", e)))?;

        let result: std::result::Result<
            GitlabRelease,
            gitlab::api::ApiError<gitlab::RestError>,
        > = endpoint.query_async(&self.gl).await;

        match result {
            Ok(release) => Ok(Some(ReleaseResponse {
                tag: tag.to_string(),
                sha,
                notes: release.description.unwrap_or_default(),
            })),
            Err(gitlab::api::ApiError::GitlabWithStatus { status, .. })
            | Err(gitlab::api::ApiError::GitlabService { status, .. })
                if status == StatusCode::NOT_FOUND =>
            {
                Ok(None)
            }
            Err(err) => Err(err.into()),
        }
    }

    // We return only tags that matches the prefix AND are ancestors of
    // the target base branch.
    async fn get_latest_tags_for_prefix(
        &self,
        prefix: &str,
        branch: &str,
        version_type: &VersionType,
        starting_sha: Option<String>,
    ) -> Result<Vec<Tag>> {
        let endpoint = Tags::builder()
            .project(&self.project_id)
            .order_by(TagsOrderBy::Version)
            .sort(SortOrder::Descending)
            .build()?;

        let gitlab_tags: Vec<GitlabTag> =
            paged(endpoint, Pagination::Limit(self.tag_search_depth))
                .query_async(&self.gl)
                .await?;

        let mut tags = vec![];

        for tag in gitlab_tags.into_iter() {
            if let Some(stripped) = tag.name.strip_prefix(prefix)
                && let Ok(ver) = TagVersion::parse(stripped, version_type)
                && self
                    .is_tag_ancestor_of_branch(&tag.commit.id, branch)
                    .await?
            {
                if let Some(sha) = starting_sha.as_ref()
                    && tag.commit.id == *sha
                {
                    break;
                }

                tags.push(Tag {
                    name: tag.name,
                    version: ver,
                    sha: tag.commit.id,
                    timestamp: DateTime::parse_from_rfc3339(
                        &tag.commit.created_at,
                    )
                    .map(|t| t.timestamp())
                    .ok(),
                });
            }
        }

        Ok(tags)
    }

    async fn get_commits(
        &self,
        branch: Option<String>,
        sha: Option<String>,
    ) -> Result<Vec<ForgeCommit>> {
        let branch = branch.unwrap_or_else(|| self.default_branch());

        let mut builder = Commits::builder();

        builder
            .project(&self.project_id)
            .order(CommitsOrder::Default);

        if let Some(sha) = sha.as_ref() {
            let range = format!("{sha}..{branch}");
            builder.ref_name(range);
        } else {
            builder.ref_name(branch.clone());
        }

        let endpoint = builder.build()?;
        let page_limit =
            cmp::min(DEFAULT_PAGE_SIZE.into(), self.commit_search_depth);

        let mut pagination = Pagination::AllPerPageLimit(page_limit);
        if sha.is_none() {
            pagination = Pagination::Limit(self.commit_search_depth);
        }

        let result: Vec<GitlabCommit> =
            paged(endpoint, pagination).query_async(&self.gl).await?;

        let mut forge_commits = vec![];

        for commit in result.iter() {
            // stop if we've reached target sha
            if let Some(target_sha) = sha.as_deref()
                && commit.id == target_sha
            {
                break;
            }

            log::debug!("backfilling file list for commit: {}", commit.id);

            let vars = CommitDiffQueryVars {
                project_id: self.project_id.clone(),
                commit_sha: commit.id.clone(),
            };

            let query = CommitDiffQuery::build_query(vars);

            let resp = self.gl.graphql::<CommitDiffQuery>(&query).await?;

            let diffs = resp.project.repository.commit.diffs;

            let mut files = vec![];

            for item in diffs.iter() {
                if let Some(file_path) = item.new_path.clone() {
                    files.push(file_path.clone());
                } else if let Some(file_path) = item.old_path.clone() {
                    files.push(file_path);
                }
            }

            let timestamp =
                DateTime::parse_from_rfc3339(&commit.created_at)?.timestamp();

            forge_commits.push(ForgeCommit {
                author_email: commit.author_email.clone(),
                author_name: commit.author_name.clone(),
                id: commit.id.clone(),
                short_id: commit.id.chars().take(8).collect(),
                link: commit.web_url.clone(),
                pr: None,
                merge_commit: commit.parent_ids.len() > 1,
                message: commit.message.clone().trim().into(),
                timestamp,
                files,
            })
        }

        Ok(forge_commits)
    }

    async fn get_merged_pull_request_for_commit(
        &self,
        commit_sha: &str,
        branch: Option<String>,
    ) -> Result<Option<ForgeCommitPR>> {
        let branch = branch.as_deref().unwrap_or(&self.default_branch);
        let endpoint = GitlabCommitMergeRequests::builder()
            .project(&self.project_id)
            .sha(commit_sha)
            .build()?;
        let prs: Vec<GitlabCommitMergeRequest> =
            endpoint.query_async(&self.gl).await?;
        if let Some(pr) = prs
            .into_iter()
            .find(|pr| pr.target_branch == branch && pr.state == "merged")
        {
            Ok(Some(ForgeCommitPR {
                id: pr.iid.to_string(),
                link: pr.web_url,
            }))
        } else {
            Ok(None)
        }
    }

    async fn create_release_branch(
        &self,
        req: ResolvedCreateReleaseBranchRequest,
    ) -> Result<Commit> {
        let mut actions: Vec<CommitAction> = vec![];

        for change in req.file_changes {
            let content = change.full_content.clone();

            let update_type =
                if matches!(change.action, ResolvedFileChangeAction::Update) {
                    CommitActionType::Update
                } else {
                    CommitActionType::Create
                };

            let action = CommitAction::builder()
                .action(update_type)
                .content(content.as_bytes().to_owned())
                .file_path(change.repo_path.clone())
                .build()?;

            actions.push(action)
        }

        let mut builder = CreateCommit::builder();

        builder
            .project(&self.project_id)
            .start_branch(req.base_branch)
            .branch(req.release_branch)
            .actions(actions)
            .commit_message(req.message)
            .force(true);

        if let Some(git_user) = self.git_user.as_ref() {
            builder
                .author_name(git_user.name.clone())
                .author_email(git_user.email.clone());
        }

        let endpoint = builder.build()?;

        let commit: CreatedCommit = endpoint.query_async(&self.gl).await?;

        Ok(Commit { sha: commit.id })
    }

    async fn create_commit(
        &self,
        req: ResolvedCreateCommitRequest,
    ) -> Result<Commit> {
        let mut actions: Vec<CommitAction> = vec![];

        for change in req.file_changes {
            let content = change.full_content.clone();

            let update_type =
                if matches!(change.action, ResolvedFileChangeAction::Update) {
                    CommitActionType::Update
                } else {
                    CommitActionType::Create
                };

            let action = CommitAction::builder()
                .action(update_type)
                .content(content.as_bytes().to_owned())
                .file_path(change.repo_path.clone())
                .build()?;

            actions.push(action)
        }

        let mut builder = CreateCommit::builder();

        builder
            .project(&self.project_id)
            .branch(&req.target_branch)
            .actions(actions)
            .commit_message(req.message)
            .force(false);

        if let Some(git_user) = self.git_user.as_ref() {
            builder
                .author_name(git_user.name.clone())
                .author_email(git_user.email.clone());
        }

        let endpoint = builder.build()?;

        let commit: CreatedCommit = endpoint.query_async(&self.gl).await?;

        Ok(Commit { sha: commit.id })
    }

    async fn tag_commit(&self, tag_name: &str, sha: &str) -> Result<()> {
        let endpoint = CreateTag::builder()
            .project(&self.project_id)
            .message(tag_name)
            .tag_name(tag_name)
            .ref_(sha)
            .build()?;

        ignore(endpoint).query_async(&self.gl).await?;

        Ok(())
    }

    async fn get_tag(&self, tag_name: &str) -> Result<Option<TagResponse>> {
        let endpoint = GitlabTagBuilder::builder()
            .project(&self.project_id)
            .tag_name(tag_name)
            .build()?;

        let result: std::result::Result<
            GitlabTag,
            gitlab::api::ApiError<gitlab::RestError>,
        > = endpoint.query_async(&self.gl).await;

        match result {
            Ok(tag) => Ok(Some(TagResponse {
                tag: tag.name,
                sha: tag.commit.id,
            })),
            Err(gitlab::api::ApiError::GitlabWithStatus { status, .. })
            | Err(gitlab::api::ApiError::GitlabService { status, .. })
                if status == StatusCode::NOT_FOUND =>
            {
                Ok(None)
            }
            Err(err) => Err(err.into()),
        }
    }

    async fn get_open_release_pr(
        &self,
        req: GetPrRequest,
    ) -> Result<Option<PullRequest>> {
        // Create the merge requests query to find open MRs
        // targeting the base branch
        let endpoint = MergeRequests::builder()
            .project(&self.project_id)
            .state(MergeRequestState::Opened)
            .source_branch(&req.head_branch)
            .target_branch(&req.base_branch)
            .build()?;

        // Execute the query to get matching merge requests
        let result: std::result::Result<
            Vec<MergeRequestInfo>,
            gitlab::api::ApiError<gitlab::RestError>,
        > = paged(
            endpoint,
            Pagination::AllPerPageLimit(DEFAULT_PAGE_SIZE.into()),
        )
        .query_async(&self.gl)
        .await;

        // Execute the query to get matching merge requests
        match result {
            Ok(merge_requests) => {
                if merge_requests.is_empty() {
                    return Ok(None);
                }

                if merge_requests.len() > 1 {
                    return Err(Error::api(format!(
                        "Found more than one open release PR with pending label for branch {}",
                        req.head_branch
                    )));
                }

                Ok(Some(PullRequest {
                    number: merge_requests[0].iid,
                    sha: merge_requests[0].sha.clone(),
                    body: merge_requests[0].description.clone(),
                }))
            }
            Err(gitlab::api::ApiError::GitlabWithStatus { status, msg }) => {
                if status == StatusCode::NOT_FOUND {
                    Ok(None)
                } else {
                    let msg = format!(
                        "request for pull request failed: status {status}, msg: {msg}"
                    );
                    Err(Error::api(msg))
                }
            }
            Err(err) => Err(Error::api(format!(
                "encountered error querying gitlab for merge request: {err}"
            ))),
        }
    }

    async fn get_merged_release_pr(
        &self,
        req: GetPrRequest,
    ) -> Result<Option<PullRequest>> {
        let mut merge_requests: Vec<MergeRequestInfo> = vec![];

        // Search for merged MRs with the pending label
        let endpoint = MergeRequests::builder()
            .project(&self.project_id)
            .state(MergeRequestState::Merged)
            .source_branch(req.head_branch.clone())
            .labels(vec![PENDING_LABEL])
            .build()?;

        merge_requests = paged(
            endpoint,
            Pagination::AllPerPageLimit(DEFAULT_PAGE_SIZE.into()),
        )
        .query_async(&self.gl)
        .await?;

        if merge_requests.is_empty() {
            return Ok(None);
        }

        if merge_requests.len() > 1 {
            return Err(Error::api(format!(
                "Found more than one closed release PR with pending label for branch {}. \
                This means either release PRs were closed manually or releasaurus failed to remove tags. \
                You must remove the {PENDING_LABEL} label from all closed release PRs except for the most recent.",
                req.head_branch
            )));
        }

        let merge_request = &merge_requests[0];

        // Check if the MR is actually merged (has merged_at timestamp)
        if merge_request.merged_at.is_none() {
            return Err(Error::api(format!(
                "found release PR {} but it hasn't been merged yet",
                merge_request.iid
            )));
        }

        let sha = merge_request
            .merge_commit_sha
            .clone()
            .or(merge_request.squash_commit_sha.clone())
            .unwrap_or(merge_request.sha.clone());

        Ok(Some(PullRequest {
            number: merge_request.iid,
            sha,
            body: merge_request.description.clone(),
        }))
    }

    async fn create_pr(&self, req: CreatePrRequest) -> Result<PullRequest> {
        // Create the merge request
        let endpoint = CreateMergeRequest::builder()
            .project(&self.project_id)
            .source_branch(&req.head_branch)
            .target_branch(&req.base_branch)
            .title(&req.title)
            .description(&req.body)
            .build()?;

        // Execute the creation
        let merge_request: MergeRequestInfo =
            endpoint.query_async(&self.gl).await?;

        Ok(PullRequest {
            number: merge_request.iid,
            sha: merge_request.sha.clone(),
            body: merge_request.description.clone(),
        })
    }

    async fn update_pr(&self, req: UpdatePrRequest) -> Result<()> {
        // Update the merge request
        let endpoint = EditMergeRequest::builder()
            .project(&self.project_id)
            .merge_request(req.pr_number)
            .title(&req.title)
            .description(&req.body)
            .build()?;

        // Execute the update using ignore since we don't need the response
        ignore(endpoint).query_async(&self.gl).await?;

        Ok(())
    }

    async fn replace_pr_labels(&self, req: PrLabelsRequest) -> Result<()> {
        let all_labels = self.get_repo_labels().await?;

        let mut labels = vec![];

        for name in req.labels {
            if let Some(label) = all_labels.iter().find(|l| l.name == name) {
                labels.push(label.name.clone());
            } else {
                let label = self.create_label(name).await?;
                labels.push(label.name);
            }
        }

        // Update the merge request with combined labels
        let endpoint = EditMergeRequest::builder()
            .project(&self.project_id)
            .merge_request(req.pr_number)
            .labels(labels.iter())
            .build()?;

        // Execute the update
        ignore(endpoint).query_async(&self.gl).await?;

        Ok(())
    }

    async fn create_release(&self, req: CreateReleaseRequest) -> Result<()> {
        // `req.prerelease` is ignored: the GitLab releases API has no
        // prerelease flag. Upcoming/historical releases are expressed
        // through `released_at`, which is a different concept.
        let endpoint = CreateRelease::builder()
            .project(&self.project_id)
            .tag_name(&req.tag)
            .name(&req.tag)
            .description(&req.notes)
            .ref_sha(&req.sha)
            .build()?;

        // Execute the creation using ignore since we don't need the response
        ignore(endpoint).query_async(&self.gl).await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;
    use crate::config::Scheme;

    const TAGS_ROUTE: &str = "/api/v4/projects/foo%2Fbar/repository/tags";
    const RELEASES_ROUTE: &str = "/api/v4/projects/foo%2Fbar/releases";

    /// Builds a `Gitlab` against `server` over plain HTTP without the
    /// project lookup `Gitlab::new` makes. Only the token check made
    /// while building the client is mounted here.
    async fn make_gitlab(server: &MockServer) -> Gitlab {
        Mock::given(method("GET"))
            .and(path("/api/v4/user"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({})),
            )
            .mount(server)
            .await;

        let host = server.address().to_string();
        let gl = gitlab::GitlabBuilder::new(host.clone(), "token")
            .insecure()
            .build_async()
            .await
            .unwrap();

        Gitlab {
            url: RepoUrl {
                scheme: Scheme::Http,
                host,
                owner: "foo".into(),
                name: "bar".into(),
                path: "/foo/bar".into(),
                port: None,
                token: None,
            },
            commit_search_depth: DEFAULT_COMMIT_SEARCH_DEPTH,
            tag_search_depth: DEFAULT_TAG_SEARCH_DEPTH,
            git_user: None,
            gl,
            project_id: "foo/bar".into(),
            default_branch: "main".into(),
            release_link_base_url: Url::parse("http://x/releases/").unwrap(),
            compare_link_base_url: Url::parse("http://x/compare/").unwrap(),
        }
    }

    fn tag_json(name: &str, sha: &str) -> serde_json::Value {
        serde_json::json!({
            "name": name,
            "commit": {
                "id": sha,
                "message": "msg",
                "author_name": "a",
                "author_email": "a@example.com",
                "parent_ids": [],
                "created_at": "2026-01-01T00:00:00Z",
                "web_url": "http://x",
            },
        })
    }

    #[tokio::test]
    async fn new_connects_over_http_using_the_url_port() {
        let server = MockServer::start().await;

        Mock::given(method("GET"))
            .and(path("/api/v4/user"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!({})),
            )
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/v4/projects/foo%2Fbar"))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                serde_json::json!({ "default_branch": "develop" }),
            ))
            .mount(&server)
            .await;

        let url = RepoUrl {
            scheme: Scheme::Http,
            host: server.address().ip().to_string(),
            owner: "foo".into(),
            name: "bar".into(),
            path: "/foo/bar".into(),
            port: Some(server.address().port()),
            token: None,
        };

        let gitlab = Gitlab::new(url, Some(SecretString::from("token")))
            .await
            .unwrap();

        assert_eq!(gitlab.default_branch, "develop");
    }

    #[tokio::test]
    async fn get_tag_returns_the_exact_tag_not_a_substring_match() {
        let server = MockServer::start().await;
        let gitlab = make_gitlab(&server).await;

        // GitLab's tag search is a substring match.
        Mock::given(method("GET"))
            .and(path(TAGS_ROUTE))
            .and(query_param("search", "v1.0.0"))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                serde_json::json!([
                    tag_json("api-v1.0.0", "api-sha"),
                    tag_json("v1.0.0", "exact-sha"),
                ]),
            ))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path(format!("{TAGS_ROUTE}/v1.0.0")))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(tag_json("v1.0.0", "exact-sha")),
            )
            .mount(&server)
            .await;

        let tag = gitlab.get_tag("v1.0.0").await.unwrap().unwrap();

        assert_eq!(tag.tag, "v1.0.0");
        assert_eq!(tag.sha, "exact-sha");
    }

    #[tokio::test]
    async fn get_tag_returns_none_when_the_tag_does_not_exist() {
        let server = MockServer::start().await;
        let gitlab = make_gitlab(&server).await;

        Mock::given(method("GET"))
            .and(path(format!("{TAGS_ROUTE}/v9.9.9")))
            .respond_with(ResponseTemplate::new(404).set_body_json(
                serde_json::json!({ "message": "404 Tag Not Found" }),
            ))
            .mount(&server)
            .await;

        assert!(gitlab.get_tag("v9.9.9").await.unwrap().is_none());
    }

    async fn mount_tag(server: &MockServer, encoded_tag: &str) {
        Mock::given(method("GET"))
            .and(path(format!("{TAGS_ROUTE}/{encoded_tag}")))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(tag_json(encoded_tag, "commit-sha")),
            )
            .mount(server)
            .await;
    }

    async fn mount_release(
        server: &MockServer,
        encoded_tag: &str,
        response: ResponseTemplate,
    ) {
        Mock::given(method("GET"))
            .and(path(format!("{RELEASES_ROUTE}/{encoded_tag}")))
            .respond_with(response)
            .mount(server)
            .await;
    }

    #[tokio::test]
    async fn get_release_returns_the_release() {
        let server = MockServer::start().await;
        let gitlab = make_gitlab(&server).await;
        mount_tag(&server, "v1.0.0").await;
        let release = serde_json::json!({ "description": "the notes" });
        mount_release(
            &server,
            "v1.0.0",
            ResponseTemplate::new(200).set_body_json(release),
        )
        .await;

        let release = gitlab.get_release("v1.0.0").await.unwrap().unwrap();

        assert_eq!(release.notes, "the notes");
        assert_eq!(release.sha, "commit-sha");
    }

    #[tokio::test]
    async fn get_release_returns_a_release_without_notes() {
        let server = MockServer::start().await;
        let gitlab = make_gitlab(&server).await;
        mount_tag(&server, "v1.0.0").await;
        let release = serde_json::json!({ "description": null });
        mount_release(
            &server,
            "v1.0.0",
            ResponseTemplate::new(200).set_body_json(release),
        )
        .await;

        let release = gitlab.get_release("v1.0.0").await.unwrap().unwrap();

        assert_eq!(release.notes, "");
    }

    #[tokio::test]
    async fn get_release_returns_none_when_the_release_does_not_exist() {
        let server = MockServer::start().await;
        let gitlab = make_gitlab(&server).await;
        mount_tag(&server, "v1.0.0").await;
        let not_found = serde_json::json!({ "message": "404 Not Found" });
        mount_release(
            &server,
            "v1.0.0",
            ResponseTemplate::new(404).set_body_json(not_found),
        )
        .await;

        let release = gitlab.get_release("v1.0.0").await.unwrap();

        assert!(release.is_none());
    }

    #[tokio::test]
    async fn get_release_errors_when_the_lookup_is_refused() {
        let server = MockServer::start().await;
        let gitlab = make_gitlab(&server).await;
        mount_tag(&server, "v1.0.0").await;
        let forbidden = serde_json::json!({ "message": "403 Forbidden" });
        mount_release(
            &server,
            "v1.0.0",
            ResponseTemplate::new(403).set_body_json(forbidden),
        )
        .await;

        let result = gitlab.get_release("v1.0.0").await;

        assert!(matches!(result, Err(Error::ApiError(_))));
    }

    #[tokio::test]
    async fn get_release_finds_tags_containing_a_slash() {
        let server = MockServer::start().await;
        let gitlab = make_gitlab(&server).await;
        mount_tag(&server, "scope%2Fpkg-v1.0.0").await;
        let release = serde_json::json!({ "description": "the notes" });
        mount_release(
            &server,
            "scope%2Fpkg-v1.0.0",
            ResponseTemplate::new(200).set_body_json(release),
        )
        .await;

        let release = gitlab
            .get_release("scope/pkg-v1.0.0")
            .await
            .unwrap()
            .unwrap();

        assert_eq!(release.notes, "the notes");
    }

    #[tokio::test]
    async fn get_release_returns_none_when_the_tag_does_not_exist() {
        let server = MockServer::start().await;
        let gitlab = make_gitlab(&server).await;
        Mock::given(method("GET"))
            .and(path(format!("{TAGS_ROUTE}/v1.0.0")))
            .respond_with(ResponseTemplate::new(404).set_body_json(
                serde_json::json!({ "message": "404 Tag Not Found" }),
            ))
            .mount(&server)
            .await;

        let release = gitlab.get_release("v1.0.0").await.unwrap();

        assert!(release.is_none());
    }
}
