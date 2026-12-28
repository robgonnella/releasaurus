/**
 * These are optional and provided as a way for consumers to dynamically
 * modify config based on cli options
 */
use std::collections::HashMap;

use crate::config::{
    prerelease::PrereleaseStrategy, repository::RewordedCommit,
    versioning::VersionType,
};

/// Runtime overrides for a specific named package.
///
/// Applied on top of global overrides and the package's TOML
/// config. Only `Some` values take effect; `None` means "use the
/// resolved default."
#[derive(Debug, Clone)]
pub struct PackageOverrides {
    pub tag_prefix: Option<String>,
    pub prerelease_suffix: Option<String>,
    pub prerelease_strategy: Option<PrereleaseStrategy>,
    pub version_type: Option<VersionType>,
}

/// Runtime overrides that apply to all packages.
///
/// Typically sourced from CLI flags. Only `Some` values take
/// effect.
#[derive(Debug, Clone, Default)]
pub struct GlobalOverrides {
    pub base_branch: Option<String>,
    pub tag_prefix: Option<String>,
    pub prerelease_suffix: Option<String>,
    pub prerelease_strategy: Option<PrereleaseStrategy>,
    pub version_type: Option<VersionType>,
}

#[derive(Debug, Clone, Default)]
pub struct CommitModifiers {
    /// Commit sha (or prefix) to skip when calculating next version and
    /// generating changelog. Matches any commit whose SHA starts with the
    /// provided value
    pub skip_shas: Vec<String>,
    /// Rewords commit messages for targeted shas when generated changelog.
    /// Each SHA can be a prefix - matches any commit whose SHA starts with the
    /// provided value
    pub reword: Vec<RewordedCommit>,
}

/// Package name used as the key in override and config maps.
pub type PackageName = String;

/// Lookup table for finding package overrides by package name
pub type PackageOverridesHash = HashMap<PackageName, PackageOverrides>;
