//! Local forge implementation for offline development and testing.
use crate::{
    config::{
        AZURE_DEVOPS_CONFIG_DIR, FORGEJO_CONFIG_DIR, GITEA_CONFIG_DIR,
        GITHUB_CONFIG_DIR, GITLAB_CONFIG_DIR, RepoUrl,
    },
    request::{
        Commit, CreatePrRequest, CreateReleaseRequest, GetFileContentRequest,
        GetPrRequest, PrLabelsRequest, PrMetadataBlock, PullRequest,
        ReleaseResponse, ResolvedCreateCommitRequest,
        ResolvedCreateReleaseBranchRequest, ResolvedFileChange, TagResponse,
        UpdatePrRequest,
    },
    result::{Error, Result},
    signing::Signer,
    traits::Forge,
};
use async_trait::async_trait;
use git2::{
    BranchType, Commit as Git2Commit, ObjectType, Oid, PushOptions,
    RemoteCallbacks, Sort, StatusOptions, TreeWalkMode,
};
use releasaurus_config::{
    repository::{
        DEFAULT_COMMIT_SEARCH_DEPTH, DEFAULT_TAG_SEARCH_DEPTH, GitUserConfig,
    },
    versioning::VersionType,
};
use releasaurus_types::{
    ForgeCommit, ForgeCommitPR, LinkStyle, Tag, TagVersion,
};
use secrecy::{ExposeSecret, SecretString};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};
use tokio::{fs, sync::Mutex};
use url::Url;

/// Push a single refspec to `url`, failing if the server refuses it.
///
/// Uses "git" as a fixed username placeholder — all supported forges
/// authenticate solely via the token/password and ignore the username.
fn push_ref(
    repo: &git2::Repository,
    url: &str,
    token: &SecretString,
    ref_spec: &str,
) -> Result<()> {
    let mut rejection = None;
    let mut server_output = Vec::new();

    let mut callbacks = RemoteCallbacks::new();
    callbacks.credentials(|_url, _username, _allowed| {
        git2::Cred::userpass_plaintext("git", token.expose_secret())
    });
    // libgit2 reports a refused ref only here: the push itself succeeds.
    callbacks.push_update_reference(|reference, status| {
        if let Some(reason) = status {
            rejection = Some(Error::PushRejected {
                reference: reference.to_string(),
                reason: reason.to_string(),
            });
        }
        Ok(())
    });
    callbacks.sideband_progress(|output| {
        server_output.extend_from_slice(output);
        true
    });

    let mut push_opts = PushOptions::new();
    push_opts.remote_callbacks(callbacks);

    let pushed = repo
        .remote_anonymous(url)?
        .push(&[ref_spec], Some(&mut push_opts));
    drop(push_opts);

    if let Some(rejection) = rejection {
        // The reason can be as short as "pre-receive hook declined", with
        // the explanation only in the server's output.
        if !server_output.is_empty() {
            log::warn!(
                "server output: {}",
                String::from_utf8_lossy(&server_output).trim()
            );
        }
        if let Err(err) = pushed {
            log::debug!("push also failed: {err}");
        }
        return Err(rejection);
    }

    Ok(pushed?)
}

/// Tell the user how to remove a commit whose push failed. It is never
/// removed for them, because that would rewrite their branch.
fn log_unpushed_commit(err: &Error, branch: &str, sha: &str, parent: &str) {
    let undo = format!(
        "    git show --stat {sha}\n    git reset --keep {parent}\n\n\
         `git show` lists what will be removed, including anything you had \
         staged. A fresh clone needs no cleanup."
    );

    if matches!(err, Error::PushRejected { .. }) {
        log::error!(
            "commit {sha} was not pushed and is still on your local \
             '{branch}'. Remove it before running again in this checkout:\
             \n\n{undo}"
        );
    } else {
        // The connection can fail after the server accepted the commit.
        log::error!(
            "commit {sha} is on your local '{branch}', but may not have been \
             pushed. Before running again in this checkout, check whether \
             the server has it:\n\n    git fetch\n    \
             git branch -r --contains {sha}\n\n\
             If no branch is listed, remove the commit:\n\n{undo}"
        );
    }
}

pub struct Remote {
    pub forge: Arc<dyn Forge>,
    pub token: SecretString,
    pub url: RepoUrl,
}

/// LocalRepo forge implementation using git2 for local repository operations.
pub struct LocalRepo {
    repo_path: PathBuf,
    repo_name: String,
    repo: Arc<Mutex<git2::Repository>>,
    default_branch: String,
    link_base_url: Url,
    remote: Option<Remote>,
    commit_search_depth: usize,
    tag_search_depth: usize,
    git_user: Option<GitUserConfig>,
    signer: Option<Box<dyn Signer>>,
}

impl LocalRepo {
    pub async fn new(repo_path: &Path, remote: Option<Remote>) -> Result<Self> {
        let repo_str = repo_path.to_string_lossy();
        let abs_repo_path = fs::canonicalize(repo_path)
            .await
            .map_err(|e| Error::api(e.to_string()))?;
        log::debug!(
            "LocalRepo::new: repo_path={}, abs_repo_path={}",
            repo_str,
            abs_repo_path.display()
        );

        if !abs_repo_path.exists() {
            return Err(Error::api(format!(
                "Invalid path for local forge: {repo_str} does not exist"
            )));
        }

        if !abs_repo_path.is_dir() {
            return Err(Error::api(format!(
                "Invalid path for local forge: {repo_str} is not a directory"
            )));
        }

        let mut link_base_url =
            Url::from_file_path(&abs_repo_path).map_err(|_| {
                Error::api(format!(
                    "Unable to create file URL from path: {}",
                    abs_repo_path.display()
                ))
            })?;

        // Ensure trailing slash so Url::join() appends rather than replaces
        link_base_url.set_path(&format!("{}/", link_base_url.path()));

        let repo_name = abs_repo_path
            .file_name()
            .ok_or(Error::api(
                "unable to determine repository directory name from path",
            ))?
            .to_string_lossy()
            .to_string();

        log::debug!("LocalRepo::new: opening repository at {}", repo_str);
        let repo = git2::Repository::open(repo_path)?;

        let head = repo.head()?;

        let default_branch = head
            .shorthand()
            .map_err(|e| {
                Error::api(format!(
                    "unable to get current branch for local repo: {}",
                    e
                ))
            })?
            .to_string();

        drop(head);

        Ok(Self {
            repo_name,
            repo_path: abs_repo_path,
            repo: Arc::new(Mutex::new(repo)),
            default_branch,
            link_base_url,
            remote,
            commit_search_depth: DEFAULT_COMMIT_SEARCH_DEPTH,
            tag_search_depth: DEFAULT_TAG_SEARCH_DEPTH,
            git_user: None,
            signer: None,
        })
    }

    /// Sign every new commit and tag with `signer`.
    pub fn set_signer(&mut self, signer: Box<dyn Signer>) {
        self.signer = Some(signer);
    }

    /// Fails unless `branch` is the checked out branch.
    async fn require_checked_out(&self, branch: &str) -> Result<()> {
        let repo = self.repo.lock().await;

        if repo.head_detached()? {
            return Err(Error::DetachedHead {
                branch: branch.to_string(),
            });
        }

        let head = repo.head()?;
        let current = head.shorthand()?;

        if current != branch {
            return Err(Error::WrongBranch {
                branch: branch.to_string(),
                current: current.to_string(),
            });
        }

        Ok(())
    }

    /// Create new branch from provided base_ref. If the new branch already
    /// exists it is force overwritten to start from the base_ref
    async fn create_branch(&self, branch: &str, base_ref: &str) -> Result<()> {
        let repo = self.repo.lock().await;
        log::debug!("finding base ref: {base_ref}");
        let base_branch = repo.find_branch(base_ref, BranchType::Local)?;
        let base_branch = base_branch.get();
        let commit = base_branch.peel_to_commit()?;
        log::debug!("base_branch={base_ref} commit={}", commit.id());
        log::info!("creating branch: {branch}");
        repo.branch(branch, &commit, true)?;
        Ok(())
    }

    /// Switch to branch and update working directory.
    async fn switch_branch(&self, branch: &str) -> Result<()> {
        log::info!("switching to branch: {branch}");
        let repo = self.repo.lock().await;
        let ref_name = format!("refs/heads/{}", branch);
        log::debug!("switch_branch: resolving ref {ref_name}");
        let target_obj = repo.revparse_single(&ref_name)?;
        log::debug!("switch_branch: checking out tree for {ref_name}");
        repo.checkout_tree(&target_obj, None)?;
        log::debug!("switch_branch: setting HEAD to {ref_name}");
        repo.set_head(&ref_name)?;
        log::debug!("switch_branch: done");
        Ok(())
    }

    /// Add file path to git index (equivalent to `git add <file_path>`).
    /// Accepts both absolute paths and paths relative to the workdir.
    async fn stage_file(&self, path: &Path) -> Result<()> {
        log::info!("adding file path to index: {}", path.display());
        let repo = self.repo.lock().await;
        let mut index = repo.index()?;
        // git2 requires a path relative to the repo workdir.
        // Strip the repo root prefix for absolute paths, or the
        // leading "./" for explicitly relative ones.
        let relative = if path.is_absolute() {
            path.strip_prefix(&self.repo_path).unwrap_or(path)
        } else {
            path.strip_prefix("./").unwrap_or(path)
        };
        index.add_path(relative)?;
        index.write()?;
        Ok(())
    }

