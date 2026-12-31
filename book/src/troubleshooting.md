# Troubleshooting

Common issues and how to diagnose them. If your problem isn't covered
here, check the
[GitHub issues](https://github.com/robgonnella/releasaurus/issues).

## Inspect Before You Run

`get next-release` shows exactly what Releasaurus would do — version,
included commits, and release notes — without making any changes. It's
the fastest way to debug version detection, tag matching, and config:

```bash
releasaurus get next-release --repo "https://github.com/owner/repo"

# Or fully offline against a local checkout
releasaurus get next-release --forge local --repo "."
```

For deeper diagnostics, add `--debug` (or `--dry-run`, which also enables
debug). See [Testing Modes](./commands.md#testing-modes).

## Releasaurus doesn't find existing tags

Usually a **tag prefix mismatch** — the package's `tag_prefix` must match
your existing tags:

```toml
[[package]]
path = "."
tag_prefix = "v"   # for v1.0.0; use "api-v" for api-v1.0.0; "" for 1.0.0
```

If no matching tag exists, Releasaurus treats it as a first release and
analyzes up to `first_release_search_depth` commits (default 400). Raise
it for a fuller first changelog, or lower it for speed. This affects
**only** the first release — once a matching tag exists, all commits back
to that tag are analyzed.

If the tag exists and the prefix matches, the repository may have more
recent tags than `tag_search_depth` (default 100) covers, for example
tags from other packages. Raise it, or set it to `0` to search all tags.

## "Authentication failed" / 401 Unauthorized

1. **Confirm the token is set** for the forge you're targeting
   (`echo $GITHUB_TOKEN`), or pass `--token` explicitly.
2. **Check the scopes** — see
   [required token scopes](./configuration-reference.md#required-token-scopes).
3. **Check expiration** — regenerate if expired.

## "Repository not found" with a valid repo

The token lacks access, or the URL is wrong.

1. **Verify the URL format**, e.g.
   `--repo "https://github.com/owner/repository"`.
2. **Confirm the token's account** has access to the repository.
3. **Reproduce offline** to rule out config issues:

   ```bash
   git clone https://github.com/owner/repo && cd repo
   releasaurus get next-release --forge local --repo "."
   ```

## "must finish previous release first"

`release-pr` found a merged-but-not-yet-tagged release PR. Run `release`
first to tag it, then `release-pr`. In CI, always order the two commands
`release` → `release-pr` in a single job — see
[CI/CD Integration](./ci-cd-integration.md).

## "repository path ... is not owned by current user"

In [hybrid mode](./commands.md#hybrid-mode-local-git--remote-forge),
Releasaurus only opens a checkout that belongs to the user it runs as. In
a container that is often `root`, while the checkout belongs to someone
else.

- **With `docker run`:** run as the owner of the checkout by adding
  `--user "$(id -u):$(id -g)"`.
- **In a CI job that runs inside the `-alpine` image:** mark the checkout
  as safe before running Releasaurus, from the root of the checkout:

  ```bash
  git config --global --add safe.directory "$PWD"
  ```

- **With the GitHub, Gitea, and Forgejo action:** use v1.5.0 or later,
  which does this for you.

## "cannot locate local branch" or "... must be checked out"

Hybrid mode needs the base branch checked out as a local branch, but some
CI systems check out a commit instead. `release-pr`, `release-direct`,
`start-next`, and `auto_start_next` also stop if you are on a different
branch. Switch to the base branch before running Releasaurus:

```bash
git switch -C main origin/main
```

See [CI/CD Integration](./ci-cd-integration.md) for complete GitLab and
Azure examples.

## "Push of ... was rejected"

In hybrid mode, the server refused the branch or tag that Releasaurus
pushed. The usual causes are branch protection, tag protection, or a push
rule. The error includes the server's reason, and any further explanation
from the server is logged just before it.

Allow the token's account to push that branch or tag, then run `release` or
`release-pr` again.

If you run again in the same checkout, check these first:

- **The base branch was refused:** the checkout still has the commit that
  was not pushed. The log names that commit and the one before it. Look at
  what it contains, then remove it, or use a fresh clone:

  ```bash
  git show --stat <commit>
  git reset --keep <commit before it>
  ```

  `--keep` stops if it would overwrite changes you have not committed.
  Anything you had staged is part of the commit, so check for that first.
- **The tag is already on the server:** run `git fetch --tags`.
- **The tag is in your checkout but not on the server:** versions before
  v1.5.0 could leave one behind. Delete it with `git tag -d <tag>`.

## "For signed Web commits, the commit must be equal to the author"

GitLab is set to sign web commits, and the `git_user` email in your
`releasaurus.toml` does not belong to the token's user. Either:

- remove `git_user`, so commits are made as the token's user, or
- change its `email` to a confirmed address of that user.

See [Commit signing and `git_user`][signing].

[signing]: ./configuration-reference.md#commit-signing-and-git_user

## Getting Help

When opening an issue, include: debug output (with secrets removed), your
repository structure, the exact command, expected vs. actual behavior,
your OS, `releasaurus --version`, and your forge platform and hosting
type.
