//! Implements the Forge trait for Github
use crate::{
    config::{
        DEFAULT_LABEL_COLOR, DEFAULT_PAGE_SIZE, GITHUB_CONFIG_DIR,
        PENDING_LABEL, RepoUrl, TokenVar, resolve_token,
    },
    github::{
        graphql::{
            SHA_DATE_QUERY, ShaDateQueryVariables, StartCommitResult,
            TAG_SEARCH_QUERY, TagSearchQueryVariables, TagSearchResult,
        },
        types::{
            GithubCommitPR, GithubTagResponse, GithubTree, GithubTreeEntry,
            TAG_OBJECT_TYPE, TREE_BLOB_MODE, TREE_BLOB_TYPE, Tree,
        },
    },
    request::{
        Commit, CreatePrRequest, CreateReleaseRequest, GetFileContentRequest,
        GetPrRequest, PrLabelsRequest, PullRequest, ReleaseResponse,
        ResolvedCreateCommitRequest, ResolvedCreateReleaseBranchRequest,
        ResolvedFileChange, TagResponse, UpdatePrRequest,
    },
    result::{Error, Result},
    traits::Forge,
};
use async_trait::async_trait;
use chrono::DateTime;
use futures_util::TryStreamExt;
use octocrab::{
    Octocrab,
    models::repos::{Object, RepoCommit},
    params::{self, repos::Reference},
};
use releasaurus_config::{
    repository::{
        DEFAULT_COMMIT_SEARCH_DEPTH, DEFAULT_TAG_SEARCH_DEPTH, GitUserConfig,
    },
    versioning::VersionType,
};
use releasaurus_types::{ForgeCommit, ForgeCommitPR, Tag, TagVersion};
use reqwest::StatusCode;
use secrecy::{ExposeSecret, SecretString};
use tokio::pin;
use url::Url;

mod graphql;
mod types;

/// GitHub forge implementation using Octocrab for API interactions with
/// commit history, tags, PRs, and releases.
pub struct Github {
    url: RepoUrl,
    commit_search_depth: usize,
    tag_search_depth: usize,
    git_user: Option<GitUserConfig>,
    base_uri: String,
    instance: Octocrab,
    default_branch: String,
    release_link_base_url: Url,
    compare_link_base_url: Url,
}