    /// Create commit with staged changes and specified message.
    async fn local_commit(
        &self,
        msg: &str,
        file_changes: &[ResolvedFileChange],
    ) -> Result<Commit> {
        log::debug!(
            "local_commit: repo_path={}, file_changes count={}",
            self.repo_path.display(),
            file_changes.len()
        );
        for change in file_changes {
            let full_path = self.repo_path.join(&change.repo_path);
            let content = change.full_content.clone();
            if let Some(parent) = full_path.parent() {
                log::debug!(
                    "local_commit: parent dir {} exists={}",
                    parent.display(),
                    parent.exists()
                );
                fs::create_dir_all(parent).await.map_err(|e| {
                    Error::api(format!(
                        "failed to create parent directory: {}",
                        e
                    ))
                })?;
            }
            fs::write(&full_path, content).await.map_err(|e| {
                Error::api(format!("failed to write changes to file: {}", e))
            })?;
            self.stage_file(&full_path).await?;
        }

        log::debug!("committing changes with msg: {msg}");
        let oid = self.commit_staged(msg).await?;

        Ok(Commit {
            sha: oid.to_string(),
        })
    }

    /// Commit the staged changes on top of HEAD, signed if there is a signer.
    async fn commit_staged(&self, msg: &str) -> Result<Oid> {
        let repo = self.repo.lock().await;

        // git2 objects can't be held while awaiting the signature
        let (signer, content, branch, parent) = {
            let mut options = StatusOptions::new();
            if repo.statuses(Some(&mut options))?.is_empty() {
                return Err(Error::git_other("nothing to commit"));
            }

            let committer = self.signature(&repo)?;
            log::debug!("using committer: {committer}");
            let mut index = repo.index()?;
            let tree = repo.find_tree(index.write_tree()?)?;
            let head = repo.head()?;
            let parent = head.peel_to_commit()?;

            let Some(signer) = self.signer.as_ref() else {
                return Ok(repo.commit(
                    Some("HEAD"),
                    &committer,
                    &committer,
                    msg,
                    &tree,
                    &[&parent],
                )?);
            };

            let content = repo.commit_create_buffer(
                &committer,
                &committer,
                msg,
                &tree,
                &[&parent],
            )?;

            (
                signer,
                content.as_str()?.to_string(),
                head.name()?.to_string(),
                parent.id(),
            )
        };

        let signature = signer.sign(content.as_bytes()).await?;
        // A trailing newline would become a blank line in the commit header
        let oid = repo.commit_signed(&content, signature.trim_end(), None)?;

        let summary = msg.lines().next().unwrap_or_default();
        let log_message = format!("commit: {summary}");
        // The new commit isn't on the branch yet. Move the branch to it,
        // unless the branch no longer points at `parent`.
        repo.reference_matching(&branch, oid, true, parent, &log_message)?;

        Ok(oid)
    }

    /// Who commits and tags are attributed to: the configured git user, or
    /// the one in git config if none is set.
    fn signature(
        &self,
        repo: &git2::Repository,
    ) -> Result<git2::Signature<'static>> {
        let signature = match self.git_user.as_ref() {
            Some(user) => git2::Signature::now(&user.name, &user.email)?,
            None => repo.signature()?,
        };

        Ok(signature)
    }

    /// Push branch to remote with option to force push.
    async fn push_branch(&self, branch: &str, force: bool) -> Result<()> {
        if let Some(remote) = self.remote.as_ref() {
            log::info!("pushing branch {branch}");
            let repo = self.repo.lock().await;
            let mut ref_spec = format!("refs/heads/{branch}");

            if force {
                // + indicates "force" push
                ref_spec = format!("+{ref_spec}");
            }

            push_ref(&repo, &remote.url.to_string(), &remote.token, &ref_spec)?;
        } else {
            log::warn!("no remote configured: skipping branch push")
        }

        Ok(())
    }

    /// Create annotated git tag pointing to specified commit, signed if there
    /// is a signer.
    async fn local_tag_commit(&self, tag: &str, sha: &str) -> Result<()> {
        let repo = self.repo.lock().await;

        // git2 objects can't be held while awaiting the signature
        let (signer, mut content) = {
            let commit = repo.find_commit(Oid::from_str(sha)?)?;
            let tagger = self.signature(&repo)?;

            let Some(signer) = self.signer.as_ref() else {
                repo.tag(tag, commit.as_object(), &tagger, tag, false)?;
                return Ok(());
            };

            // The signature goes after the message and must start a new line
            let unsigned = repo.tag_annotation_create(
                tag,
                commit.as_object(),
                &tagger,
                &format!("{tag}\n"),
            )?;

            (signer, repo.odb()?.read(unsigned)?.data().to_vec())
        };

        let signature = signer.sign(&content).await?;
        // A signed tag is the unsigned tag with the signature appended:
        // https://git-scm.com/docs/gitformat-signature
        content.extend_from_slice(signature.as_bytes());
        let oid = repo.odb()?.write(ObjectType::Tag, &content)?;
        // Points the name at the signed tag. Unlike `reference`, this also
        // refuses names that Git doesn't allow for tags.
        repo.tag_lightweight(tag, &repo.find_object(oid, None)?, false)?;

        Ok(())
    }

    /// Push git tag to remote repository.
    async fn push_tag(&self, tag: &str) -> Result<()> {
        if let Some(remote) = self.remote.as_ref() {
            let repo = self.repo.lock().await;
            let ref_spec = format!("refs/tags/{tag}");
            push_ref(&repo, &remote.url.to_string(), &remote.token, &ref_spec)?;
        } else {
            log::warn!("no remote configured: skipping tag push")
        }

        Ok(())
    }
}

#[async_trait]
impl Forge for LocalRepo {
    fn repo_name(&self) -> String {
        if let Some(remote) = self.remote.as_ref() {
            remote.forge.repo_name()
        } else {
            self.repo_name.clone()
        }
    }

    fn default_branch(&self) -> String {
        if let Some(remote) = self.remote.as_ref() {
            remote.forge.default_branch()
        } else {
            self.default_branch.clone()
        }
    }

    fn release_link_base_url(&self) -> Url {
        if let Some(remote) = self.remote.as_ref() {
            remote.forge.release_link_base_url()
        } else {
            self.link_base_url.clone()
        }
    }

    fn compare_link_base_url(&self) -> Url {
        if let Some(remote) = self.remote.as_ref() {
            remote.forge.compare_link_base_url()
        } else {
            self.link_base_url.clone()
        }
    }

    fn link_style(&self) -> LinkStyle {
        if let Some(remote) = self.remote.as_ref() {
            remote.forge.link_style()
        } else {
            LinkStyle::Path
        }
    }

