//! Implements the Forge trait for Gitea
use crate::{
    config::{
        DEFAULT_LABEL_COLOR, DEFAULT_PAGE_SIZE, GITEA_CONFIG_DIR,
        PENDING_LABEL, RepoUrl, TokenVar, USER_AGENT, resolve_token,
    },
    gitea::types::{
        CreateLabel, CreatePull, CreateRelease, GiteaCommitPR,
        GiteaCommitQueryObject, GiteaCommitter, GiteaCreatedCommit,
        GiteaFileChange, GiteaFileChangeOperation, GiteaIssue, GiteaLabel,
        GiteaModifyFiles, GiteaPullCommit, GiteaPullRequest, GiteaRelease,
        GiteaTag, UpdatePullBody, UpdatePullLabels,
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
use releasaurus_config::{
    repository::{
        DEFAULT_COMMIT_SEARCH_DEPTH, DEFAULT_TAG_SEARCH_DEPTH, GitUserConfig,
    },
    versioning::VersionType,
};
use releasaurus_types::{ForgeCommit, ForgeCommitPR, Tag, TagVersion};
use reqwest::{
    Client, StatusCode,
    header::{HeaderMap, HeaderValue},
};
use secrecy::{ExposeSecret, SecretString};
use std::{cmp, collections::HashMap, sync::Mutex};
use url::Url;

mod types;

/// Returns true if a paginated response has another page. Gitea and Forgejo
/// only send `x-hasmore` on the commit-listing endpoints; every list endpoint
/// sends a `Link` header with `rel="next"` when more pages remain.
fn has_next_page(headers: &HeaderMap) -> bool {
    headers
        .get("x-hasmore")
        .is_some_and(|h| h.to_str().unwrap_or_default() == "true")
        || headers
            .get("link")
            .and_then(|h| h.to_str().ok())
            .is_some_and(|l| l.contains(r#"rel="next""#))
}

/// Gitea forge implementation using reqwest for API interactions with
/// commit history, tags, pull requests, and releases.
pub struct Gitea {
    url: RepoUrl,
    commit_search_depth: usize,
    tag_search_depth: usize,
    git_user: Option<GitUserConfig>,
    base_url: Url,
    client: Client,
    default_branch: String,
    release_link_base_url: Url,
    compare_link_base_url: Url,
    /// This horrible hack exists because Gitea's `commits/{sha}/pull` endpoint
    /// only resolves a PR for its exact merge-commit sha, not for the PR's
    /// individual constituent commits. Whenever that lookup succeeds, every
    /// sha in the PR's commit list is primed into this cache so a later lookup
    /// for one of those constituent commits resolves without a second,
    /// always-404 round-trip. See `get_merged_pull_request_for_commit`.
    pr_commit_cache: Mutex<HashMap<String, ForgeCommitPR>>,
}

impl Gitea {
    /// Create Gitea client with token authentication and API base URL
    /// configuration for self-hosted instances.
    pub async fn new(
        url: RepoUrl,
        token: Option<SecretString>,
        token_vars: Option<Vec<TokenVar>>,
    ) -> Result<Self> {
        rustls::crypto::aws_lc_rs::default_provider()
            .install_default()
            .ok();

        let token = resolve_token(
            token,
            url.token.as_ref(),
            token_vars
                .unwrap_or(vec![TokenVar::ReleasaurusGitea, TokenVar::Gitea]),
        )?;

        let link_base_url = url.link_base_url();

        let release_link_base_url = Url::parse(&format!(
            "{}/{}/{}/releases/",
            link_base_url, url.owner, url.name
        ))?;

        let compare_link_base_url = Url::parse(&format!(
            "{}/{}/{}/compare/",
            link_base_url, url.owner, url.name
        ))?;

        let mut headers = HeaderMap::new();

        let token_value = HeaderValue::from_str(
            format!("token {}", token.expose_secret()).as_str(),
        )?;

        headers.append("Authorization", token_value);
        headers
            .append("User-Agent", HeaderValue::from_str(USER_AGENT.as_str())?);

        let client = reqwest::Client::builder()
            .default_headers(headers)
            .build()?;

        let base_url = match url.port {
            Some(port) => format!(
                "{}://{}:{}/api/v1/repos/{}/{}/",
                url.scheme, url.host, port, url.owner, url.name
            ),
            None => format!(
                "{}://{}/api/v1/repos/{}/{}/",
                url.scheme, url.host, url.owner, url.name
            ),
        };

        let base_url = Url::parse(&base_url)?;

        let request = client.get(base_url.clone()).build()?;
        let response = client.execute(request).await?;
        let result = response.error_for_status()?;
        let repo: serde_json::Value = result.json().await?;
        let default_branch = repo["default_branch"]
            .as_str()
            .ok_or(Error::api("failed to get default branch"))?;

        Ok(Self {
            url,
            commit_search_depth: DEFAULT_COMMIT_SEARCH_DEPTH,
            tag_search_depth: DEFAULT_TAG_SEARCH_DEPTH,
            git_user: None,
            client,
            base_url,
            release_link_base_url,
            compare_link_base_url,
            default_branch: default_branch.into(),
            pr_commit_cache: Mutex::new(HashMap::new()),
        })
    }

    pub(crate) async fn get_file_sha(
        &self,
        branch: &str,
        path: &str,
    ) -> Result<String> {
        let path = path.strip_prefix("./").unwrap_or(path);
        let file_url = self
            .base_url
            .join(&format!("contents/{path}?ref={branch}"))?;
        let request = self.client.get(file_url).build()?;
        let response = self.client.execute(request).await?;
        let result = response.error_for_status()?;
        let file: serde_json::Value = result.json().await?;
        let sha = file["sha"]
            .as_str()
            .ok_or(Error::api("failed to get file sha"))?;
        Ok(sha.into())
    }

    async fn get_all_labels(&self) -> Result<Vec<GiteaLabel>> {
        let mut has_more = true;
        let mut page = 1;
        let page_limit = DEFAULT_PAGE_SIZE.to_string();
        let mut labels = vec![];

        while has_more {
            let mut labels_url = self.base_url.join("labels")?;

            labels_url
                .query_pairs_mut()
                .append_pair("limit", &page_limit)
                .append_pair("page", &page.to_string());

            let request = self.client.get(labels_url).build()?;
            let response = self.client.execute(request).await?;
            let headers = response.headers();
            has_more = has_next_page(headers);
            let result = response.error_for_status()?;
            let batch: Vec<GiteaLabel> = result.json().await?;
            labels.extend(batch);
            page += 1;
        }

        Ok(labels)
    }

    async fn create_label(&self, label_name: String) -> Result<GiteaLabel> {
        let labels_url = self.base_url.join("labels")?;
        let request = self
            .client
            .post(labels_url)
            .json(&CreateLabel {
                name: label_name,
                color: DEFAULT_LABEL_COLOR.to_string(),
            })
            .build()?;
        let response = self.client.execute(request).await?;
        let result = response.error_for_status()?;
        let label: GiteaLabel = result.json().await?;
        Ok(label)
    }

    async fn pending_label_exists(&self) -> Result<bool> {
        let all_labels = self.get_all_labels().await?;
        Ok(all_labels.iter().any(|l| l.name == PENDING_LABEL))
    }

    /// Lists every commit sha belonging to pull request `pr_number`.
    async fn get_pull_request_commit_shas(
        &self,
        pr_number: u64,
    ) -> Result<Vec<String>> {
        let mut has_more = true;
        let mut page = 1;
        let page_limit = DEFAULT_PAGE_SIZE.to_string();
        let mut shas = vec![];

        while has_more {
            let mut commits_url =
                self.base_url.join(&format!("pulls/{pr_number}/commits"))?;

            commits_url
                .query_pairs_mut()
                .append_pair("limit", &page_limit)
                .append_pair("page", &page.to_string());

            let request = self.client.get(commits_url).build()?;
            let response = self.client.execute(request).await?;
            let headers = response.headers();
            has_more = has_next_page(headers);
            let result = response.error_for_status()?;
            let batch: Vec<GiteaPullCommit> = result.json().await?;
            shas.extend(batch.into_iter().map(|c| c.sha));
            page += 1;
        }

        Ok(shas)
    }

    /// Returns true if `tag_sha` is an ancestor of `branch`. Uses the
    /// Gitea compare API: `total_commits == 0` when base=branch, head=tag
    /// means the tag has no commits that the branch doesn't, so the tag
    /// is fully contained within the branch's history.
    async fn is_tag_ancestor_of_branch(
        &self,
        tag_sha: &str,
        branch: &str,
    ) -> Result<bool> {
        let compare_url = Url::parse(&format!(
            "{}compare/{}...{}",
            self.base_url.as_str(),
            branch,
            tag_sha,
        ))?;
        let request = self.client.get(compare_url).build()?;
        let response = self.client.execute(request).await?;
        if response.status() == StatusCode::NOT_FOUND {
            // dangling commit
            return Ok(false);
        }
        let result: serde_json::Value =
            response.error_for_status()?.json().await?;
        Ok(result["total_commits"].as_u64() == Some(0))
    }
}

#[async_trait]
impl Forge for Gitea {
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
        &[GITEA_CONFIG_DIR]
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
        let mut raw_url = self.base_url.join(&format!("raw/{}", req.path))?;
        if let Some(branch) = req.branch {
            raw_url = self
                .base_url
                .join(&format!("raw/{}?ref={branch}", req.path))?;
        }
        let request = self.client.get(raw_url).build()?;
        let response = self.client.execute(request).await?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let result = response.error_for_status()?;
        let content = result.text().await?;
        Ok(Some(content))
    }

    async fn get_release(&self, tag: &str) -> Result<Option<ReleaseResponse>> {
        let Some(TagResponse { sha, .. }) = self.get_tag(tag).await? else {
            return Ok(None);
        };

        // The release route takes the tag as a single path segment, so a
        // slash in it has to be escaped.
        let mut endpoint = self.base_url.join("releases/tags/")?;
        endpoint
            .path_segments_mut()
            .map_err(|_| Error::api("forge URL cannot be a base"))?
            .pop_if_empty()
            .push(tag);

        let request = self.client.get(endpoint).build()?;
        let response = self.client.execute(request).await?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let result = response.error_for_status()?;
        let release: GiteaRelease = result.json().await?;

        // The API also returns drafts to a token that can see them.
        if release.draft {
            return Ok(None);
        }

        Ok(Some(ReleaseResponse {
            tag: tag.to_string(),
            sha,
            notes: release.body,
        }))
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
        let mut has_more = true;
        let mut page = 1;
        let page_limit = DEFAULT_PAGE_SIZE.to_string();
        let mut count = 0;

        let mut tags = vec![];

        while has_more {
            let mut tags_url = self.base_url.join("tags")?;

            tags_url
                .query_pairs_mut()
                .append_pair("limit", &page_limit)
                .append_pair("page", &page.to_string());

            let request = self.client.get(tags_url).build()?;
            let response = self.client.execute(request).await?;

            let headers = response.headers();

            has_more = has_next_page(headers);

            let result = response.error_for_status()?;
            let page_tags: Vec<GiteaTag> = result.json().await?;

            for tag in page_tags.into_iter() {
                if count >= self.tag_search_depth {
                    has_more = false;
                    break;
                }
                count += 1;
                if let Some(stripped) = tag.name.strip_prefix(prefix)
                    && let Ok(ver) = TagVersion::parse(stripped, version_type)
                    && self
                        .is_tag_ancestor_of_branch(&tag.commit.sha, branch)
                        .await?
                {
                    // Reached the starting SHA (e.g. last stable tag):
                    // stop paging entirely, not just this page. Tag
                    // ordering from the API is not guaranteed, so this is
                    // a best-effort bound; downstream callers re-sort and
                    // filter by SHA membership.
                    if let Some(sha) = starting_sha.as_ref()
                        && tag.commit.sha == *sha
                    {
                        has_more = false;
                        break;
                    }

                    tags.push(Tag {
                        name: tag.name,
                        version: ver,
                        sha: tag.commit.sha,
                        timestamp: DateTime::parse_from_rfc3339(
                            &tag.commit.created,
                        )
                        .map(|t| t.timestamp())
                        .ok(),
                    });
                }
            }

            page += 1;
        }

        Ok(tags)
    }

    async fn get_commits(
        &self,
        branch: Option<String>,
        sha: Option<String>,
    ) -> Result<Vec<ForgeCommit>> {
        let mut page = 1;
        let page_limit =
            cmp::min(DEFAULT_PAGE_SIZE.into(), self.commit_search_depth);
        let mut has_more = true;
        let mut count = 0;
        let mut commits: Vec<ForgeCommit> = vec![];

        let mut since = None;

        if let Some(sha) = sha.clone() {
            let commit_url =
                self.base_url.join(&format!("git/commits/{sha}"))?;
            let request = self.client.get(commit_url).build()?;
            let response = self.client.execute(request).await?;
            let result = response.error_for_status()?;
            let commit: GiteaCommitQueryObject = result.json().await?;
            since = Some(commit.created);
        }

        while has_more {
            let mut commits_url = self.base_url.join("commits")?;

            commits_url
                .query_pairs_mut()
                .append_pair("limit", &page_limit.to_string())
                .append_pair("page", &page.to_string());

            if let Some(branch) = branch.clone() {
                commits_url.query_pairs_mut().append_pair("sha", &branch);
            }

            if let Some(since) = since.clone() {
                commits_url.query_pairs_mut().append_pair("since", &since);
            }

            let request = self.client.get(commits_url).build()?;
            let response = self.client.execute(request).await?;
            let headers = response.headers();

            has_more = has_next_page(headers);

            let result = response.error_for_status()?;
            let results: Vec<GiteaCommitQueryObject> = result.json().await?;

            for result in results.iter() {
                // only apply search depth if this is the first release
                if sha.is_none() && count >= self.commit_search_depth {
                    return Ok(commits);
                }

                // we've reached the target sha stopping point
                // this is because "since" is inclusive of the target commit
                if let Some(sha) = sha.clone()
                    && sha == result.sha
                {
                    return Ok(commits);
                }

                let timestamp =
                    DateTime::parse_from_rfc3339(&result.created)?.timestamp();

                let forge_commit = ForgeCommit {
                    author_email: result.commit.author.email.clone(),
                    author_name: result.commit.author.name.clone(),
                    id: result.sha.clone(),
                    short_id: result.sha.chars().take(8).collect::<String>(),
                    link: result.html_url.clone(),
                    pr: None,
                    merge_commit: result.parents.len() > 1,
                    message: result.commit.message.trim().to_string(),
                    timestamp,
                    files: result
                        .files
                        .iter()
                        .map(|f| f.filename.clone())
                        .collect::<Vec<String>>(),
                };

                commits.push(forge_commit);
                count += 1;
            }

            page += 1;
        }

        Ok(commits)
    }

    async fn get_merged_pull_request_for_commit(
        &self,
        commit_sha: &str,
        branch: Option<String>,
    ) -> Result<Option<ForgeCommitPR>> {
        if let Some(pr) = self
            .pr_commit_cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(commit_sha)
        {
            return Ok(Some(pr.clone()));
        }

        let branch = branch.as_deref().unwrap_or(&self.default_branch);
        let url = self.base_url.join(&format!("commits/{commit_sha}/pull"))?;
        let request = self.client.get(url).build()?;
        let response = self.client.execute(request).await?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let result = response.error_for_status()?;
        let pr: GiteaCommitPR = result.json().await?;
        if !pr.merged || pr.base.reference != branch {
            return Ok(None);
        }

        let forge_pr = ForgeCommitPR {
            id: pr.number.to_string(),
            link: pr.html_url,
        };

        // `commits/{sha}/pull` only resolves the exact merge-commit sha,
        // never the PR's individual constituent commits. Prime those into
        // the cache now so a later lookup for one of them is a cache hit
        // rather than another always-404 round-trip.
        let pr_commit_shas =
            self.get_pull_request_commit_shas(pr.number).await?;
        let mut cache = self
            .pr_commit_cache
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        for sha in pr_commit_shas {
            cache.insert(sha, forge_pr.clone());
        }

        Ok(Some(forge_pr))
    }

    async fn create_release_branch(
        &self,
        req: ResolvedCreateReleaseBranchRequest,
    ) -> Result<Commit> {
        let mut file_changes: Vec<GiteaFileChange> = vec![];

        for change in req.file_changes.iter() {
            let mut op = GiteaFileChangeOperation::Update;
            let mut sha = None;
            let content = change.full_content.clone();
            if matches!(change.action, ResolvedFileChangeAction::Update) {
                sha = Some(
                    self.get_file_sha(&req.base_branch, &change.repo_path)
                        .await?,
                );
            } else {
                op = GiteaFileChangeOperation::Create;
            }
            file_changes.push(GiteaFileChange {
                path: change.repo_path.clone(),
                content: BASE64_STANDARD.encode(&content),
                operation: op,
                sha,
            })
        }

        let committer = self.git_user.as_ref().map(|user| GiteaCommitter {
            name: user.name.clone(),
            email: user.email.clone(),
        });

        let body = GiteaModifyFiles {
            branch: req.base_branch,
            new_branch: Some(req.release_branch),
            message: req.message,
            files: file_changes,
            force_push: Some(true),
            committer,
        };

        let contents_url = self.base_url.join("contents")?;
        let request = self.client.post(contents_url).json(&body).build()?;
        let response = self.client.execute(request).await?;
        let result = response.error_for_status()?;
        let created: GiteaCreatedCommit = result.json().await?;

        Ok(created.commit)
    }

    async fn create_commit(
        &self,
        req: ResolvedCreateCommitRequest,
    ) -> Result<Commit> {
        let mut file_changes: Vec<GiteaFileChange> = vec![];

        for change in req.file_changes.iter() {
            let mut op = GiteaFileChangeOperation::Update;
            let mut sha = None;
            let content = change.full_content.clone();
            if matches!(change.action, ResolvedFileChangeAction::Update) {
                sha = Some(
                    self.get_file_sha(&req.target_branch, &change.repo_path)
                        .await?,
                );
            } else {
                op = GiteaFileChangeOperation::Create;
            }

            file_changes.push(GiteaFileChange {
                path: change.repo_path.clone(),
                content: BASE64_STANDARD.encode(&content),
                operation: op,
                sha,
            })
        }

        let committer = self.git_user.as_ref().map(|user| GiteaCommitter {
            name: user.name.clone(),
            email: user.email.clone(),
        });

        let body = GiteaModifyFiles {
            new_branch: None,
            branch: req.target_branch,
            message: req.message,
            files: file_changes,
            force_push: None,
            committer,
        };

        let contents_url = self.base_url.join("contents")?;
        let request = self.client.post(contents_url).json(&body).build()?;
        let response = self.client.execute(request).await?;
        let result = response.error_for_status()?;
        let created: GiteaCreatedCommit = result.json().await?;

        Ok(created.commit)
    }

    async fn tag_commit(&self, tag_name: &str, sha: &str) -> Result<()> {
        let tag_url = self.base_url.join("tags")?;
        let body = serde_json::json!({
          "tag_name": tag_name,
          "target": sha
        });
        let request = self.client.post(tag_url).json(&body).build()?;
        let response = self.client.execute(request).await?;
        response.error_for_status()?;
        Ok(())
    }

    async fn get_tag(&self, tag_name: &str) -> Result<Option<TagResponse>> {
        let url = self.base_url.join(&format!("tags/{tag_name}"))?;
        let request = self.client.get(url).build()?;
        let response = self.client.execute(request).await?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        let result = response.error_for_status()?;
        let data: Option<GiteaTag> = result.json().await?;
        if let Some(tag) = data {
            return Ok(Some(TagResponse {
                tag: tag.name,
                sha: tag.commit.sha,
            }));
        }
        Ok(None)
    }

    async fn get_open_release_pr(
        &self,
        req: GetPrRequest,
    ) -> Result<Option<PullRequest>> {
        if !self.pending_label_exists().await? {
            // Gitea's issues endpoint silently discards non-existent label
            // names from the `labels` query parameter, which causes the
            // filter to match every issue. To prevent that, only return
            // labels that already exist in the repository. Missing labels
            // are created on demand by the PR-management code paths, so
            // there is nothing to filter on until they exist.
            //
            // Callers MUST skip the API query entirely when this returns
            // false. Issuing a request without any label filter would match
            // all issues.
            return Ok(None);
        }

        let mut found_prs = vec![];
        let mut has_more = true;
        let mut page = 1;
        let page_limit = DEFAULT_PAGE_SIZE.to_string();

        while has_more {
            // Search for open issues with the pending label
            let mut issues_url = self.base_url.join(&format!(
                "issues?state=open&type=pulls&labels={}",
                PENDING_LABEL
            ))?;

            issues_url
                .query_pairs_mut()
                .append_pair("limit", &page_limit.to_string())
                .append_pair("page", &page.to_string());

            let request = self.client.get(issues_url).build()?;
            let response = self.client.execute(request).await?;
            let headers = response.headers();

            has_more = has_next_page(headers);

            let result = response.error_for_status()?;
            let issues: Vec<GiteaIssue> = result.json().await?;

            for issue in issues.iter() {
                let pr_url =
                    self.base_url.join(&format!("pulls/{}", issue.number))?;
                let request = self.client.get(pr_url).build()?;
                let response = self.client.execute(request).await?;
                let result = response.error_for_status()?;
                let found_pr: GiteaPullRequest = result.json().await?;
                if found_pr.head.label == req.head_branch {
                    found_prs.push(PullRequest {
                        number: found_pr.number,
                        sha: found_pr.head.sha,
                        body: found_pr.body,
                    });
                }
            }

            page += 1;
        }

        if found_prs.is_empty() {
            return Ok(None);
        }

        if found_prs.len() > 1 {
            return Err(Error::api(format!(
                "Found more than one open release PR with pending label for branch {}",
                req.head_branch
            )));
        }

        Ok(Some(PullRequest {
            number: found_prs[0].number,
            sha: found_prs[0].sha.clone(),
            body: found_prs[0].body.clone(),
        }))
    }

    async fn get_merged_release_pr(
        &self,
        req: GetPrRequest,
    ) -> Result<Option<PullRequest>> {
        if !self.pending_label_exists().await? {
            return Ok(None);
        }

        let mut found_prs = vec![];
        let mut has_more = true;
        let mut page = 1;
        let page_limit = DEFAULT_PAGE_SIZE.to_string();

        while has_more {
            // Search for closed issues with the pending label
            let mut issues_url = self.base_url.join(&format!(
                "issues?state=closed&labels={}",
                PENDING_LABEL
            ))?;

            issues_url
                .query_pairs_mut()
                .append_pair("limit", &page_limit.to_string())
                .append_pair("page", &page.to_string());

            let request = self.client.get(issues_url).build()?;
            let response = self.client.execute(request).await?;
            let headers = response.headers();

            has_more = has_next_page(headers);

            let result = response.error_for_status()?;
            let issues: Vec<GiteaIssue> = result.json().await?;

            for issue in issues.iter() {
                let is_merged = issue
                    .pull_request
                    .as_ref()
                    .map(|pr| pr.merged)
                    .unwrap_or(false);
                if !is_merged {
                    log::warn!(
                        "found unmerged closed pr {} with pending label: skipping",
                        issue.number
                    );
                    continue;
                }

                let pr_url =
                    self.base_url.join(&format!("pulls/{}", issue.number))?;
                let request = self.client.get(pr_url).build()?;
                let response = self.client.execute(request).await?;
                let result = response.error_for_status()?;
                let found_pr: GiteaPullRequest = result.json().await?;
                if found_pr.head.label == req.head_branch {
                    let sha = found_pr.merge_commit_sha.ok_or_else(|| {
                        Error::api(format!(
                            "no merge_commit_sha found for pr {}",
                            found_pr.number
                        ))
                    })?;
                    found_prs.push(PullRequest {
                        number: found_pr.number,
                        sha,
                        body: found_pr.body,
                    });
                }
            }

            page += 1;
        }

        if found_prs.is_empty() {
            return Ok(None);
        }

        if found_prs.len() > 1 {
            return Err(Error::api(format!(
                "Found more than one closed release PR with pending label for branch {}. \
              This means either release PRs were closed manually or releasaurus failed to remove tags. \
              You must remove the {PENDING_LABEL} label from all closed release PRs except for the most recent.",
                req.head_branch
            )));
        }

        Ok(Some(PullRequest {
            number: found_prs[0].number,
            sha: found_prs[0].sha.clone(),
            body: found_prs[0].body.clone(),
        }))
    }

    async fn create_pr(&self, req: CreatePrRequest) -> Result<PullRequest> {
        let data = CreatePull {
            title: req.title,
            body: req.body,
            head: req.head_branch,
            base: req.base_branch,
        };
        let pulls_url = self.base_url.join("pulls")?;
        let request = self.client.post(pulls_url).json(&data).build()?;
        let response = self.client.execute(request).await?;
        let result = response.error_for_status()?;
        let pr: GiteaPullRequest = result.json().await?;

        Ok(PullRequest {
            number: pr.number,
            sha: pr.head.sha,
            body: pr.body,
        })
    }

    async fn update_pr(&self, req: UpdatePrRequest) -> Result<()> {
        let data = UpdatePullBody {
            title: req.title,
            body: req.body,
        };
        let pulls_url = self
            .base_url
            .join(format!("pulls/{}", req.pr_number).as_str())?;
        let request = self.client.patch(pulls_url).json(&data).build()?;
        let response = self.client.execute(request).await?;
        response.error_for_status()?;
        Ok(())
    }

    async fn replace_pr_labels(&self, req: PrLabelsRequest) -> Result<()> {
        let all_labels = self.get_all_labels().await?;

        let mut labels = vec![];

        for name in req.labels {
            if let Some(label) = all_labels.iter().find(|l| l.name == name) {
                labels.push(label.id);
            } else {
                let label = self.create_label(name).await?;
                labels.push(label.id);
            }
        }

        let data = UpdatePullLabels { labels };

        let labels_url = self
            .base_url
            .join(format!("issues/{}/labels", req.pr_number).as_str())?;

        let request = self.client.put(labels_url).json(&data).build()?;
        let response = self.client.execute(request).await?;
        response.error_for_status()?;

        Ok(())
    }

    async fn create_release(&self, req: CreateReleaseRequest) -> Result<()> {
        let data = CreateRelease {
            tag_name: req.tag.clone(),
            target_commitish: req.sha,
            name: req.tag,
            body: req.notes,
            draft: false,
            prerelease: req.prerelease,
        };

        let releases_url = self.base_url.join("releases")?;
        let request = self.client.post(releases_url).json(&data).build()?;
        let response = self.client.execute(request).await?;
        response.error_for_status()?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Scheme;
    use reqwest::header::{HeaderMap, HeaderValue};
    use secrecy::SecretString;
    use wiremock::matchers::{method, path, path_regex, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    const COMMIT_SHA: &str = "abc123def456";

    fn pr_route() -> String {
        format!("/api/v1/repos/foo/bar/commits/{COMMIT_SHA}/pull")
    }

    /// A merged PR body whose `id`/`url` deliberately differ from
    /// `number`/`html_url`, so reading the wrong field of either pair fails.
    fn merged_pr_body(base_ref: &str) -> serde_json::Value {
        serde_json::json!({
            "id": 987654,
            "number": 42,
            "url": "https://gitea.example.com/api/v1/repos/foo/bar/pulls/42",
            "html_url": "https://gitea.example.com/foo/bar/pulls/42",
            "merged": true,
            "base": { "ref": base_ref },
        })
    }

    async fn mount_pr(server: &MockServer, body: serde_json::Value) {
        Mock::given(method("GET"))
            .and(path(pr_route()))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
            .expect(1)
            .mount(server)
            .await;
    }

    /// Mocks `GET pulls/{pr_number}/commits`, called after a successful
    /// `.../pull` lookup to prime `pr_commit_cache` for the PR's other
    /// commits.
    async fn mount_pull_commits(
        server: &MockServer,
        pr_number: u64,
        shas: &[&str],
    ) {
        let body: Vec<serde_json::Value> = shas
            .iter()
            .map(|sha| serde_json::json!({ "sha": sha }))
            .collect();
        Mock::given(method("GET"))
            .and(path(format!(
                "/api/v1/repos/foo/bar/pulls/{pr_number}/commits"
            )))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(body)
                    .insert_header("x-hasmore", "false"),
            )
            .mount(server)
            .await;
    }

    /// Build a [`RepoUrl`] pointing at `server` with the given owner/name.
    fn make_repo_url(server: &MockServer, owner: &str, name: &str) -> RepoUrl {
        let uri = server.uri();
        let parsed = url::Url::parse(&uri).expect("mock server uri is valid");
        let host = parsed.host_str().unwrap_or("127.0.0.1").to_string();
        let port = parsed.port();
        RepoUrl {
            scheme: Scheme::Http,
            host,
            owner: owner.to_string(),
            name: name.to_string(),
            path: format!("/{owner}/{name}"),
            port,
            token: None,
        }
    }

    /// Construct a `Gitea` instance pointed at `server`.
    ///
    /// Mounts the repo-metadata mock (required by `Gitea::new`) before
    /// calling the constructor. The caller is responsible for mounting
    /// any additional mocks.
    async fn make_gitea(server: &MockServer, owner: &str, name: &str) -> Gitea {
        let repo_path = format!("/api/v1/repos/{owner}/{name}/");
        Mock::given(method("GET"))
            .and(path(&repo_path))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(
                    serde_json::json!({"default_branch": "main"}),
                ),
            )
            .mount(server)
            .await;

        let url = make_repo_url(server, owner, name);
        Gitea::new(url, Some(SecretString::from("dummy-token")), None)
            .await
            .unwrap()
    }

    #[tokio::test]
    async fn pending_label_exists_returns_false_when_no_pending_labels_exist() {
        let server = MockServer::start().await;
        let gitea = make_gitea(&server, "foo", "bar").await;

        Mock::given(method("GET"))
            .and(path("/api/v1/repos/foo/bar/labels"))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                serde_json::json!([
                    {
                        "id": 1,
                        "name": "releasaurus::tagged",
                        "color": "a47dab",
                        "description": "",
                        "exclusive": false,
                        "is_archived": false
                    }
                ]),
            ))
            .mount(&server)
            .await;

        let exists = gitea.pending_label_exists().await.unwrap();

        assert!(!exists, "expected false when no pending labels exist");
    }

    #[tokio::test]
    async fn get_merged_release_pr_skips_query_when_no_pending_labels_exist() {
        let server = MockServer::start().await;
        let gitea = make_gitea(&server, "foo", "bar").await;

        Mock::given(method("GET"))
            .and(path("/api/v1/repos/foo/bar/labels"))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                serde_json::json!([
                    {
                        "id": 1,
                        "name": "releasaurus::tagged",
                        "color": "a47dab",
                        "description": "",
                        "exclusive": false,
                        "is_archived": false
                    }
                ]),
            ))
            .mount(&server)
            .await;

        // The /issues endpoint must never be called when there are no
        // pending labels to filter on.
        Mock::given(method("GET"))
            .and(path("/api/v1/repos/foo/bar/issues"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!([])),
            )
            .expect(0)
            .mount(&server)
            .await;

        let req = GetPrRequest {
            head_branch: "release-branch".to_string(),
            base_branch: "main".to_string(),
        };

        let result = gitea.get_merged_release_pr(req).await.unwrap();

        assert!(
            result.is_none(),
            "expected None when no pending labels exist"
        );
    }

    #[tokio::test]
    async fn pending_label_exists_returns_true_when_label_exists() {
        let server = MockServer::start().await;
        let gitea = make_gitea(&server, "foo", "bar").await;

        Mock::given(method("GET"))
            .and(path("/api/v1/repos/foo/bar/labels"))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                serde_json::json!([
                    {
                        "id": 2,
                        "name": PENDING_LABEL,
                        "color": "a47dab",
                        "description": "",
                        "exclusive": false,
                        "is_archived": false
                    }
                ]),
            ))
            .mount(&server)
            .await;

        let exists = gitea.pending_label_exists().await.unwrap();

        assert!(exists, "expected pending_label_exists to return true");
    }

    #[tokio::test]
    async fn get_merged_pull_request_for_commit_returns_number_and_html_url() {
        let server = MockServer::start().await;
        let gitea = make_gitea(&server, "foo", "bar").await;
        mount_pr(&server, merged_pr_body("main")).await;
        mount_pull_commits(&server, 42, &[COMMIT_SHA]).await;

        let pr = gitea
            .get_merged_pull_request_for_commit(COMMIT_SHA, Some("main".into()))
            .await
            .unwrap()
            .expect("expected a PR for the commit");

        // `number`, not the instance-global `id`.
        assert_eq!(pr.id, "42");
        // `html_url`, not the `/api/v1/` URL.
        assert_eq!(pr.link, "https://gitea.example.com/foo/bar/pulls/42");
    }

    #[tokio::test]
    async fn get_merged_pull_request_for_commit_falls_back_to_default_branch() {
        let server = MockServer::start().await;
        let gitea = make_gitea(&server, "foo", "bar").await;
        // `make_gitea` reports `main` as the default branch.
        mount_pr(&server, merged_pr_body("main")).await;
        mount_pull_commits(&server, 42, &[COMMIT_SHA]).await;

        let pr = gitea
            .get_merged_pull_request_for_commit(COMMIT_SHA, None)
            .await
            .unwrap();

        assert!(pr.is_some(), "expected default branch to be used");
    }

    #[tokio::test]
    async fn get_merged_pull_request_for_commit_returns_none_when_not_found() {
        let server = MockServer::start().await;
        let gitea = make_gitea(&server, "foo", "bar").await;

        Mock::given(method("GET"))
            .and(path(pr_route()))
            .respond_with(ResponseTemplate::new(404))
            .mount(&server)
            .await;

        let pr = gitea
            .get_merged_pull_request_for_commit(COMMIT_SHA, Some("main".into()))
            .await
            .unwrap();

        assert!(pr.is_none(), "expected None for a commit with no PR");
    }

    #[tokio::test]
    async fn get_merged_pull_request_for_commit_returns_none_when_unmerged() {
        let server = MockServer::start().await;
        let gitea = make_gitea(&server, "foo", "bar").await;

        let mut body = merged_pr_body("main");
        body["merged"] = serde_json::json!(false);
        mount_pr(&server, body).await;

        let pr = gitea
            .get_merged_pull_request_for_commit(COMMIT_SHA, Some("main".into()))
            .await
            .unwrap();

        assert!(pr.is_none(), "expected None for an unmerged PR");
    }

    #[tokio::test]
    async fn get_merged_pull_request_for_commit_returns_none_on_other_branch() {
        let server = MockServer::start().await;
        let gitea = make_gitea(&server, "foo", "bar").await;
        mount_pr(&server, merged_pr_body("develop")).await;

        let pr = gitea
            .get_merged_pull_request_for_commit(COMMIT_SHA, Some("main".into()))
            .await
            .unwrap();

        assert!(pr.is_none(), "expected None for a PR onto another branch");
    }

    #[tokio::test]
    async fn get_merged_pull_request_for_commit_errors_on_server_error() {
        // The manager downgrades this to a warning, but the forge itself must
        // surface it rather than reporting "no PR".
        let server = MockServer::start().await;
        let gitea = make_gitea(&server, "foo", "bar").await;

        Mock::given(method("GET"))
            .and(path(pr_route()))
            .respond_with(ResponseTemplate::new(500))
            .mount(&server)
            .await;

        let result = gitea
            .get_merged_pull_request_for_commit(COMMIT_SHA, Some("main".into()))
            .await;

        assert!(matches!(result, Err(super::Error::NetworkError(_))));
    }

    #[tokio::test]
    async fn get_merged_pull_request_for_commit_resolves_sub_commit() {
        const MERGE_SHA: &str = "merge0000000";
        const SUB_SHA: &str = "sub00000000";

        let server = MockServer::start().await;
        let gitea = make_gitea(&server, "foo", "bar").await;

        Mock::given(method("GET"))
            .and(path(format!(
                "/api/v1/repos/foo/bar/commits/{MERGE_SHA}/pull"
            )))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(merged_pr_body("main")),
            )
            .expect(1)
            .mount(&server)
            .await;

        mount_pull_commits(&server, 42, &[MERGE_SHA, SUB_SHA]).await;

        // The sub-commit's own `.../pull` endpoint must never be hit: the
        // fix propagates the PR from the merge commit's lookup instead.
        Mock::given(method("GET"))
            .and(path(format!(
                "/api/v1/repos/foo/bar/commits/{SUB_SHA}/pull"
            )))
            .respond_with(ResponseTemplate::new(404))
            .expect(0)
            .mount(&server)
            .await;

        let merge_pr = gitea
            .get_merged_pull_request_for_commit(MERGE_SHA, Some("main".into()))
            .await
            .unwrap()
            .expect("expected a PR for the merge commit");

        let sub_pr = gitea
            .get_merged_pull_request_for_commit(SUB_SHA, Some("main".into()))
            .await
            .unwrap()
            .expect("expected the sub-commit to resolve via the cache");

        assert_eq!(merge_pr.id, sub_pr.id);
        assert_eq!(merge_pr.link, sub_pr.link);
    }

    #[tokio::test]
    async fn get_latest_tags_for_prefix_follows_link_header_without_x_hasmore()
    {
        let server = MockServer::start().await;
        let gitea = make_gitea(&server, "foo", "bar").await;
        let next = format!(
            "<{}/api/v1/repos/foo/bar/tags?limit=50&page=2>; rel=\"next\"",
            server.uri()
        );

        // Forgejo sends a Link header but no x-hasmore on the tags endpoint.
        Mock::given(method("GET"))
            .and(path("/api/v1/repos/foo/bar/tags"))
            .and(query_param("page", "1"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!([
                        {
                            "name": "other-v1.0.0",
                            "commit": {
                                "sha": "aaa",
                                "created": "2026-01-02T00:00:00Z"
                            }
                        }
                    ]))
                    .insert_header("link", next.as_str()),
            )
            .expect(1)
            .mount(&server)
            .await;

        Mock::given(method("GET"))
            .and(path("/api/v1/repos/foo/bar/tags"))
            .and(query_param("page", "2"))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                serde_json::json!([
                    {
                        "name": "pkg-v0.2.0",
                        "commit": {
                            "sha": "bbb",
                            "created": "2026-01-01T00:00:00Z"
                        }
                    }
                ]),
            ))
            .expect(1)
            .mount(&server)
            .await;

        Mock::given(method("GET"))
            .and(path_regex(r"^/api/v1/repos/foo/bar/compare/.+$"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!({ "total_commits": 0 })),
            )
            .mount(&server)
            .await;

        let tags = gitea
            .get_latest_tags_for_prefix(
                "pkg-v",
                "main",
                &VersionType::Semantic,
                None,
            )
            .await
            .unwrap();

        assert_eq!(tags.len(), 1, "expected the tag on the second page");
        assert_eq!(tags[0].name, "pkg-v0.2.0");
    }

    #[test]
    fn has_next_page_reads_x_hasmore_and_link_headers() {
        let next = "<https://x/tags?page=2>; rel=\"next\"";
        let last_page = "<https://x/tags?page=1>; rel=\"first\",\
            <https://x/tags?page=1>; rel=\"prev\"";
        let cases: &[(&[(&str, &str)], bool)] = &[
            // either header alone signals another page
            (&[("x-hasmore", "true")], true),
            (&[("link", next)], true),
            (&[("x-hasmore", "false"), ("link", next)], true),
            // no next page: headers absent, false, or link lacks rel="next"
            (&[], false),
            (&[("x-hasmore", "false")], false),
            (&[("link", last_page)], false),
        ];

        for (pairs, expected) in cases {
            let mut headers = HeaderMap::new();
            for (name, value) in pairs.iter() {
                headers.insert(*name, HeaderValue::from_str(value).unwrap());
            }
            assert_eq!(has_next_page(&headers), *expected, "{pairs:?}");
        }
    }

    #[tokio::test]
    async fn pending_label_exists_follows_link_header_to_second_page() {
        let server = MockServer::start().await;
        let gitea = make_gitea(&server, "foo", "bar").await;
        let next = format!(
            "<{}/api/v1/repos/foo/bar/labels?limit=50&page=2>; rel=\"next\"",
            server.uri()
        );

        Mock::given(method("GET"))
            .and(path("/api/v1/repos/foo/bar/labels"))
            .and(query_param("page", "1"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!([
                        {
                            "id": 1,
                            "name": "bug",
                            "color": "ff0000",
                            "description": "",
                            "exclusive": false,
                            "is_archived": false
                        }
                    ]))
                    .insert_header("link", next.as_str()),
            )
            .expect(1)
            .mount(&server)
            .await;

        Mock::given(method("GET"))
            .and(path("/api/v1/repos/foo/bar/labels"))
            .and(query_param("page", "2"))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                serde_json::json!([
                    {
                        "id": 2,
                        "name": PENDING_LABEL,
                        "color": "a47dab",
                        "description": "",
                        "exclusive": false,
                        "is_archived": false
                    }
                ]),
            ))
            .expect(1)
            .mount(&server)
            .await;

        let exists = gitea.pending_label_exists().await.unwrap();

        assert!(exists, "expected the pending label on the second page");
    }

    async fn mount_tag(server: &MockServer, tag: &str) {
        Mock::given(method("GET"))
            .and(path(format!("/api/v1/repos/foo/bar/tags/{tag}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                serde_json::json!({
                    "name": tag,
                    "commit": {
                        "created": "2026-01-01T00:00:00Z",
                        "sha": "commit-sha",
                    },
                }),
            ))
            .mount(server)
            .await;
    }

    async fn mount_release(
        server: &MockServer,
        encoded_tag: &str,
        response: ResponseTemplate,
    ) {
        Mock::given(method("GET"))
            .and(path(format!(
                "/api/v1/repos/foo/bar/releases/tags/{encoded_tag}"
            )))
            .respond_with(response)
            .mount(server)
            .await;
    }

    fn release_json(draft: bool) -> serde_json::Value {
        serde_json::json!({ "body": "the notes", "draft": draft })
    }

    #[tokio::test]
    async fn get_release_returns_the_release() {
        let server = MockServer::start().await;
        let gitea = make_gitea(&server, "foo", "bar").await;
        mount_tag(&server, "v1.0.0").await;
        mount_release(
            &server,
            "v1.0.0",
            ResponseTemplate::new(200).set_body_json(release_json(false)),
        )
        .await;

        let release = gitea.get_release("v1.0.0").await.unwrap().unwrap();

        assert_eq!(release.notes, "the notes");
        assert_eq!(release.sha, "commit-sha");
    }

    #[tokio::test]
    async fn get_release_returns_none_for_a_draft() {
        let server = MockServer::start().await;
        let gitea = make_gitea(&server, "foo", "bar").await;
        mount_tag(&server, "v1.0.0").await;
        mount_release(
            &server,
            "v1.0.0",
            ResponseTemplate::new(200).set_body_json(release_json(true)),
        )
        .await;

        let release = gitea.get_release("v1.0.0").await.unwrap();

        assert!(release.is_none());
    }

    #[tokio::test]
    async fn get_release_returns_none_when_the_release_does_not_exist() {
        let server = MockServer::start().await;
        let gitea = make_gitea(&server, "foo", "bar").await;
        mount_tag(&server, "v1.0.0").await;
        mount_release(&server, "v1.0.0", ResponseTemplate::new(404)).await;

        let release = gitea.get_release("v1.0.0").await.unwrap();

        assert!(release.is_none());
    }

    #[tokio::test]
    async fn get_release_errors_when_the_lookup_is_refused() {
        let server = MockServer::start().await;
        let gitea = make_gitea(&server, "foo", "bar").await;
        mount_tag(&server, "v1.0.0").await;
        mount_release(&server, "v1.0.0", ResponseTemplate::new(403)).await;

        let result = gitea.get_release("v1.0.0").await;

        assert!(matches!(result, Err(Error::AuthenticationError(_))));
    }

    #[tokio::test]
    async fn get_release_finds_tags_containing_a_slash() {
        let server = MockServer::start().await;
        let gitea = make_gitea(&server, "foo", "bar").await;
        mount_tag(&server, "scope/pkg-v1.0.0").await;
        mount_release(
            &server,
            "scope%2Fpkg-v1.0.0",
            ResponseTemplate::new(200).set_body_json(release_json(false)),
        )
        .await;

        let release = gitea
            .get_release("scope/pkg-v1.0.0")
            .await
            .unwrap()
            .unwrap();

        assert_eq!(release.notes, "the notes");
    }

    #[tokio::test]
    async fn get_release_returns_none_when_the_tag_does_not_exist() {
        let server = MockServer::start().await;
        let gitea = make_gitea(&server, "foo", "bar").await;
        Mock::given(method("GET"))
            .and(path("/api/v1/repos/foo/bar/tags/v1.0.0"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&server)
            .await;

        let release = gitea.get_release("v1.0.0").await.unwrap();

        assert!(release.is_none());
    }
}