impl Github {
    /// Create GitHub client with personal access token authentication and API
    /// base URL configuration.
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
            vec![TokenVar::ReleasaurusGithub, TokenVar::Github],
        )?;

        let link_base_url = url.link_base_url();

        let release_link_base_url = Url::parse(&format!(
            "{}/{}/{}/releases/tag/",
            link_base_url, url.owner, url.name
        ))?;

        let compare_link_base_url = Url::parse(&format!(
            "{}/{}/{}/compare/",
            link_base_url, url.owner, url.name
        ))?;

        let base_uri = format!("{}://api.{}", url.scheme, url.host);

        let builder = Octocrab::builder()
            .personal_token(token.expose_secret().to_owned())
            .base_uri(base_uri.clone())?;

        let instance = builder.build()?;

        let repo = instance.repos(&url.owner, &url.name).get().await?;
        let err_msg = format!(
            "failed to find default branch for github repo: {}",
            url.path
        );
        let default_branch = repo.default_branch.ok_or(Error::api(err_msg))?;

        Ok(Self {
            url,
            commit_search_depth: DEFAULT_COMMIT_SEARCH_DEPTH,
            tag_search_depth: DEFAULT_TAG_SEARCH_DEPTH,
            git_user: None,
            base_uri,
            instance,
            default_branch,
            release_link_base_url,
            compare_link_base_url,
        })
    }

    async fn create_tree(&self, tree: GithubTree) -> Result<Tree> {
        let endpoint = format!(
            "{}/repos/{}/{}/git/trees",
            self.base_uri, self.url.owner, self.url.name
        );

        let body = serde_json::json!(tree);

        log::info!("creating tree starting from: {}", tree.base_tree);

        let tree: Tree = self.instance.post(endpoint, Some(&body)).await?;

        log::info!("created new tree: {}", tree.sha);

        Ok(tree)
    }

    async fn get_tree_entries(
        &self,
        file_changes: &[ResolvedFileChange],
    ) -> Result<Vec<GithubTreeEntry>> {
        let mut entries: Vec<GithubTreeEntry> = vec![];

        for change in file_changes {
            entries.push(GithubTreeEntry {
                path: change.repo_path.clone(),
                mode: TREE_BLOB_MODE.into(),
                kind: TREE_BLOB_TYPE.into(),
                content: change.full_content.clone(),
            });
        }

        Ok(entries)
    }

    async fn create_tree_commit(
        &self,
        message: &str,
        parent_sha: &str,
        tree_sha: &str,
    ) -> Result<Commit> {
        let endpoint = format!(
            "{}/repos/{}/{}/git/commits",
            self.base_uri, self.url.owner, self.url.name
        );

        let parents = serde_json::json!(vec![parent_sha.to_string()]);

        let mut body = serde_json::json!({
          "message": message.to_string(),
          "tree": tree_sha.to_string(),
          "parents": parents,
        });

        if let Some(git_user) = self.git_user.as_ref()
            && let serde_json::Value::Object(ref mut map) = body
        {
            map.insert(
                "author".into(),
                serde_json::json!({
                  "name": git_user.name.clone(),
                  "email": git_user.email.clone(),
                }),
            );
        }

        let commit: Commit = self.instance.post(endpoint, Some(&body)).await?;

        Ok(commit)
    }

    /// Returns true if `tag_sha` is an ancestor of `branch` (i.e., the
    /// branch has the tag in its history). Uses the GitHub compare API:
    /// `ahead_by == 0` when base=branch, head=tag means the tag has no
    /// commits that the branch doesn't, so the tag is fully contained
    /// within the branch's history.
    async fn is_tag_ancestor_of_branch(
        &self,
        tag_sha: &str,
        branch: &str,
    ) -> Result<bool> {
        let endpoint = format!(
            "{}/repos/{}/{}/compare/{}...{}",
            self.base_uri, self.url.owner, self.url.name, branch, tag_sha,
        );
        let result: serde_json::Value =
            self.instance.get(endpoint, None::<&()>).await?;
        Ok(result["ahead_by"].as_u64() == Some(0))
    }
}

#[async_trait]
impl Forge for Github {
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
        &[GITHUB_CONFIG_DIR]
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
        let result = if let Some(branch) = req.branch {
            self.instance
                .repos(&self.url.owner, &self.url.name)
                .get_content()
                .path(&req.path)
                .r#ref(branch)
                .send()
                .await
        } else {
            self.instance
                .repos(&self.url.owner, &self.url.name)
                .get_content()
                .path(&req.path)
                .send()
                .await
        };