    fn config_dirs(&self) -> &'static [&'static str] {
        if let Some(remote) = self.remote.as_ref() {
            remote.forge.config_dirs()
        } else {
            // No forge to pick a directory for, so any of them may hold it.
            &[
                GITHUB_CONFIG_DIR,
                GITLAB_CONFIG_DIR,
                GITEA_CONFIG_DIR,
                FORGEJO_CONFIG_DIR,
                AZURE_DEVOPS_CONFIG_DIR,
            ]
        }
    }

    fn encode_pr_metadata(&self, json: &str) -> PrMetadataBlock {
        if let Some(remote) = self.remote.as_ref() {
            remote.forge.encode_pr_metadata(json)
        } else {
            PrMetadataBlock::html_comment(json)
        }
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
        let full_path = Path::new(&self.repo_path).join(&req.path);
        if !full_path.exists() {
            return Ok(None);
        }
        let content = fs::read_to_string(full_path).await.map_err(|e| {
            Error::api(format!("failed to read content from file: {}", e))
        })?;
        Ok(Some(content))
    }

    async fn get_release(&self, tag: &str) -> Result<Option<ReleaseResponse>> {
        if let Some(remote) = self.remote.as_ref() {
            remote.forge.get_release(tag).await
        } else {
            Err(Error::api("not implemented for local forge"))
        }
    }

    async fn get_latest_tags_for_prefix(
        &self,
        prefix: &str,
        branch: &str,
        version_type: &VersionType,
        starting_sha: Option<String>,
    ) -> Result<Vec<Tag>> {
        let repo = self.repo.lock().await;

        let mut all_tags: Vec<(String, git2::Commit)> = vec![];

        for reference in repo.references_glob("refs/tags/*")? {
            let reference = reference?;
            if let Ok(name) = reference.name()
                && let Some(stripped) = name.strip_prefix("refs/tags/")
            {
                all_tags
                    .push((stripped.to_string(), reference.peel_to_commit()?));
            }
        }

        // libgit2 returns refs in name/filesystem order; sort newest-first
        // (by tagged commit date, like GitHub) so the depth drops the oldest.
        all_tags.sort_by_key(|(_, commit)| {
            std::cmp::Reverse(commit.time().seconds())
        });

        let mut commits: Vec<(git2::Commit, Tag)> = vec![];

        for (name, commit) in all_tags.into_iter().take(self.tag_search_depth) {
            let Some(stripped) = name.strip_prefix(prefix) else {
                continue;
            };

            if let Some(sha) = starting_sha.as_ref()
                && commit.id().to_string() == *sha
            {
                break;
            }

            let Ok(ver) = TagVersion::parse(stripped, version_type) else {
                continue;
            };

            let tag = Tag {
                sha: commit.id().to_string(),
                name,
                version: ver,
                timestamp: Some(commit.time().seconds()),
            };

            commits.push((commit, tag));
        }

        if commits.is_empty() {
            return Ok(vec![]);
        }

        let branch_head_oid = repo
            .find_branch(branch, BranchType::Local)?
            .get()
            .peel_to_commit()?
            .id();

        // Keep only tags that are ancestors of the branch head.
        // graph_descendant_of(a, b) returns true if a is a descendant of b,
        // so graph_descendant_of(branch_head, tag) means tag is an ancestor
        // of branch_head. We also include the case where the tag IS the
        // branch head (e.g., immediately after a release is tagged).
        commits.retain(|(commit, _)| {
            commit.id() == branch_head_oid
                || repo
                    .graph_descendant_of(branch_head_oid, commit.id())
                    .unwrap_or(false)
        });

        Ok(commits.into_iter().map(|(_, tag)| tag).collect())
    }

    async fn get_commits(
        &self,
        _branch: Option<String>,
        sha: Option<String>,
    ) -> Result<Vec<ForgeCommit>> {
        let mut forge_commits = vec![];

        let repo = self.repo.lock().await;

        let mut revwalk = repo.revwalk()?;

        revwalk.set_sorting(Sort::TIME)?;

        if let Some(sha) = sha.as_ref() {
            revwalk.push_range(&format!("{sha}..HEAD"))?;
        } else {
            revwalk.push_head()?;
        }

        let limit = if sha.is_some() {
            usize::MAX
        } else {
            self.commit_search_depth
        };

        let commits: Vec<Git2Commit> = revwalk
            .filter_map(|id| id.ok())
            .filter_map(|id| repo.find_commit(id).ok())
            .take(limit)
            .collect();

        for commit in commits.iter() {
            // shamelessly borrowed from git-cliff-core
            let changed_files: Result<Vec<PathBuf>> = {
                let mut changes = vec![];

                if let Ok(prev_commit) = commit.parent(0) {
                    // Compare the current commit with the previous commit to
                    // get the changed files.
                    // libgit2 does not provide a way to get the changed files
                    // directly, so the full diff is calculated here.
                    if let Ok(diff) = repo.diff_tree_to_tree(
                        commit.tree().ok().as_ref(),
                        prev_commit.tree().ok().as_ref(),
                        None,
                    ) {
                        changes.extend(diff.deltas().filter_map(|delta| {
                            delta.new_file().path().map(PathBuf::from)
                        }));
                    }
                } else {
                    // If there is no parent, it is the first commit.
                    // So get all the files in the tree.
                    if let Ok(tree) = commit.tree() {
                        tree.walk(TreeWalkMode::PreOrder, |dir, entry| {
                          let kind = entry.kind().unwrap_or(ObjectType::Any);

                          if kind != ObjectType::Blob {
                              return 0;
                          }

                          let name = entry.name().unwrap_or("");

                          if name.is_empty() {
                              return 1;
                          }

                          // git2 passes "" for the root and "src/" for
                          // subdirectories, so `dir` is already a prefix.
                          changes.push(format!("{dir}{name}").into());

                          0
                      })
                      .map_err(|e|
                          Error::api(format!("failed to get the changed files of the first commit: {}", e)),
                      )?;
                    }
                }

                Ok(changes)
            };

            let changed_files = changed_files?;

            let files = changed_files
                .iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect::<Vec<String>>();

            forge_commits.push(ForgeCommit {
                author_email: commit.author().email().unwrap_or("").to_string(),
                author_name: commit.author().name().unwrap_or("").to_string(),
                files,
                id: commit.id().to_string(),
                link: "".into(),
                pr: None,
                merge_commit: commit.parent_count() > 1,
                message: commit.message().unwrap_or("").to_string(),
                short_id: commit.id().to_string().chars().take(8).collect(),
                timestamp: commit.time().seconds(),
            });
        }

        Ok(forge_commits)
    }

    async fn get_merged_pull_request_for_commit(
        &self,
        commit_sha: &str,
        branch: Option<String>,
    ) -> Result<Option<ForgeCommitPR>> {
        if let Some(remote) = self.remote.as_ref() {
            remote
                .forge
                .get_merged_pull_request_for_commit(commit_sha, branch)
                .await
        } else {
            Ok(None)
        }
    }

    async fn create_release_branch(
        &self,
        req: ResolvedCreateReleaseBranchRequest,
    ) -> Result<Commit> {
        if self.remote.is_some() {
            // Commits and files were read from the checkout, not from
            // `base_branch`, so anywhere else the release would be wrong.
            self.require_checked_out(&req.base_branch).await?;
            self.create_branch(&req.release_branch, &req.base_branch)
                .await?;
            self.switch_branch(&req.release_branch).await?;
            let commit =
                self.local_commit(&req.message, &req.file_changes).await?;
            let pushed = self.push_branch(&req.release_branch, true).await;
            // Switch back even if the push failed.
            let switched = self.switch_branch(&req.base_branch).await;
            if let (Err(_), Err(err)) = (&pushed, &switched) {
                log::error!(
                    "failed to switch back to {}: {err}",
                    req.base_branch
                );
            }
            pushed?;
            switched?;
            Ok(commit)
        } else {
            log::warn!("local_mode: would create branch: req: {:#?}", req);
            Ok(Commit { sha: "None".into() })
        }
    }

    async fn create_commit(
        &self,
        req: ResolvedCreateCommitRequest,
    ) -> Result<Commit> {
        if self.remote.is_some() {
            // The commit goes on HEAD but the push sends `target_branch`, so
            // anywhere else the push sends nothing and still succeeds.
            self.require_checked_out(&req.target_branch).await?;

            let parent = self.repo.lock().await.head()?.peel_to_commit()?.id();
            let commit =
                self.local_commit(&req.message, &req.file_changes).await?;

            if let Err(err) = self.push_branch(&req.target_branch, false).await
            {
                log_unpushed_commit(
                    &err,
                    &req.target_branch,
                    &commit.sha,
                    &parent.to_string(),
                );
                return Err(err);
            }

            Ok(commit)
        } else {
            log::warn!("local_mode: would create commit: req: {:#?}", req);
            Ok(Commit { sha: "None".into() })
        }
    }

    async fn tag_commit(&self, tag_name: &str, sha: &str) -> Result<()> {
        if self.remote.is_some() {
            self.local_tag_commit(tag_name, sha).await?;
            let pushed = self.push_tag(tag_name).await;
            // A tag that never reached the remote must not stay behind.
            if pushed.is_err()
                && let Err(err) = self.repo.lock().await.tag_delete(tag_name)
            {
                log::error!(
                    "failed to delete local tag {tag_name}: {err}: run \
                     `git tag -d {tag_name}` before trying again, or the \
                     release will be published without pushing the tag"
                );
            }
            pushed
        } else {
            log::warn!(
                "local_mode: would tag commit: \
                 tag_name: {tag_name}, sha: {sha}"
            );
            Ok(())
        }
    }

    async fn get_tag(&self, tag_name: &str) -> Result<Option<TagResponse>> {
        let repo = self.repo.lock().await;

        let reference =
            match repo.find_reference(&format!("refs/tags/{tag_name}")) {
                Ok(reference) => reference,
                Err(err) if err.code() == git2::ErrorCode::NotFound => {
                    return Ok(None);
                }
                Err(err) => return Err(err.into()),
            };

        Ok(Some(TagResponse {
            tag: tag_name.to_string(),
            sha: reference.peel_to_commit()?.id().to_string(),
        }))
    }

    async fn get_open_release_pr(
        &self,
        req: GetPrRequest,
    ) -> Result<Option<PullRequest>> {
        if let Some(remote) = self.remote.as_ref() {
            remote.forge.get_open_release_pr(req).await
        } else {
            log::warn!(
                "local_mode: would request open release pr: req: {:#?}",
                req
            );
            Ok(None)
        }
    }

    async fn get_merged_release_pr(
        &self,
        req: GetPrRequest,
    ) -> Result<Option<PullRequest>> {
        if let Some(remote) = self.remote.as_ref() {
            remote.forge.get_merged_release_pr(req).await
        } else {
            log::warn!(
                "local_mode: would request merged release pr: req: {:#?}",
                req
            );
            Ok(None)
        }
    }

    async fn create_pr(&self, req: CreatePrRequest) -> Result<PullRequest> {
        if let Some(remote) = self.remote.as_ref() {
            remote.forge.create_pr(req).await
        } else {
            log::warn!("local_mode: would create release pr: req: {:#?}", req);
            Ok(PullRequest {
                number: 0,
                sha: "None".into(),
                body: req.body,
            })
        }
    }

    async fn update_pr(&self, req: UpdatePrRequest) -> Result<()> {
        if let Some(remote) = self.remote.as_ref() {
            remote.forge.update_pr(req).await
        } else {
            log::warn!("local_mode: would update release pr: req: {:#?}", req);
            Ok(())
        }
    }

    async fn replace_pr_labels(&self, req: PrLabelsRequest) -> Result<()> {
        if let Some(remote) = self.remote.as_ref() {
            remote.forge.replace_pr_labels(req).await
        } else {
            log::warn!("local_mode: would replace pr labels: req: {:#?}", req);
            Ok(())
        }
    }

    async fn create_release(&self, req: CreateReleaseRequest) -> Result<()> {
        if let Some(remote) = self.remote.as_ref() {
            remote.forge.create_release(req).await
        } else {
            log::warn!(
                "local_mode: would create release: tag: {}, sha: {}, \
                 prerelease: {}, notes: {}",
                req.tag,
                req.sha,
                req.prerelease,
                req.notes
            );
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use getrandom::{SysRng, rand_core::UnwrapErr};
    use ssh_key::{Algorithm, LineEnding, PrivateKey};
    use tempfile::TempDir;

    use crate::{
        config::Scheme,
        request::ResolvedFileChangeAction,
        signing::{MockSigner, SshSigner},
        traits::MockForge,
    };

    use super::*;

    fn create_branch(
        repo: &git2::Repository,
        branch: &str,
        base_ref: &str,
    ) -> Result<()> {
        let base_branch = repo.find_branch(base_ref, BranchType::Local)?;
        let base_reference = base_branch.get();
        let commit = base_reference.peel_to_commit()?;
        repo.branch(branch, &commit, true)?;
        Ok(())
    }

    fn switch_branch(repo: &git2::Repository, branch: &str) -> Result<()> {
        let ref_name = format!("refs/heads/{}", branch);
        let target_obj = repo.revparse_single(&ref_name)?;
        repo.checkout_tree(&target_obj, None)?;
        repo.set_head(&ref_name)?;
        Ok(())
    }

    /// Creates a commit on whatever HEAD currently points to.
    /// For the very first commit (unborn branch) pass no parent —
    /// git2 handles that transparently via HEAD resolution.
    fn add_commit(repo: &git2::Repository, message: &str) -> git2::Oid {
        let sig = git2::Signature::now("Test", "test@example.com").unwrap();
        let mut index = repo.index().unwrap();
        let tree_id = index.write_tree().unwrap();
        let tree = repo.find_tree(tree_id).unwrap();
        let parent = repo.head().ok().and_then(|h| h.peel_to_commit().ok());
        let parents: Vec<_> = parent.iter().collect();
        repo.commit(Some("HEAD"), &sig, &sig, message, &tree, &parents)
            .unwrap()
    }

    fn configure_git_user(repo: &git2::Repository) {
        let mut config = repo.config().unwrap();
        config.set_str("user.name", "Test").unwrap();
        config.set_str("user.email", "test@example.com").unwrap();
    }

    fn tag_oid(repo: &git2::Repository, name: &str, oid: git2::Oid) {
        let obj = repo.find_object(oid, None).unwrap();
        repo.tag_lightweight(name, &obj, false).unwrap();
    }

    fn test_remote(forge: MockForge) -> Remote {
        Remote {
            forge: Arc::new(forge),
            token: SecretString::from("token"),
            url: RepoUrl {
                host: "host".into(),
                name: "test-repo".into(),
                owner: "test".into(),
                path: "test/test-repo".into(),
                port: None,
                scheme: Scheme::Http,
                token: None,
            },
        }
    }

    /// Makes `repo` reach `path` whenever it connects to `remote`.
    fn redirect_remote(repo: &git2::Repository, remote: &Remote, path: &Path) {
        repo.config()
            .unwrap()
            .set_str(
                &format!("url.{}.insteadOf", path.display()),
                &remote.url.to_string(),
            )
            .unwrap();
    }

    /// Creates a bare repository with one commit for `repo` to push to
    /// whenever it connects to `remote`.
    fn init_bare_remote(
        repo: &git2::Repository,
        remote: &Remote,
    ) -> (TempDir, git2::Repository) {
        let dir = TempDir::new().unwrap();
        let bare = git2::Repository::init_bare(dir.path()).unwrap();
        add_commit(&bare, "remote commit");
        redirect_remote(repo, remote, dir.path());
        (dir, bare)
    }

    /// Makes `branch` on the remote match the local one.
    fn force_push_branch(
        repo: &git2::Repository,
        remote: &Remote,
        branch: &str,
    ) {
        push_ref(
            repo,
            &remote.url.to_string(),
            &remote.token,
            &format!("+refs/heads/{branch}"),
        )
        .unwrap();
    }

    fn signing_key() -> PrivateKey {
        PrivateKey::random(&mut UnwrapErr(SysRng), Algorithm::Ed25519).unwrap()
    }

    fn ssh_signer(key: &PrivateKey) -> Box<SshSigner> {
        let key = key.to_openssh(LineEnding::LF).unwrap();
        Box::new(SshSigner::new(&key.as_str().into(), None).unwrap())
    }

    fn changelog_change() -> ResolvedFileChange {
        ResolvedFileChange {
            repo_path: "CHANGELOG.md".into(),
            full_content: "content".into(),
            action: ResolvedFileChangeAction::Update,
        }
    }

    fn branch_oid(repo: &git2::Repository, branch: &str) -> git2::Oid {
        repo.refname_to_id(&format!("refs/heads/{branch}")).unwrap()
    }

    fn current_branch_name(repo: &git2::Repository) -> String {
        repo.head().unwrap().shorthand().unwrap().to_string()
    }

    /// Regression test: a tag that points to the exact same commit
    /// as the branch head must be returned. Previously,
    /// `graph_descendant_of` (a strict check) would return `false`
    /// here and the tag was wrongly filtered out.
    #[tokio::test]
    async fn tag_at_branch_head_is_found() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        let oid = add_commit(&repo, "initial commit");
        tag_oid(&repo, "v1.0.0", oid);
        let branch = current_branch_name(&repo);

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();
        let mut result = forge
            .get_latest_tags_for_prefix(
                "v",
                &branch,
                &VersionType::Semantic,
                None,
            )
            .await
            .unwrap();
        result.sort_by(|a, b| b.version.cmp(&a.version));

        assert!(!result.is_empty(), "tag at branch head should be found");
        assert_eq!(result[0].name, "v1.0.0");
    }

    #[tokio::test]
    async fn tag_search_depth_keeps_newest_tags() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        let tree_id = repo.index().unwrap().write_tree().unwrap();
        let tree = repo.find_tree(tree_id).unwrap();
        let old_sig = git2::Signature::new(
            "Test",
            "test@example.com",
            &git2::Time::new(1_000_000, 0),
        )
        .unwrap();
        let new_sig = git2::Signature::new(
            "Test",
            "test@example.com",
            &git2::Time::new(2_000_000, 0),
        )
        .unwrap();
        let old_oid = repo
            .commit(Some("HEAD"), &old_sig, &old_sig, "old", &tree, &[])
            .unwrap();
        let old_commit = repo.find_commit(old_oid).unwrap();
        let new_oid = repo
            .commit(
                Some("HEAD"),
                &new_sig,
                &new_sig,
                "new",
                &tree,
                &[&old_commit],
            )
            .unwrap();
        // Ref-name order is oldest-first here.
        tag_oid(&repo, "v1.0.0", old_oid);
        tag_oid(&repo, "v2.0.0", new_oid);
        let branch = current_branch_name(&repo);

        let mut forge = LocalRepo::new(dir.path(), None).await.unwrap();
        forge.set_tag_search_depth(1);
        let result = forge
            .get_latest_tags_for_prefix(
                "v",
                &branch,
                &VersionType::Semantic,
                None,
            )
            .await
            .unwrap();

        let names: Vec<_> = result.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, vec!["v2.0.0"]);
    }

    #[tokio::test]
    async fn strftime_tags_are_parsed_in_configured_format() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        let first = add_commit(&repo, "initial commit");
        tag_oid(&repo, "v2026.09.30", first);
        tag_oid(&repo, "v1.0.0", first);
        let second = add_commit(&repo, "second commit");
        tag_oid(&repo, "v2026.10.05", second);
        let branch = current_branch_name(&repo);

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();
        let mut result = forge
            .get_latest_tags_for_prefix(
                "v",
                &branch,
                &VersionType::Strftime("%Y.%m.%d".into()),
                None,
            )
            .await
            .unwrap();
        result.sort_by(|a, b| b.version.cmp(&a.version));

        let names: Vec<_> = result.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["v2026.10.05", "v2026.09.30"]);
        assert_eq!(result[0].version.to_string(), "2026.10.05");
        assert_eq!(result[0].sha, second.to_string());
    }

    #[tokio::test]
    async fn strftime_tags_with_release_counter_sort_numerically() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        let first = add_commit(&repo, "initial commit");
        tag_oid(&repo, "v2026.10.05", first);
        let second = add_commit(&repo, "second commit");
        tag_oid(&repo, "v2026.10.05.2", second);
        let third = add_commit(&repo, "third commit");
        tag_oid(&repo, "v2026.10.05.10", third);
        let branch = current_branch_name(&repo);

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();
        let mut result = forge
            .get_latest_tags_for_prefix(
                "v",
                &branch,
                &VersionType::Strftime("%Y.%m.%d.%i".into()),
                None,
            )
            .await
            .unwrap();
        result.sort_by(|a, b| b.version.cmp(&a.version));

        let names: Vec<_> = result.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["v2026.10.05.10", "v2026.10.05.2", "v2026.10.05"]);
        assert_eq!(result[0].sha, third.to_string());
    }

    /// `create_branch` must create a branch pointing to current HEAD.
    #[tokio::test]
    async fn create_branch_from_base_branch() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        let oid = add_commit(&repo, "initial commit");
        let base_branch = current_branch_name(&repo);

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();
        forge.create_branch("release", &base_branch).await.unwrap();

        let repo = git2::Repository::open(dir.path()).unwrap();
        let branch = repo
            .find_branch("release", git2::BranchType::Local)
            .unwrap();
        let branch_oid = branch.get().peel_to_commit().unwrap().id();
        assert_eq!(branch_oid, oid);
    }

    /// `create_branch` must force-overwrite an existing branch,
    /// moving it to the current HEAD.
    #[tokio::test]
    async fn create_branch_overwrites_existing() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        let base_commit_oid = add_commit(&repo, "initial commit");
        let base_branch = current_branch_name(&repo);

        create_branch(&repo, "test1", &base_branch).unwrap();
        switch_branch(&repo, "test1").unwrap();
        add_commit(&repo, "test1 commit");

        create_branch(&repo, "test2", &base_branch).unwrap();
        switch_branch(&repo, "test2").unwrap();
        add_commit(&repo, "test2 commit");

        switch_branch(&repo, &base_branch).unwrap();

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();
        // Both should be overwritten with main.
        forge.create_branch("test1", &base_branch).await.unwrap();
        forge.create_branch("test2", &base_branch).await.unwrap();

        let repo = git2::Repository::open(dir.path()).unwrap();
        let test1_branch =
            repo.find_branch("test1", git2::BranchType::Local).unwrap();
        let test2_branch =
            repo.find_branch("test2", git2::BranchType::Local).unwrap();
        let test1_oid = test1_branch.get().peel_to_commit().unwrap().id();
        let test2_oid = test2_branch.get().peel_to_commit().unwrap().id();
        assert_eq!(test1_oid, base_commit_oid);
        assert_eq!(test2_oid, base_commit_oid);
    }

    /// `switch_branch` must move HEAD to the target branch.
    #[tokio::test]
    async fn switch_branch_updates_head() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        add_commit(&repo, "initial commit");
        let base_branch = current_branch_name(&repo);

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();
        forge.create_branch("release", &base_branch).await.unwrap();
        forge.switch_branch("release").await.unwrap();

        let repo = git2::Repository::open(dir.path()).unwrap();
        let head = current_branch_name(&repo);
        assert_eq!(head, "release");
    }

    /// `stage_file` must add the file to the git index.
    #[tokio::test]
    async fn stage_file_adds_to_index() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        add_commit(&repo, "initial commit");

        // Write a new file to the working directory.
        let file_path = dir.path().join("staged.txt");
        std::fs::write(&file_path, "hello").unwrap();

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();
        forge
            .stage_file(std::path::Path::new("staged.txt"))
            .await
            .unwrap();

        let repo = git2::Repository::open(dir.path()).unwrap();
        let index = repo.index().unwrap();
        let entry = index.get_path(std::path::Path::new("staged.txt"), 0);
        assert!(entry.is_some(), "staged.txt should be in the index");
    }

    /// `local_commit` must create a commit with the given message
    /// and write the supplied file content to disk.
    #[tokio::test]
    async fn local_commit_creates_commit_with_message() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        add_commit(&repo, "initial commit");

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();
        let change = ResolvedFileChange {
            repo_path: "version.txt".to_string(),
            full_content: "1.2.3".to_string(),
            action: ResolvedFileChangeAction::Create,
        };

        let commit = forge
            .local_commit("chore: bump version", &[change])
            .await
            .unwrap();

        assert!(!commit.sha.is_empty());

        let repo = git2::Repository::open(dir.path()).unwrap();
        let msg = repo
            .head()
            .unwrap()
            .peel_to_commit()
            .unwrap()
            .message()
            .unwrap()
            .to_string();
        assert_eq!(msg, "chore: bump version");

        let written =
            std::fs::read_to_string(dir.path().join("version.txt")).unwrap();
        assert_eq!(written, "1.2.3");
    }

    /// A configured `git_user` overrides the repository's own git config
    /// for both the author and the committer of the commit.
    #[tokio::test]
    async fn local_commit_uses_configured_git_user() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        add_commit(&repo, "initial commit");

        let mut forge = LocalRepo::new(dir.path(), None).await.unwrap();
        forge.set_git_user(Some(GitUserConfig {
            name: "Releasaurus Bot".into(),
            email: "bot@releasaurus.io".into(),
        }));

        let change = ResolvedFileChange {
            repo_path: "version.txt".to_string(),
            full_content: "1.2.3".to_string(),
            action: ResolvedFileChangeAction::Create,
        };

        forge
            .local_commit("chore: bump version", &[change])
            .await
            .unwrap();

        let repo = git2::Repository::open(dir.path()).unwrap();
        let commit = repo.head().unwrap().peel_to_commit().unwrap();

        assert_eq!(commit.author().name().unwrap(), "Releasaurus Bot");
        assert_eq!(commit.author().email().unwrap(), "bot@releasaurus.io");
        assert_eq!(commit.committer().name().unwrap(), "Releasaurus Bot");
        assert_eq!(commit.committer().email().unwrap(), "bot@releasaurus.io");
    }

    #[tokio::test]
    async fn local_commit_overwrites_existing_file_content() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);

        // Create the initial file and commit it.
        let file_path = dir.path().join("CHANGELOG.md");
        std::fs::write(&file_path, "existing\n").unwrap();
        let mut index = repo.index().unwrap();
        index
            .add_path(std::path::Path::new("CHANGELOG.md"))
            .unwrap();
        index.write().unwrap();
        add_commit(&repo, "initial commit");

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();
        let change = ResolvedFileChange {
            repo_path: "CHANGELOG.md".to_string(),
            full_content: "new\n".to_string(),
            action: ResolvedFileChangeAction::Update,
        };

        forge
            .local_commit("chore: update changelog", &[change])
            .await
            .unwrap();

        let written = std::fs::read_to_string(&file_path).unwrap();
        assert_eq!(written, "new\n");
    }

    #[tokio::test]
    async fn local_commit_creates_missing_file() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        add_commit(&repo, "initial commit");

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();
        let change = ResolvedFileChange {
            repo_path: "CHANGELOG.md".to_string(),
            full_content: "# 1.0.0\n\n- first release\n".to_string(),
            action: ResolvedFileChangeAction::Create,
        };

        forge
            .local_commit("chore: update changelog", &[change])
            .await
            .unwrap();

        let written =
            std::fs::read_to_string(dir.path().join("CHANGELOG.md")).unwrap();
        assert_eq!(written, "# 1.0.0\n\n- first release\n");
    }

    /// `local_commit` must resolve relative `FileChange` paths against
    /// `repo_path` so that file I/O works regardless of the process CWD.
    #[tokio::test]
    async fn local_commit_resolves_relative_paths_against_repo_path() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        add_commit(&repo, "initial commit");

        // Create a sub-directory to mimic a monorepo package path.
        let sub_dir = dir.path().join("packages").join("ui");
        std::fs::create_dir_all(&sub_dir).unwrap();

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();
        let change = ResolvedFileChange {
            repo_path: "packages/ui/version.txt".to_string(),
            full_content: "1.0.0".to_string(),
            action: ResolvedFileChangeAction::Update,
        };

        forge
            .local_commit("chore: bump version", &[change])
            .await
            .unwrap();

        let written =
            std::fs::read_to_string(sub_dir.join("version.txt")).unwrap();
        assert_eq!(written, "1.0.0");
    }

    /// `local_commit` must return an error when there are no staged
    /// changes to commit.
    #[tokio::test]
    async fn local_commit_returns_error_when_nothing_to_commit() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        add_commit(&repo, "initial commit");

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();
        let result = forge.local_commit("chore: empty", &[]).await;
        assert!(
            result.is_err(),
            "should error when there is nothing to commit"
        );
    }

    /// `local_tag_commit` must create an annotated tag pointing to
    /// the specified commit OID.
    #[tokio::test]
    async fn local_tag_commit_creates_annotated_tag() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        let oid = add_commit(&repo, "initial commit");

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();
        forge
            .local_tag_commit("v1.0.0", &oid.to_string())
            .await
            .unwrap();

        let repo = git2::Repository::open(dir.path()).unwrap();
        // find_tag resolves annotated tags only (not lightweight).
        let tag_ref = repo.find_reference("refs/tags/v1.0.0").unwrap();
        let tag = tag_ref.peel_to_tag().unwrap();
        assert_eq!(tag.name().unwrap(), "v1.0.0");
        assert_eq!(tag.target_id(), oid);

        let tagger = tag.tagger().unwrap();
        assert_eq!(tagger.name().unwrap(), "Test");
        assert_eq!(tagger.email().unwrap(), "test@example.com");
    }

    #[tokio::test]
    async fn local_tag_commit_uses_configured_git_user() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        let oid = add_commit(&repo, "initial commit");

        let mut forge = LocalRepo::new(dir.path(), None).await.unwrap();
        forge.set_git_user(Some(GitUserConfig {
            name: "Release Bot".into(),
            email: "bot@example.com".into(),
        }));
        forge
            .local_tag_commit("v1.0.0", &oid.to_string())
            .await
            .unwrap();

        let tag_ref = repo.find_reference("refs/tags/v1.0.0").unwrap();
        let tag = tag_ref.peel_to_tag().unwrap();
        let tagger = tag.tagger().unwrap();
        assert_eq!(tagger.name().unwrap(), "Release Bot");
        assert_eq!(tagger.email().unwrap(), "bot@example.com");
    }

    #[tokio::test]
    async fn get_tag_resolves_every_kind_of_tag_to_its_commit() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        let oid = add_commit(&repo, "initial commit");
        let commit = repo.find_object(oid, None).unwrap();
        let sig = git2::Signature::now("Test", "test@example.com").unwrap();

        repo.tag_lightweight("lightweight", &commit, false).unwrap();
        let annotated =
            repo.tag("annotated", &commit, &sig, "msg", false).unwrap();
        let annotated = repo.find_object(annotated, None).unwrap();
        repo.tag("nested", &annotated, &sig, "msg", false).unwrap();

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();

        for name in ["lightweight", "annotated", "nested"] {
            let tag = forge.get_tag(name).await.unwrap().unwrap();

            assert_eq!(tag.tag, name);
            assert_eq!(tag.sha, oid.to_string(), "tag: {name}");
        }
    }

    #[tokio::test]
    async fn get_tag_ignores_a_branch_with_the_same_name() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        let oid = add_commit(&repo, "initial commit");
        let commit = repo.find_commit(oid).unwrap();
        repo.branch("v1.0.0", &commit, false).unwrap();

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();

        assert!(forge.get_tag("v1.0.0").await.unwrap().is_none());
    }

    /// `push_branch` must succeed (no-op) when no remote is
    /// configured.
    #[tokio::test]
    async fn push_branch_without_remote_is_noop() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        add_commit(&repo, "initial commit");
        let base_branch = current_branch_name(&repo);

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();
        forge.push_branch(&base_branch, false).await.unwrap();
    }

    /// `push_tag` must succeed (no-op) when no remote is configured.
    #[tokio::test]
    async fn push_tag_without_remote_is_noop() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        let oid = add_commit(&repo, "initial commit");
        tag_oid(&repo, "v1.0.0", oid);

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();
        forge.push_tag("v1.0.0").await.unwrap();
    }

    /// A tag that lives on a divergent branch must NOT be returned
    /// when querying a branch that does not have that commit in its
    /// history.
    #[tokio::test]
    async fn tag_on_divergent_branch_is_excluded() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();

        // Commit on the main branch and tag it v1.0.0.
        let base_oid = add_commit(&repo, "initial commit");
        tag_oid(&repo, "v1.0.0", base_oid);
        let main_branch = current_branch_name(&repo);

        // Create a divergent branch from that same base commit,
        // add a commit there, and tag it v2.0.0.
        {
            let base_commit = repo.find_commit(base_oid).unwrap();
            repo.branch("other", &base_commit, false).unwrap();
        }
        repo.set_head("refs/heads/other").unwrap();
        let divergent_oid = add_commit(&repo, "divergent commit");
        tag_oid(&repo, "v2.0.0", divergent_oid);

        // Restore HEAD to the main branch before handing off to
        // LocalRepo so it detects the correct default branch.
        repo.set_head(&format!("refs/heads/{main_branch}")).unwrap();

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();

        // Querying main_branch must return v1.0.0 only; v2.0.0 is
        // not in main_branch's history.
        let mut result = forge
            .get_latest_tags_for_prefix(
                "v",
                &main_branch,
                &VersionType::Semantic,
                None,
            )
            .await
            .unwrap();
        result.sort_by(|a, b| b.version.cmp(&a.version));

        assert!(
            !result.is_empty(),
            "v1.0.0 (ancestor of main) should be found"
        );
        assert_eq!(
            result[0].name, "v1.0.0",
            "v2.0.0 (only on divergent branch) must be excluded"
        );
    }

    #[tokio::test]
    async fn create_release_branch_returns_to_the_base_branch() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        add_commit(&repo, "initial commit");
        add_commit(&repo, "feat: main branch feature");
        let base_branch = current_branch_name(&repo);

        let remote = test_remote(MockForge::new());
        let (_bare_dir, bare) = init_bare_remote(&repo, &remote);

        let local_forge =
            LocalRepo::new(dir.path(), Some(remote)).await.unwrap();

        local_forge
            .create_release_branch(ResolvedCreateReleaseBranchRequest {
                base_branch: base_branch.clone(),
                release_branch: "release-main".into(),
                message: "chore(main): release test".into(),
                file_changes: vec![changelog_change()],
            })
            .await
            .unwrap();

        drop(local_forge);

        let repo = git2::Repository::open(dir.path()).unwrap();
        let current_branch = current_branch_name(&repo);
        assert_eq!(current_branch, base_branch);
        assert!(bare.find_reference("refs/heads/release-main").is_ok());
    }

    #[tokio::test]
    async fn create_release_branch_returns_to_the_base_branch_when_refused() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        add_commit(&repo, "initial commit");
        let base_branch = current_branch_name(&repo);
        let remote = test_remote(MockForge::new());
        let (_bare_dir, bare) = init_bare_remote(&repo, &remote);
        // Git can't store both `release-main` and `release-main/existing`, so
        // the push of `release-main` is refused.
        create_branch(
            &bare,
            "release-main/existing",
            &current_branch_name(&bare),
        )
        .unwrap();

        let forge = LocalRepo::new(dir.path(), Some(remote)).await.unwrap();
        let err = forge
            .create_release_branch(ResolvedCreateReleaseBranchRequest {
                base_branch: base_branch.clone(),
                release_branch: "release-main".into(),
                message: "chore(main): release test".into(),
                file_changes: vec![changelog_change()],
            })
            .await
            .unwrap_err();

        assert!(matches!(err, Error::PushRejected { .. }), "got: {err:?}");
        assert_eq!(current_branch_name(&repo), base_branch);
    }

    #[tokio::test]
    async fn create_release_branch_is_refused_on_another_branch() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        add_commit(&repo, "initial commit");
        let base_branch = current_branch_name(&repo);
        create_branch(&repo, "feature", &base_branch).unwrap();
        switch_branch(&repo, "feature").unwrap();
        let remote = test_remote(MockForge::new());
        let (_bare_dir, bare) = init_bare_remote(&repo, &remote);

        let forge = LocalRepo::new(dir.path(), Some(remote)).await.unwrap();
        let err = forge
            .create_release_branch(ResolvedCreateReleaseBranchRequest {
                base_branch: base_branch.clone(),
                release_branch: "release-main".into(),
                message: "chore(main): release test".into(),
                file_changes: vec![changelog_change()],
            })
            .await
            .unwrap_err();

        let Error::WrongBranch { branch, current } = err else {
            panic!("expected WrongBranch, got: {err:?}");
        };
        assert_eq!(branch, base_branch);
        assert_eq!(current, "feature");
        assert!(repo.find_reference("refs/heads/release-main").is_err());
        assert!(bare.find_reference("refs/heads/release-main").is_err());
    }

    #[tokio::test]
    async fn create_release_branch_is_refused_on_a_detached_head() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        let head = add_commit(&repo, "initial commit");
        let base_branch = current_branch_name(&repo);
        let remote = test_remote(MockForge::new());
        let (_bare_dir, bare) = init_bare_remote(&repo, &remote);
        repo.set_head_detached(head).unwrap();

        let forge = LocalRepo::new(dir.path(), Some(remote)).await.unwrap();
        let err = forge
            .create_release_branch(ResolvedCreateReleaseBranchRequest {
                base_branch,
                release_branch: "release-main".into(),
                message: "chore(main): release test".into(),
                file_changes: vec![changelog_change()],
            })
            .await
            .unwrap_err();

        assert!(matches!(err, Error::DetachedHead { .. }), "got: {err:?}");
        assert!(repo.find_reference("refs/heads/release-main").is_err());
        assert!(bare.find_reference("refs/heads/release-main").is_err());
    }

    #[tokio::test]
    async fn create_commit_pushes_to_the_checked_out_branch() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        add_commit(&repo, "initial commit");
        let base_branch = current_branch_name(&repo);
        let remote = test_remote(MockForge::new());
        let (_bare_dir, bare) = init_bare_remote(&repo, &remote);
        force_push_branch(&repo, &remote, &base_branch);

        let forge = LocalRepo::new(dir.path(), Some(remote)).await.unwrap();
        let commit = forge
            .create_commit(ResolvedCreateCommitRequest {
                target_branch: base_branch.clone(),
                message: "chore: release".into(),
                file_changes: vec![changelog_change()],
            })
            .await
            .unwrap();

        assert_eq!(branch_oid(&bare, &base_branch).to_string(), commit.sha);
    }

    #[tokio::test]
    async fn create_commit_signs_the_commit() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        let parent = add_commit(&repo, "initial commit");
        let base_branch = current_branch_name(&repo);
        let remote = test_remote(MockForge::new());
        let (_bare_dir, bare) = init_bare_remote(&repo, &remote);
        force_push_branch(&repo, &remote, &base_branch);
        let key = signing_key();

        let mut forge = LocalRepo::new(dir.path(), Some(remote)).await.unwrap();
        forge.set_signer(ssh_signer(&key));
        forge.set_git_user(Some(GitUserConfig {
            name: "Release Bot".into(),
            email: "bot@example.com".into(),
        }));
        let commit = forge
            .create_commit(ResolvedCreateCommitRequest {
                target_branch: base_branch.clone(),
                message: "chore: release".into(),
                file_changes: vec![changelog_change()],
            })
            .await
            .unwrap();

        let oid = branch_oid(&bare, &base_branch);
        assert_eq!(oid.to_string(), commit.sha);
        let (signature, content) = bare.extract_signature(&oid, None).unwrap();
        let signature = signature.as_str().unwrap();
        assert!(!signature.ends_with('\n'));
        key.public_key()
            .verify("git", &content, &signature.parse().unwrap())
            .unwrap();

        let pushed = bare.find_commit(oid).unwrap();
        assert_eq!(pushed.message().unwrap(), "chore: release");
        assert_eq!(pushed.parent_ids().collect::<Vec<_>>(), [parent]);
        assert_eq!(pushed.author().email().unwrap(), "bot@example.com");
        assert_eq!(pushed.committer().email().unwrap(), "bot@example.com");
        assert!(pushed.tree().unwrap().get_name("CHANGELOG.md").is_some());
        assert_eq!(current_branch_name(&repo), base_branch);
        assert_eq!(branch_oid(&repo, &base_branch), oid);
    }

    #[tokio::test]
    async fn create_commit_leaves_the_branch_alone_when_signing_fails() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        let head = add_commit(&repo, "initial commit");
        let base_branch = current_branch_name(&repo);
        let remote = test_remote(MockForge::new());
        let (_bare_dir, bare) = init_bare_remote(&repo, &remote);
        force_push_branch(&repo, &remote, &base_branch);
        let mut signer = MockSigner::new();
        signer
            .expect_sign()
            .returning(|_| Err(Error::other("no signature")));

        let mut forge = LocalRepo::new(dir.path(), Some(remote)).await.unwrap();
        forge.set_signer(Box::new(signer));
        let err = forge
            .create_commit(ResolvedCreateCommitRequest {
                target_branch: base_branch.clone(),
                message: "chore: release".into(),
                file_changes: vec![changelog_change()],
            })
            .await
            .unwrap_err();

        assert!(matches!(err, Error::Other(_)), "got: {err:?}");
        assert_eq!(branch_oid(&repo, &base_branch), head);
        assert_eq!(branch_oid(&bare, &base_branch), head);
    }

    #[tokio::test]
    async fn create_commit_keeps_commits_made_while_signing() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        add_commit(&repo, "initial commit");
        let base_branch = current_branch_name(&repo);
        let remote = test_remote(MockForge::new());
        let (_bare_dir, _bare) = init_bare_remote(&repo, &remote);
        force_push_branch(&repo, &remote, &base_branch);
        let repo_path = dir.path().to_path_buf();
        let mut signer = MockSigner::new();
        signer.expect_sign().returning(move |_| {
            let repo = git2::Repository::open(&repo_path).unwrap();
            add_commit(&repo, "made while signing");
            Ok("signature".into())
        });

        let mut forge = LocalRepo::new(dir.path(), Some(remote)).await.unwrap();
        forge.set_signer(Box::new(signer));
        let err = forge
            .create_commit(ResolvedCreateCommitRequest {
                target_branch: base_branch,
                message: "chore: release".into(),
                file_changes: vec![changelog_change()],
            })
            .await
            .unwrap_err();

        assert!(matches!(err, Error::GitError(_)), "got: {err:?}");
        let head = repo.head().unwrap().peel_to_commit().unwrap();
        assert_eq!(head.message().unwrap(), "made while signing");
    }

    #[tokio::test]
    async fn create_commit_keeps_the_commit_when_the_push_is_refused() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        let parent = add_commit(&repo, "initial commit");
        let default_branch = current_branch_name(&repo);
        create_branch(&repo, "develop", &default_branch).unwrap();
        switch_branch(&repo, "develop").unwrap();
        let remote = test_remote(MockForge::new());
        let (_bare_dir, bare) = init_bare_remote(&repo, &remote);
        // Git can't store both `develop` and `develop/existing`, so the push
        // of `develop` is refused.
        create_branch(&bare, "develop/existing", &current_branch_name(&bare))
            .unwrap();

        let forge = LocalRepo::new(dir.path(), Some(remote)).await.unwrap();
        let err = forge
            .create_commit(ResolvedCreateCommitRequest {
                target_branch: "develop".into(),
                message: "chore: release".into(),
                file_changes: vec![changelog_change()],
            })
            .await
            .unwrap_err();

        assert!(matches!(err, Error::PushRejected { .. }), "got: {err:?}");
        let head = repo.head().unwrap().peel_to_commit().unwrap();
        assert_eq!(head.message().unwrap(), "chore: release");
        assert_eq!(head.parent_id(0).unwrap(), parent);
    }

    #[tokio::test]
    async fn create_commit_keeps_the_commit_when_remote_is_unreachable() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        let parent = add_commit(&repo, "initial commit");
        let base_branch = current_branch_name(&repo);
        let remote = test_remote(MockForge::new());
        redirect_remote(&repo, &remote, &dir.path().join("missing"));

        let forge = LocalRepo::new(dir.path(), Some(remote)).await.unwrap();
        let err = forge
            .create_commit(ResolvedCreateCommitRequest {
                target_branch: base_branch,
                message: "chore: release".into(),
                file_changes: vec![changelog_change()],
            })
            .await
            .unwrap_err();

        assert!(matches!(err, Error::GitError(_)), "got: {err:?}");
        let head = repo.head().unwrap().peel_to_commit().unwrap();
        assert_eq!(head.message().unwrap(), "chore: release");
        assert_eq!(head.parent_id(0).unwrap(), parent);
    }

    #[tokio::test]
    async fn create_commit_is_refused_on_a_detached_head() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        let head = add_commit(&repo, "initial commit");
        let base_branch = current_branch_name(&repo);
        let remote = test_remote(MockForge::new());
        let (_bare_dir, bare) = init_bare_remote(&repo, &remote);
        force_push_branch(&repo, &remote, &base_branch);
        repo.set_head_detached(head).unwrap();

        let forge = LocalRepo::new(dir.path(), Some(remote)).await.unwrap();
        let err = forge
            .create_commit(ResolvedCreateCommitRequest {
                target_branch: base_branch.clone(),
                message: "chore: release".into(),
                file_changes: vec![changelog_change()],
            })
            .await
            .unwrap_err();

        assert!(matches!(err, Error::DetachedHead { .. }), "got: {err:?}");
        assert_eq!(repo.head().unwrap().target(), Some(head));
        assert!(!dir.path().join("CHANGELOG.md").exists());
        assert_eq!(branch_oid(&bare, &base_branch), head);
    }

    #[tokio::test]
    async fn create_commit_is_refused_on_another_branch() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        let head = add_commit(&repo, "initial commit");
        let base_branch = current_branch_name(&repo);
        let remote = test_remote(MockForge::new());
        let (_bare_dir, bare) = init_bare_remote(&repo, &remote);
        force_push_branch(&repo, &remote, &base_branch);
        create_branch(&repo, "feature", &base_branch).unwrap();
        switch_branch(&repo, "feature").unwrap();

        let forge = LocalRepo::new(dir.path(), Some(remote)).await.unwrap();
        let err = forge
            .create_commit(ResolvedCreateCommitRequest {
                target_branch: base_branch.clone(),
                message: "chore: release".into(),
                file_changes: vec![changelog_change()],
            })
            .await
            .unwrap_err();

        let Error::WrongBranch { branch, current } = err else {
            panic!("expected WrongBranch, got: {err:?}");
        };
        assert_eq!(branch, base_branch);
        assert_eq!(current, "feature");
        assert_eq!(branch_oid(&repo, "feature"), head);
        assert!(!dir.path().join("CHANGELOG.md").exists());
        assert_eq!(branch_oid(&bare, &base_branch), head);
    }

    #[test]
    fn push_ref_reports_the_refused_reference_and_reason() {
        let source_dir = TempDir::new().unwrap();
        let source = git2::Repository::init_bare(source_dir.path()).unwrap();
        let oid = add_commit(&source, "initial commit");
        tag_oid(&source, "v1.0.0", oid);

        let target_dir = TempDir::new().unwrap();
        let target = git2::Repository::init_bare(target_dir.path()).unwrap();
        let oid = add_commit(&target, "remote commit");
        // Git can't store both `v1.0.0` and `v1.0.0/existing`, so
        // the push of `v1.0.0` is refused.
        tag_oid(&target, "v1.0.0/existing", oid);

        let err = push_ref(
            &source,
            target_dir.path().to_str().unwrap(),
            &SecretString::from("token"),
            "+refs/tags/v1.0.0",
        )
        .unwrap_err();

        let Error::PushRejected { reference, reason } = err else {
            panic!("expected PushRejected, got: {err:?}");
        };
        assert_eq!(reference, "refs/tags/v1.0.0");
        assert!(!reason.is_empty());
    }

    #[tokio::test]
    async fn tag_commit_pushes_the_tag() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        let oid = add_commit(&repo, "initial commit");
        let remote = test_remote(MockForge::new());
        let (_bare_dir, bare) = init_bare_remote(&repo, &remote);

        let forge = LocalRepo::new(dir.path(), Some(remote)).await.unwrap();
        forge.tag_commit("v1.0.0", &oid.to_string()).await.unwrap();

        let tag = forge.get_tag("v1.0.0").await.unwrap().unwrap();
        assert_eq!(tag.sha, oid.to_string());
        let pushed = bare.find_reference("refs/tags/v1.0.0").unwrap();
        assert_eq!(pushed.peel_to_commit().unwrap().id(), oid);
    }

    #[tokio::test]
    async fn tag_commit_signs_the_tag() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        let oid = add_commit(&repo, "initial commit");
        add_commit(&repo, "second commit");
        let remote = test_remote(MockForge::new());
        let (_bare_dir, bare) = init_bare_remote(&repo, &remote);
        let key = signing_key();

        let mut forge = LocalRepo::new(dir.path(), Some(remote)).await.unwrap();
        forge.set_signer(ssh_signer(&key));
        forge.set_git_user(Some(GitUserConfig {
            name: "Release Bot".into(),
            email: "bot@example.com".into(),
        }));
        forge.tag_commit("v1.0.0", &oid.to_string()).await.unwrap();

        let pushed = bare.find_reference("refs/tags/v1.0.0").unwrap();
        let tag = pushed.peel_to_tag().unwrap();
        assert_eq!(tag.name().unwrap(), "v1.0.0");
        assert_eq!(tag.target_id(), oid);
        let tagger = tag.tagger().unwrap();
        assert_eq!(tagger.email().unwrap(), "bot@example.com");

        let odb = bare.odb().unwrap();
        let object = odb.read(tag.id()).unwrap();
        let object = str::from_utf8(object.data()).unwrap();
        let signature_start = object.find("-----BEGIN").unwrap();
        let (content, signature) = object.split_at(signature_start);
        assert!(content.ends_with("\n\nv1.0.0\n"), "got: {content}");
        key.public_key()
            .verify("git", content.as_bytes(), &signature.parse().unwrap())
            .unwrap();
    }

    #[tokio::test]
    async fn tag_commit_creates_no_tag_when_signing_fails() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        let oid = add_commit(&repo, "initial commit");
        let remote = test_remote(MockForge::new());
        let (_bare_dir, bare) = init_bare_remote(&repo, &remote);
        let mut signer = MockSigner::new();
        signer
            .expect_sign()
            .returning(|_| Err(Error::other("no signature")));

        let mut forge = LocalRepo::new(dir.path(), Some(remote)).await.unwrap();
        forge.set_signer(Box::new(signer));
        let err = forge
            .tag_commit("v1.0.0", &oid.to_string())
            .await
            .unwrap_err();

        assert!(matches!(err, Error::Other(_)), "got: {err:?}");
        assert!(repo.find_reference("refs/tags/v1.0.0").is_err());
        assert!(bare.find_reference("refs/tags/v1.0.0").is_err());
    }

    #[tokio::test]
    async fn tag_commit_refuses_an_invalid_name_when_signing() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        let oid = add_commit(&repo, "initial commit");
        let remote = test_remote(MockForge::new());
        let (_bare_dir, bare) = init_bare_remote(&repo, &remote);

        let mut forge = LocalRepo::new(dir.path(), Some(remote)).await.unwrap();
        forge.set_signer(ssh_signer(&signing_key()));
        let err = forge
            .tag_commit("-v1.0.0", &oid.to_string())
            .await
            .unwrap_err();

        assert!(matches!(err, Error::GitError(_)), "got: {err:?}");
        assert!(repo.find_reference("refs/tags/-v1.0.0").is_err());
        assert!(bare.find_reference("refs/tags/-v1.0.0").is_err());
    }

    #[tokio::test]
    async fn tag_commit_keeps_an_existing_tag_when_signing() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        let tagged = add_commit(&repo, "initial commit");
        tag_oid(&repo, "v1.0.0", tagged);
        let head = add_commit(&repo, "second commit");
        let remote = test_remote(MockForge::new());
        let (_bare_dir, _bare) = init_bare_remote(&repo, &remote);

        let mut forge = LocalRepo::new(dir.path(), Some(remote)).await.unwrap();
        forge.set_signer(ssh_signer(&signing_key()));
        forge
            .tag_commit("v1.0.0", &head.to_string())
            .await
            .unwrap_err();

        let tag = forge.get_tag("v1.0.0").await.unwrap().unwrap();
        assert_eq!(tag.sha, tagged.to_string());
    }

    #[tokio::test]
    async fn tag_commit_works_on_a_detached_head() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        let oid = add_commit(&repo, "initial commit");
        let remote = test_remote(MockForge::new());
        let (_bare_dir, bare) = init_bare_remote(&repo, &remote);
        repo.set_head_detached(oid).unwrap();

        let forge = LocalRepo::new(dir.path(), Some(remote)).await.unwrap();
        forge.tag_commit("v1.0.0", &oid.to_string()).await.unwrap();

        assert!(bare.find_reference("refs/tags/v1.0.0").is_ok());
    }

    #[tokio::test]
    async fn tag_commit_removes_the_local_tag_when_refused() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        let oid = add_commit(&repo, "initial commit");
        let remote = test_remote(MockForge::new());
        let (_bare_dir, bare) = init_bare_remote(&repo, &remote);
        // Git can't store both `v1.0.0` and `v1.0.0/existing`, so
        // the push of `v1.0.0` is refused.
        let bare_head = bare.head().unwrap().target().unwrap();
        tag_oid(&bare, "v1.0.0/existing", bare_head);

        let forge = LocalRepo::new(dir.path(), Some(remote)).await.unwrap();
        let err = forge
            .tag_commit("v1.0.0", &oid.to_string())
            .await
            .unwrap_err();

        assert!(matches!(err, Error::PushRejected { .. }), "got: {err:?}");
        assert!(forge.get_tag("v1.0.0").await.unwrap().is_none());
    }

    #[tokio::test]
    async fn tag_commit_removes_the_local_tag_when_remote_is_unreachable() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        let oid = add_commit(&repo, "initial commit");
        let remote = test_remote(MockForge::new());
        redirect_remote(&repo, &remote, &dir.path().join("missing"));

        let forge = LocalRepo::new(dir.path(), Some(remote)).await.unwrap();
        let err = forge
            .tag_commit("v1.0.0", &oid.to_string())
            .await
            .unwrap_err();

        assert!(matches!(err, Error::GitError(_)), "got: {err:?}");
        assert!(forge.get_tag("v1.0.0").await.unwrap().is_none());
    }

    #[tokio::test]
    async fn tag_commit_keeps_a_tag_that_already_exists() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        configure_git_user(&repo);
        let tagged = add_commit(&repo, "initial commit");
        tag_oid(&repo, "v1.0.0", tagged);
        let head = add_commit(&repo, "second commit");
        let remote = test_remote(MockForge::new());
        let (_bare_dir, _bare) = init_bare_remote(&repo, &remote);

        let forge = LocalRepo::new(dir.path(), Some(remote)).await.unwrap();
        forge
            .tag_commit("v1.0.0", &head.to_string())
            .await
            .unwrap_err();

        let tag = forge.get_tag("v1.0.0").await.unwrap().unwrap();
        assert_eq!(tag.sha, tagged.to_string());
    }

    #[tokio::test]
    async fn config_dirs_without_remote_lists_every_forge_directory() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        add_commit(&repo, "initial commit");

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();

        assert_eq!(
            forge.config_dirs(),
            [".github", ".gitlab", ".gitea", ".forgejo", ".azuredevops"]
        );
    }

    #[tokio::test]
    async fn config_dirs_with_remote_uses_the_remote_forge_directories() {
        const REMOTE_DIRS: &[&str] = &[".remote"];

        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        add_commit(&repo, "initial commit");

        let mut remote_forge = MockForge::new();
        remote_forge.expect_config_dirs().return_const(REMOTE_DIRS);

        let remote = test_remote(remote_forge);

        let forge = LocalRepo::new(dir.path(), Some(remote)).await.unwrap();

        assert_eq!(forge.config_dirs(), REMOTE_DIRS);
    }

    #[tokio::test]
    async fn pr_metadata_with_remote_uses_the_remote_forge_format() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        add_commit(&repo, "initial commit");

        let mut remote_forge = MockForge::new();
        remote_forge
            .expect_encode_pr_metadata()
            .withf(|json| json == "{}")
            .returning(|_| PrMetadataBlock {
                inline_content: String::new(),
                div_attribute: "data-remote".into(),
            });

        let remote = test_remote(remote_forge);

        let forge = LocalRepo::new(dir.path(), Some(remote)).await.unwrap();
        let block = forge.encode_pr_metadata("{}");

        assert_eq!(block.inline_content, "");
        assert_eq!(block.div_attribute, "data-remote");
    }

    #[tokio::test]
    async fn pr_metadata_without_remote_is_an_html_comment() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        add_commit(&repo, "initial commit");

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();
        let block = forge.encode_pr_metadata("{}");

        assert_eq!(block.inline_content, "<!--{}-->");
        assert_eq!(block.div_attribute, "");
    }

    #[tokio::test]
    async fn first_commit_lists_repo_relative_file_paths() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        std::fs::create_dir(dir.path().join("src")).unwrap();
        std::fs::write(dir.path().join("Cargo.toml"), "").unwrap();
        std::fs::write(dir.path().join("src/lib.rs"), "").unwrap();
        let mut index = repo.index().unwrap();
        index.add_path(Path::new("Cargo.toml")).unwrap();
        index.add_path(Path::new("src/lib.rs")).unwrap();
        index.write().unwrap();
        add_commit(&repo, "initial commit");

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();
        let commits = forge.get_commits(None, None).await.unwrap();

        let mut files = commits[0].files.clone();
        files.sort();
        assert_eq!(files, vec!["Cargo.toml", "src/lib.rs"]);
    }

    #[tokio::test]
    async fn short_id_is_first_eight_characters() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        let oid = add_commit(&repo, "initial commit");

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();
        let commits = forge.get_commits(None, None).await.unwrap();

        assert_eq!(commits[0].short_id, oid.to_string()[..8]);
    }

    #[tokio::test]
    async fn tag_prefix_is_matched_literally() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        let oid = add_commit(&repo, "initial commit");
        tag_oid(&repo, "my.pkg-v1.0.0", oid);
        tag_oid(&repo, "myXpkg-v2.0.0", oid);
        tag_oid(&repo, "c++-v3.0.0", oid);
        let branch = current_branch_name(&repo);

        let forge = LocalRepo::new(dir.path(), None).await.unwrap();
        let names = |tags: Vec<Tag>| -> Vec<String> {
            tags.into_iter().map(|t| t.name).collect()
        };

        let dotted = forge
            .get_latest_tags_for_prefix(
                "my.pkg-v",
                &branch,
                &VersionType::Semantic,
                None,
            )
            .await
            .unwrap();
        assert_eq!(names(dotted), vec!["my.pkg-v1.0.0"]);

        let plus = forge
            .get_latest_tags_for_prefix(
                "c++-v",
                &branch,
                &VersionType::Semantic,
                None,
            )
            .await
            .unwrap();
        assert_eq!(names(plus), vec!["c++-v3.0.0"]);
    }

    #[tokio::test]
    async fn get_release_comes_from_the_remote() {
        let dir = TempDir::new().unwrap();
        let repo = git2::Repository::init(dir.path()).unwrap();
        add_commit(&repo, "initial commit");

        let mut mock_forge = MockForge::new();
        mock_forge
            .expect_get_release()
            .withf(|tag| tag == "v1.0.0")
            .times(1)
            .returning(|_| {
                Ok(Some(ReleaseResponse {
                    notes: "the notes".into(),
                    ..Default::default()
                }))
            });

        let forge = LocalRepo::new(dir.path(), Some(test_remote(mock_forge)))
            .await
            .unwrap();

        let release = forge.get_release("v1.0.0").await.unwrap().unwrap();

        assert_eq!(release.notes, "the notes");
    }
}
