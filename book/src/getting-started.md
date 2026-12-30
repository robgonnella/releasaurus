# Getting Started

Install Releasaurus and cut your first release in a few minutes.

## Install

### Pre-built binary (recommended)

From github releases: <https://github.com/robgonnella/releasaurus/releases>

Or via [cargo-binstall](https://github.com/cargo-bins/cargo-binstall):

```bash
cargo install cargo-binstall
cargo binstall releasaurus
```

### From crates.io

Compiles from source:

```bash
cargo install releasaurus
```

### Aqua

```bash
aqua g -i robgonnella/releasaurus
```

### Mise

```bash
mise use aqua:robgonnella/releasaurus
```

```toml
# mise.toml
[tools]
"aqua:robgonnella/releasaurus" = "<version>"
```

### Docker

```bash
docker pull rgonnella/releasaurus:latest
docker run --rm rgonnella/releasaurus:latest --help
```

Each release publishes two images:

| Tag             | Contains                       | Use it for                                   |
| --------------- | ------------------------------ | -------------------------------------------- |
| `vX.X.X`        | Only the `releasaurus` binary  | `docker run`                                 |
| `vX.X.X-alpine` | The binary, a shell, and `git` | CI systems that run your script in the image |

`latest` is the plain image and may be a prerelease. There is no
`latest-alpine` tag, so pin a version to use the Alpine image. Pinning is
a good idea in CI with either image.

The Alpine image includes `git` from v1.5.0, for any git commands in your
own scripts. Releasaurus doesn't need it, so
[hybrid mode](./commands.md#hybrid-mode-local-git--remote-forge) works
with both images.

You can also download a binary directly from the
[releases page](https://github.com/robgonnella/releasaurus/releases), or
build from source — see [Contributing](./contributing.md). Confirm the
install with `releasaurus --version`.

## Preview Without Any Risk

Run Releasaurus against a local checkout to see what it would do — no
token, no config, no changes:

```bash
cd /path/to/your/repo
releasaurus release-pr --forge local --repo "."
```

The output shows the next version and the generated changelog without
touching your repository. See
[Local & Dry-Run Modes](./commands.md#testing-modes) for more.

## Cut Your First Release

### 1. Set an access token

Releasaurus picks the right variable from the `--forge` you use:

```bash
export GITHUB_TOKEN="ghp_your_token_here"    # GitHub
export GITLAB_TOKEN="glpat_your_token_here"  # GitLab
export GITEA_TOKEN="your_token_here"         # Gitea
```

Every token variable and its required scopes are listed in the
[Configuration Reference](./configuration-reference.md#environment-variables).

### 2. Open a release PR

```bash
releasaurus release-pr --repo "https://github.com/your-org/your-repo"
```

This analyzes your commits, picks the next version, generates a
changelog, and opens a pull request. (`--forge` is inferred for known
hosts like `github.com`; pass it explicitly for self-hosted instances.)

### 3. Merge, then publish

After reviewing and merging the PR:

```bash
releasaurus release --repo "https://github.com/your-org/your-repo"
```

This tags the release commit and publishes the release on your forge.

## Add Version File Updates (Optional)

By default Releasaurus only writes changelogs and tags. To also bump
versions in your manifests (`package.json`, `Cargo.toml`, etc.), add a
`releasaurus.toml` at the repository root:

```toml
[[package]]
path = "."
release_type = "node"  # or rust, python, java, php, ruby, go, helm, generic
```

Prefer a tidier root? The file can also live in `.config/` or your forge's
directory, such as `.github/` — see
[Where to Put It](./configuration.md#where-to-put-it).

See [Configuration](./configuration.md) for monorepos, prereleases,
changelog customization, and the full option list.

## Next Steps

- **[Commands](./commands.md)** — all commands, overrides, and the
  `start-next` and `get` commands.
- **[CI/CD Integration](./ci-cd-integration.md)** — automate with GitHub
  Actions, GitLab CI, and more.
- **[Troubleshooting](./troubleshooting.md)** — common issues and fixes.