        match result {
            Err(octocrab::Error::GitHub { source, backtrace }) => {
                if source.status_code == StatusCode::NOT_FOUND {
                    Ok(None)
                } else {
                    let msg = format!(
                        "error getting contents for path: {}, status: {}, backtrace: {backtrace}",
                        req.path, source.status_code
                    );
                    Err(Error::api(msg))
                }
            }
            Err(err) => {
                let msg = format!(
                    "encountered error getting file contents for path: {}: {err}",
                    req.path
                );
                Err(Error::api(msg))
            }
            Ok(mut data) => {
                let items = data.take_items();

                if items.is_empty() {
                    return Ok(None);
                }

                if let Some(content) = items[0].decoded_content() {
                    Ok(Some(content))
                } else {
                    Err(Error::api(format!(
                        "failed to decode file content for path: {}",
                        req.path
                    )))
                }
            }
        }
    }

    async fn get_release(&self, tag: &str) -> Result<Option<ReleaseResponse>> {
        let Some(TagResponse { sha, .. }) = self.get_tag(tag).await? else {
            return Ok(None);
        };

        let release = self
            .instance
            .repos(&self.url.owner, &self.url.name)
            .releases()
            .get_by_tag(tag)
            .await;

        match release {
            Ok(release) => Ok(Some(ReleaseResponse {
                tag: tag.to_string(),
                sha,
                notes: release.body.unwrap_or_default(),
            })),
            Err(octocrab::Error::GitHub { source, .. })
                if source.status_code == StatusCode::NOT_FOUND =>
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
        let mut cursor = None;
        let mut has_next_page = true;
        let mut count = 0;
        let mut tags = vec![];

        while has_next_page {
            let vars = TagSearchQueryVariables {
                owner: self.url.owner.clone(),
                repo: self.url.name.clone(),
                first: DEFAULT_PAGE_SIZE.into(),
                cursor: cursor.clone(),
            };

            let json = serde_json::json!({
              "query": TAG_SEARCH_QUERY,
              "variables": vars,
            });

            let result: TagSearchResult = self.instance.graphql(&json).await?;
            cursor = result.repository.refs.page_info.end_cursor;
            has_next_page = result.repository.refs.page_info.has_next_page;

            for tag in result.repository.refs.nodes.into_iter() {
                if count >= self.tag_search_depth {
                    has_next_page = false;
                    break;
                }

                count += 1;

                if let Some(stripped) = tag.name.strip_prefix(prefix)
                    && let Ok(ver) = TagVersion::parse(stripped, version_type)
                {
                    let sha = tag
                        .target
                        .target
                        .as_ref()
                        .map(|t| t.oid.clone())
                        .unwrap_or(tag.target.oid.clone());

                    // Reached the starting SHA (e.g. last stable tag):
                    // stop paging entirely, not just this page. Tag
                    // ordering from the API is not guaranteed, so this is
                    // a best-effort bound; downstream callers re-sort and
                    // filter by SHA membership.
                    if let Some(start) = starting_sha.as_ref()
                        && sha == *start
                    {
                        has_next_page = false;
                        break;
                    }

                    if self.is_tag_ancestor_of_branch(&sha, branch).await? {
                        let committed_date =
                            tag.target.committed_date.unwrap_or(
                                tag.target
                                    .target
                                    .as_ref()
                                    .map(|t| t.committed_date.clone())
                                    .unwrap_or_default(),
                            );
                        tags.push(Tag {
                            name: tag.name,
                            version: ver,
                            sha,
                            timestamp: DateTime::parse_from_rfc3339(
                                &committed_date,
                            )
                            .map(|t| t.timestamp())
                            .ok(),
                        });
                    }
                }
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

        let stream = if let Some(sha) = sha.clone() {
            let vars = ShaDateQueryVariables {
                owner: self.url.owner.clone(),
                repo: self.url.name.clone(),
                sha,
            };

            let json = serde_json::json!({
              "query": SHA_DATE_QUERY,
              "variables": vars,
            });

            let result: StartCommitResult =
                self.instance.graphql(&json).await?;

            let created = result.repository.start_commit.committed_date;
            let since = created.parse().map_err(|err| {
                Error::api(format!("invalid commit date '{created}': {err}"))
            })?;

            self.instance
                .repos(&self.url.owner, &self.url.name)
                .list_commits()
                .since(since)
                .sha(&branch)
                .per_page(DEFAULT_PAGE_SIZE)
                .send()
                .await?
                .into_stream(&self.instance)
        } else {
            self.instance
                .repos(&self.url.owner, &self.url.name)
                .list_commits()
                .sha(&branch)
                .per_page(DEFAULT_PAGE_SIZE)
                .send()
                .await?
                .into_stream(&self.instance)
        };

        pin!(stream);

        let mut count = 0;
        let mut commits = vec![];

        while let Some(thin_commit) = stream.try_next().await? {
            if sha.is_none() && count >= self.commit_search_depth {
                return Ok(commits);
            }

            // stop if we've reached target sha
            if let Some(target_sha) = sha.as_deref()
                && thin_commit.sha == target_sha
            {
                return Ok(commits);
            }

            count += 1;

            log::debug!(
                "backfilling file list for commit: {}",
                thin_commit.sha
            );

            let route = format!(
                "/repos/{}/{}/commits/{}",
                self.url.owner, self.url.name, thin_commit.sha
            );

            let commit = self
                .instance
                .get::<RepoCommit, String, Option<Vec<String>>>(route, None)
                .await?;

            let mut files = vec![];

            if let Some(diffs) = commit.files.clone() {
                files.extend(diffs.iter().map(|d| d.filename.clone()))
            }

            let mut author_name = "".to_string();
            let mut author_email = "".to_string();
            let mut timestamp = 0;

            if let Some(author) = commit.commit.author {
                author_name = author.name;

                if let Some(email) = author.email {
                    author_email = email;
                }
            }

            // Use the date from time it was committed to target branch
            // not when it was authored
            if let Some(committer) = commit.commit.committer
                && let Some(date) = committer.date
            {
                timestamp = date.as_second();
            }

            let sha = commit.sha.clone();

            let short_sha = sha.chars().take(8).collect();

            commits.push(ForgeCommit {
                id: sha,
                short_id: short_sha,
                link: commit.html_url,
                pr: None,
                author_name,
                author_email,
                merge_commit: commit.parents.len() > 1,
                message: commit.commit.message,
                timestamp,
                files,
            });
        }

        Ok(commits)
    }

    async fn get_merged_pull_request_for_commit(
        &self,
        commit_sha: &str,
        branch: Option<String>,
    ) -> Result<Option<ForgeCommitPR>> {
        let branch = branch.as_deref().unwrap_or(&self.default_branch);

        let route = format!(
            "/repos/{}/{}/commits/{commit_sha}/pulls",
            self.url.owner, self.url.name
        );

        let prs = self
            .instance
            .get::<Vec<GithubCommitPR>, String, Option<Vec<String>>>(
                route, None,
            )
            .await?;

        if let Some(pr) = prs.into_iter().find(|pr| {
            pr.base.reference == branch
                && pr.state == "closed"
                && pr.merged_at.is_some()
        }) {
            Ok(Some(ForgeCommitPR {
                id: pr.number.to_string(),
                link: pr.html_url,
            }))
        } else {
            Ok(None)
        }
    }

    async fn create_release_branch(
        &self,
        req: ResolvedCreateReleaseBranchRequest,
    ) -> Result<Commit> {
        let r#ref = self
            .instance
            .repos(&self.url.owner, &self.url.name)
            .get_ref(&params::repos::Reference::Branch(req.base_branch.clone()))
            .await?;

        let starting_sha: String = match r#ref.object {
            Object::Commit { sha, .. } => sha,
            _ => {
                return Err(Error::api(format!(
                    "failed to find HEAD for base branch: {}",
                    req.base_branch
                )));
            }
        };

        let entries = self.get_tree_entries(&req.file_changes).await?;

        let tree = self
            .create_tree(GithubTree {
                base_tree: starting_sha.clone(),
                tree: entries,
            })
            .await?;

        let commit = self
            .create_tree_commit(&req.message, &starting_sha, &tree.sha)
            .await?;

        let target_ref = self
            .instance
            .repos(&self.url.owner, &self.url.name)
            .get_ref(&params::repos::Reference::Branch(
                req.release_branch.clone(),
            ))
            .await;

        if target_ref.is_ok() {
            let endpoint = format!(
                "{}/repos/{}/{}/git/refs/heads/{}",
                self.base_uri,
                self.url.owner,
                self.url.name,
                req.release_branch
            );
            let _: serde_json::Value = self
                .instance
                .patch(
                    endpoint,
                    Some(&serde_json::json!({
                      "sha": commit.sha,
                      "force": true
                    })),
                )
                .await?;

            return Ok(commit);
        }

        self.instance
            .repos(&self.url.owner, &self.url.name)
            .create_ref(
                &params::repos::Reference::Branch(req.release_branch),
                commit.sha.clone(),
            )
            .await?;

        Ok(commit)
    }

    async fn create_commit(
        &self,
        req: ResolvedCreateCommitRequest,
    ) -> Result<Commit> {
        let base_ref = self
            .instance
            .repos(&self.url.owner, &self.url.name)
            .get_ref(&params::repos::Reference::Branch(
                req.target_branch.clone(),
            ))
            .await?;

        let starting_sha: String = match base_ref.object {
            Object::Commit { sha, .. } => sha,
            _ => {
                return Err(Error::api(format!(
                    "failed to find HEAD for base branch: {}",
                    req.target_branch
                )));
            }
        };

        let entries = self.get_tree_entries(&req.file_changes).await?;

        let tree = self
            .create_tree(GithubTree {
                base_tree: starting_sha.clone(),
                tree: entries,
            })
            .await?;

        let commit = self
            .create_tree_commit(&req.message, &starting_sha, &tree.sha)
            .await?;

        let endpoint = format!(
            "{}/repos/{}/{}/git/refs/heads/{}",
            self.base_uri, self.url.owner, self.url.name, req.target_branch
        );

        let _: serde_json::Value = self
            .instance
            .patch(
                endpoint,
                Some(&serde_json::json!({
                  "sha": commit.sha,
                })),
            )
            .await?;

        return Ok(commit);
    }

    async fn tag_commit(&self, tag_name: &str, sha: &str) -> Result<()> {
        self.instance
            .repos(&self.url.owner, &self.url.name)
            .create_ref(&Reference::Tag(tag_name.to_string()), sha)
            .await?;

        Ok(())
    }

    async fn get_tag(&self, tag_name: &str) -> Result<Option<TagResponse>> {
        let endpoint = format!(
            "{}/repos/{}/{}/git/ref/tags/{tag_name}",
            self.base_uri, self.url.owner, self.url.name,
        );

        let response = self
            .instance
            .get::<GithubTagResponse, _, ()>(&endpoint, None::<&()>)
            .await;

        let mut object = match response {
            Ok(data) => data.object,
            Err(octocrab::Error::GitHub { source, .. })
                if source.status_code == StatusCode::NOT_FOUND =>
            {
                return Ok(None);
            }
            Err(err) => return Err(err.into()),
        };

        // An annotated tag's ref names a tag object, which can itself point
        // at another tag object, so follow them down to the commit.
        while object.kind == TAG_OBJECT_TYPE {
            let endpoint = format!(
                "{}/repos/{}/{}/git/tags/{}",
                self.base_uri, self.url.owner, self.url.name, object.sha
            );

            let data: GithubTagResponse =
                self.instance.get(&endpoint, None::<&()>).await?;

            object = data.object;
        }

        Ok(Some(TagResponse {
            tag: tag_name.to_string(),
            sha: object.sha,
        }))
    }

    async fn get_open_release_pr(
        &self,
        req: GetPrRequest,
    ) -> Result<Option<PullRequest>> {
        let stream = self
            .instance
            .pulls(&self.url.owner, &self.url.name)
            .list()
            .state(params::State::Open)
            .head(format!("{}:{}", self.url.owner, req.head_branch))
            .send()
            .await?
            .into_stream(&self.instance);

        pin!(stream);

        let mut found_prs = vec![];

        while let Some(pr) = stream.try_next().await? {
            if let Some(labels) = pr.labels
                && labels.iter().any(|l| l.name == PENDING_LABEL)
            {
                found_prs.push(PullRequest {
                    number: pr.number,
                    sha: pr.head.sha,
                    body: pr.body.unwrap_or_default(),
                });
            }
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
        let issues_handler =
            self.instance.issues(&self.url.owner, &self.url.name);

        let mut found_prs = vec![];

        let stream = issues_handler
            .list()
            .direction(params::Direction::Descending)
            .labels(&[PENDING_LABEL.into()])
            .state(params::State::Closed)
            .send()
            .await?
            .into_stream(&self.instance);

        pin!(stream);

        while let Some(issue) = stream.try_next().await? {
            let pr = self
                .instance
                .pulls(&self.url.owner, &self.url.name)
                .get(issue.number)
                .await?;

            if let Some(head_label) = pr.head.label
                && head_label
                    == format!("{}:{}", self.url.owner, req.head_branch)
            {
                if let Some(merged) = pr.merged
                    && !merged
                {
                    log::warn!(
                        "found unmerged closed pr {} with pending label: skipping",
                        pr.number
                    );
                    continue;
                }

                let sha = pr.merge_commit_sha.ok_or_else(|| {
                    Error::api("no merge_commit_sha found for pr")
                })?;

                found_prs.push(PullRequest {
                    number: pr.number,
                    sha,
                    body: pr.body.unwrap_or_default(),
                });
            }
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
        let pr = self
            .instance
            .pulls(&self.url.owner, &self.url.name)
            .create(req.title, req.head_branch, req.base_branch)
            .body(req.body)
            .send()
            .await?;

        Ok(PullRequest {
            number: pr.number,
            sha: pr.head.sha,
            body: pr.body.unwrap_or_default(),
        })
    }

    async fn update_pr(&self, req: UpdatePrRequest) -> Result<()> {
        self.instance
            .pulls(&self.url.owner, &self.url.name)
            .update(req.pr_number)
            .title(req.title)
            .body(req.body)
            .send()
            .await?;

        Ok(())
    }

    async fn replace_pr_labels(&self, req: PrLabelsRequest) -> Result<()> {
        let stream = self
            .instance
            .issues(&self.url.owner, &self.url.name)
            .list_labels_for_repo()
            .per_page(DEFAULT_PAGE_SIZE)
            .send()
            .await?
            .into_stream(&self.instance);

        pin!(stream);

        let mut all_labels = vec![];
        let mut labels = vec![];

        while let Some(label) = stream.try_next().await? {
            all_labels.push(label);
        }

        for name in req.labels {
            if let Some(label) = all_labels.iter().find(|l| l.name == name) {
                labels.push(label.name.clone())
            } else {
                let label = self
                    .instance
                    .issues(&self.url.owner, &self.url.name)
                    .create_label(name, DEFAULT_LABEL_COLOR, "")
                    .await?;
                labels.push(label.name);
            }
        }

        self.instance
            .issues(&self.url.owner, &self.url.name)
            .replace_all_labels(req.pr_number, &labels)
            .await?;

        Ok(())
    }

    async fn create_release(&self, req: CreateReleaseRequest) -> Result<()> {
        self.instance
            .repos(&self.url.owner, &self.url.name)
            .releases()
            .create(&req.tag)
            .name(&req.tag)
            .body(&req.notes)
            .target_commitish(&req.sha)
            .draft(false)
            .prerelease(req.prerelease)
            .send()
            .await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Scheme;
    use wiremock::matchers::{method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    const REPO_ROUTE: &str = "/repos/foo/bar";

    /// Builds a `Github` against `server` without the repository lookup
    /// `Github::new` makes.
    fn make_github(server: &MockServer) -> Github {
        rustls::crypto::aws_lc_rs::default_provider()
            .install_default()
            .ok();

        let base_uri = server.uri();
        let instance = Octocrab::builder()
            .base_uri(base_uri.clone())
            .unwrap()
            .build()
            .unwrap();

        Github {
            url: RepoUrl {
                scheme: Scheme::Http,
                host: server.address().to_string(),
                owner: "foo".into(),
                name: "bar".into(),
                path: "/foo/bar".into(),
                port: None,
                token: None,
            },
            commit_search_depth: DEFAULT_COMMIT_SEARCH_DEPTH,
            tag_search_depth: DEFAULT_TAG_SEARCH_DEPTH,
            git_user: None,
            base_uri,
            instance,
            default_branch: "main".into(),
            release_link_base_url: Url::parse("http://x/releases/").unwrap(),
            compare_link_base_url: Url::parse("http://x/compare/").unwrap(),
        }
    }

    /// Mounts `route` with a response whose tag `object` is `kind` at `sha`,
    /// the shape shared by GitHub's ref and tag object endpoints.
    async fn mount_tag_object(
        server: &MockServer,
        route: &str,
        kind: &str,
        sha: &str,
    ) {
        Mock::given(method("GET"))
            .and(path(format!("{REPO_ROUTE}/git/{route}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                serde_json::json!({
                    "ref": "refs/tags/v1.0.0",
                    "node_id": "node",
                    "url": "http://x",
                    "object": { "type": kind, "sha": sha, "url": "http://x" },
                }),
            ))
            .mount(server)
            .await;
    }

    async fn mount_not_found(server: &MockServer, route: &str) {
        Mock::given(method("GET"))
            .and(path(format!("{REPO_ROUTE}/{route}")))
            .respond_with(
                ResponseTemplate::new(404).set_body_json(
                    serde_json::json!({ "message": "Not Found" }),
                ),
            )
            .mount(server)
            .await;
    }

    async fn mount_release(server: &MockServer) {
        Mock::given(method("GET"))
            .and(path(format!("{REPO_ROUTE}/releases/tags/v1.0.0")))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                serde_json::json!({
                    "url": "http://x",
                    "html_url": "http://x",
                    "assets_url": "http://x",
                    "upload_url": "http://x",
                    "id": 1,
                    "node_id": "node",
                    "tag_name": "v1.0.0",
                    "target_commitish": "main",
                    "draft": false,
                    "prerelease": false,
                    "body": "the notes",
                    "assets": [],
                }),
            ))
            .mount(server)
            .await;
    }

    async fn mount_start_commit_date(server: &MockServer, date: &str) {
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .respond_with(ResponseTemplate::new(200).set_body_json(
                serde_json::json!({
                    "data": {
                        "repository": {
                            "startCommit": { "committedDate": date },
                        },
                    },
                }),
            ))
            .mount(server)
            .await;
    }

    fn commit_json(
        sha: &str,
        authored: &str,
        committed: &str,
    ) -> serde_json::Value {
        serde_json::json!({
            "url": "http://x",
            "sha": sha,
            "node_id": "node",
            "html_url": "http://x",
            "comments_url": "http://x",
            "commit": {
                "url": "http://x",
                "author": {
                    "name": "Author",
                    "email": "author@example.com",
                    "date": authored,
                },
                "committer": {
                    "name": "Committer",
                    "email": "committer@example.com",
                    "date": committed,
                },
                "message": "feat: something new",
                "comment_count": 0,
                "tree": { "sha": "tree-sha", "url": "http://x" },
            },
            "author": null,
            "committer": null,
            "parents": [],
        })
    }

    #[tokio::test]
    async fn get_commits_returns_commits_made_since_the_starting_sha() {
        let start_date = "2026-10-05T12:00:00Z";
        let start = commit_json("start-sha", start_date, start_date);
        let new = commit_json(
            "new-sha",
            "2026-10-01T00:00:00Z",
            "2026-10-06T12:00:00Z",
        );

        let server = MockServer::start().await;
        mount_start_commit_date(&server, start_date).await;
        Mock::given(method("GET"))
            .and(path(format!("{REPO_ROUTE}/commits")))
            .and(query_param("since", start_date))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(serde_json::json!([new, start])),
            )
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path(format!("{REPO_ROUTE}/commits/new-sha")))
            .respond_with(ResponseTemplate::new(200).set_body_json(&new))
            .mount(&server)
            .await;

        let commits = make_github(&server)
            .get_commits(None, Some("start-sha".into()))
            .await
            .unwrap();

        assert_eq!(commits.len(), 1);
        assert_eq!(commits[0].id, "new-sha");
        // 2026-10-06T12:00:00Z, the committer date rather than the author's
        assert_eq!(commits[0].timestamp, 1_791_288_000);
    }

    #[tokio::test]
    async fn get_commits_errors_when_the_starting_date_is_malformed() {
        let server = MockServer::start().await;
        mount_start_commit_date(&server, "not-a-date").await;

        let result = make_github(&server)
            .get_commits(None, Some("start-sha".into()))
            .await;

        assert!(matches!(result, Err(Error::ApiError(_))));
    }

    #[tokio::test]
    async fn get_tag_returns_the_commit_of_a_lightweight_tag() {
        let server = MockServer::start().await;
        mount_tag_object(&server, "ref/tags/v1.0.0", "commit", "commit-sha")
            .await;

        let tag = make_github(&server)
            .get_tag("v1.0.0")
            .await
            .unwrap()
            .unwrap();

        assert_eq!(tag.tag, "v1.0.0");
        assert_eq!(tag.sha, "commit-sha");
    }

    #[tokio::test]
    async fn get_tag_resolves_annotated_tag_to_its_commit() {
        let server = MockServer::start().await;
        mount_tag_object(&server, "ref/tags/v1.0.0", "tag", "tag-sha").await;
        mount_tag_object(&server, "tags/tag-sha", "commit", "commit-sha").await;

        let tag = make_github(&server)
            .get_tag("v1.0.0")
            .await
            .unwrap()
            .unwrap();

        assert_eq!(tag.tag, "v1.0.0");
        assert_eq!(tag.sha, "commit-sha");
    }

    /// Git allows an annotated tag to point at another annotated tag.
    #[tokio::test]
    async fn get_tag_resolves_nested_annotated_tags_to_their_commit() {
        let server = MockServer::start().await;
        mount_tag_object(&server, "ref/tags/v1.0.0", "tag", "outer-sha").await;
        mount_tag_object(&server, "tags/outer-sha", "tag", "inner-sha").await;
        mount_tag_object(&server, "tags/inner-sha", "commit", "commit-sha")
            .await;

        let tag = make_github(&server)
            .get_tag("v1.0.0")
            .await
            .unwrap()
            .unwrap();

        assert_eq!(tag.sha, "commit-sha");
    }

    #[tokio::test]
    async fn get_tag_returns_none_when_the_tag_does_not_exist() {
        let server = MockServer::start().await;
        mount_not_found(&server, "git/ref/tags/v9.9.9").await;

        let tag = make_github(&server).get_tag("v9.9.9").await.unwrap();

        assert!(tag.is_none());
    }

    /// The tag exists here, so reporting it as missing would send the
    /// caller off to create it again.
    #[tokio::test]
    async fn get_tag_errors_when_the_tag_object_cannot_be_read() {
        let server = MockServer::start().await;
        mount_tag_object(&server, "ref/tags/v1.0.0", "tag", "tag-sha").await;
        mount_not_found(&server, "git/tags/tag-sha").await;

        let result = make_github(&server).get_tag("v1.0.0").await;

        assert!(matches!(result, Err(Error::ApiError(_))));
    }

    #[tokio::test]
    async fn get_release_resolves_annotated_tag_to_its_commit() {
        let server = MockServer::start().await;
        mount_tag_object(&server, "ref/tags/v1.0.0", "tag", "tag-sha").await;
        mount_tag_object(&server, "tags/tag-sha", "commit", "commit-sha").await;
        mount_release(&server).await;

        let release = make_github(&server)
            .get_release("v1.0.0")
            .await
            .unwrap()
            .unwrap();

        assert_eq!(release.tag, "v1.0.0");
        assert_eq!(release.sha, "commit-sha");
        assert_eq!(release.notes, "the notes");
    }

    #[tokio::test]
    async fn get_release_returns_none_when_the_tag_does_not_exist() {
        let server = MockServer::start().await;
        mount_not_found(&server, "git/ref/tags/v1.0.0").await;

        let release = make_github(&server).get_release("v1.0.0").await.unwrap();

        assert!(release.is_none());
    }

    #[tokio::test]
    async fn get_release_returns_none_when_the_release_does_not_exist() {
        let server = MockServer::start().await;
        mount_tag_object(&server, "ref/tags/v1.0.0", "commit", "commit-sha")
            .await;
        mount_not_found(&server, "releases/tags/v1.0.0").await;

        let release = make_github(&server).get_release("v1.0.0").await.unwrap();

        assert!(release.is_none());
    }

    #[tokio::test]
    async fn get_release_errors_when_the_lookup_is_refused() {
        let server = MockServer::start().await;
        mount_tag_object(&server, "ref/tags/v1.0.0", "commit", "commit-sha")
            .await;
        Mock::given(method("GET"))
            .and(path(format!("{REPO_ROUTE}/releases/tags/v1.0.0")))
            .respond_with(
                ResponseTemplate::new(403).set_body_json(
                    serde_json::json!({ "message": "Forbidden" }),
                ),
            )
            .mount(&server)
            .await;

        let result = make_github(&server).get_release("v1.0.0").await;

        assert!(matches!(result, Err(Error::ApiError(_))));
    }
}
