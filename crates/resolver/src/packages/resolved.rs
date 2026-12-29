use regex::Regex;
use releasaurus_analyzer::config::AnalyzerConfig;
use releasaurus_config::{
    release_type::ReleaseType, versioning::VersioningConfig,
};
use std::path::PathBuf;

/// Compiled version of AdditionalManifest with pre-compiled regex.
///
/// This is populated during config resolution to avoid repeated
/// regex compilation during manifest processing.
#[derive(Debug, Clone)]
pub struct CompiledAdditionalManifest {
    /// Basename for the file
    pub basename: String,
    /// The path to the manifest file relative to package path
    pub full_path: PathBuf,
    /// The compiled regex to use to match and replace versions
    pub version_regex: Regex,
}

/// A fully resolved package configuration ready for processing.
///
/// This type represents a package after all configuration sources
/// have been merged and validated. All optional values have been
/// resolved to concrete values, paths have been normalized, and
/// complex configurations (like analyzer config) have been built.
#[derive(Debug, Clone)]
pub struct ResolvedPackage {
    pub name: String,
    pub normalized_workspace_root: PathBuf,
    pub normalized_full_path: PathBuf,
    pub release_type: ReleaseType,
    pub tag_prefix: String,
    pub sub_packages: Vec<ResolvedPackage>,
    pub normalized_additional_paths: Vec<PathBuf>,
    pub additional_manifests: Vec<CompiledAdditionalManifest>,
    pub aggregate_prereleases: bool,
    pub analyzer_config: AnalyzerConfig,
    pub versioning_config: VersioningConfig,
    pub commit_message_template: String,
    pub pr_title_template: String,
}
