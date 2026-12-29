# releasaurus-forge

Forge clients for [Releasaurus](https://releasaurus.rgon.io): GitHub, GitLab,
Gitea, Forgejo, and Azure DevOps, plus local git repositories.

Each client implements the `Forge` trait, which covers commits, tags,
pull requests, and releases. Implement it yourself to support another
platform. `ForgeManager` wraps any `Forge` with caching and dry-run
support.

Enable the `test-support` feature to get `MockForge` in your own tests.
