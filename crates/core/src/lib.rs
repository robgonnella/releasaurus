//! # releasaurus-core
//!
//! Core library powering [Releasaurus] release automation. Use this
//! crate to embed the full release pipeline in your own Rust tooling
//! without taking a dependency on the CLI binary.
//!
//! It contains no code of its own: each module below re-exports one of
//! the library crates that make up the pipeline.
//!
//! ## Architecture
//!
//! ```text
//! Orchestrator          (pipeline entry point)
//!   └─ ResolvedConfig   (merged, validated settings)
//!        └─ ResolvedPackageHash (resolved package configs)
//!   └─ ForgeManager     (caching + dry-run wrapper)
//!        └─ Forge       (GitHub / GitLab / Gitea / Local)
//! ```
//!
//! ## Quick start
//!
//! ```rust,no_run
//! use std::{collections::HashMap, error::Error, rc::Rc};
//! use releasaurus_core::{
//!     config::overrides::{CommitModifiers, GlobalOverrides},
//!     forge::{
//!         config::{RepoUrl, Scheme},
//!         config_loader::load_config,
//!         github::Github,
//!         manager::{ForgeManager, ForgeOptions},
//!         traits::Forge,
//!     },
//!     orchestrator::Orchestrator,
//!     resolver::Resolver,
//! };
//!
//! #[tokio::main]
//! async fn main() -> Result<(), Box<dyn Error>> {
//!     let url = RepoUrl {
//!         scheme: Scheme::Https,
//!         host: "github.com".into(),
//!         owner: "my-org".into(),
//!         name: "my-repo".into(),
//!         path: "my-org/my-repo".into(),
//!         port: None,
//!         token: None,
//!     };
//!
//!     // 1. Build a forge client.
//!     let mut forge: Box<dyn Forge> =
//!         Box::new(Github::new(url, None).await?);
//!
//!     // 2. Load releasaurus.toml from the repository. This has to happen
//!     //    before the manager is built: it carries the search depths the
//!     //    forge is configured with.
//!     let config = Rc::new(load_config(&*forge, None, None).await?);
//!
//!     forge.set_commit_search_depth(
//!         config.repository.first_release_search_depth,
//!     );
//!     forge.set_tag_search_depth(config.repository.tag_search_depth);
//!     forge.set_git_user(config.repository.git_user.clone());
//!
//!     let forge_manager =
//!         ForgeManager::new(forge, ForgeOptions { dry_run: false });
//!
//!     // 3. Resolve packages and build config.
//!     let resolved_config = Resolver::builder()
//!         .toml_config(Rc::clone(&config))
//!         .repo_name(forge_manager.repo_name())
//!         .repo_default_branch(forge_manager.default_branch())
//!         .release_link_base_url(
//!             forge_manager.release_link_base_url().clone(),
//!         )
//!         .compare_link_base_url(
//!             forge_manager.compare_link_base_url().clone(),
//!         )
//!         .link_style(forge_manager.link_style())
//!         .global_overrides(GlobalOverrides::default())
//!         .package_overrides(HashMap::new())
//!         .commit_modifiers(CommitModifiers::default())
//!         .build()?
//!         .resolve(config.packages.clone())?;
//!
//!     // 4. Build the orchestrator and run the pipeline.
//!     let orchestrator = Orchestrator::builder()
//!         .config(resolved_config)
//!         .forge(Rc::new(forge_manager))
//!         .build()?;
//!
//!     // 5. Inspect the projected releases before acting on them.
//!     for pkg in orchestrator.get_next_releases(None).await? {
//!         println!("{} → {}", pkg.name, pkg.release.tag.name);
//!     }
//!
//!     orchestrator.create_release_prs(None).await?;
//!
//!     Ok(())
//! }
//! ```
//!
//! ## Modules
//!
//! - [`config`] — TOML configuration types and deserialization;
//!   [`config::overrides`] holds the runtime override types callers
//!   supply from CLI flags
//! - [`types`] — tags, commits, file changes, and links shared by the
//!   modules below
//! - [`forge`] — [`Forge`][forge::traits::Forge] trait and platform
//!   implementations; [`forge::config_loader`] reads `releasaurus.toml`
//!   from the repository before the manager is built
//! - [`resolver`] — merges TOML config, CLI overrides, and defaults
//!   into a [`resolver::ResolvedConfig`] holding the resolved
//!   [`resolver::ResolvedPackage`]s
//! - [`analyzer`] — commit analysis, version detection, and changelog
//!   generation
//! - [`updater`] — language-specific manifest updates
//! - [`orchestrator`] — runs the pipeline; all release operations flow
//!   through [`Orchestrator`][orchestrator::Orchestrator]
//!
//! Each module has its own `Error` type.
//!
//! [Releasaurus]: https://releasaurus.rgon.io

pub use releasaurus_analyzer as analyzer;
pub use releasaurus_config as config;
pub use releasaurus_forge as forge;
pub use releasaurus_orchestrator as orchestrator;
pub use releasaurus_resolver as resolver;
pub use releasaurus_types as types;
pub use releasaurus_updater as updater;

/// Compiles the Rust examples in the book's library API page.
#[cfg(doctest)]
#[doc = include_str!("../../../book/src/library-api.md")]
struct LibraryApiExamples;
