use regex::Regex;
use releasaurus_config::release_type::ReleaseType;
use releasaurus_forge::request::Tag;
use serde::Serialize;
use std::path::PathBuf;

/// A single manifest file path to load from the forge.
#[derive(Debug, Clone, Serialize)]
pub struct ManifestTarget {
    /// The file path relative to the package path
    pub path: PathBuf,
    /// The base name of the file path
    pub basename: String,
}

/// A sub-package sharing its parent's release tag but receiving its own
/// independent manifest updates.
#[derive(Debug, Default, Clone, Serialize)]
pub struct UpdaterSubPackage {
    pub name: String,
    pub path: PathBuf,
    pub release_type: ReleaseType,
    pub manifest_targets: Vec<ManifestTarget>,
}

/// Package ready for manifest updates and PR creation, with a
/// computed next-version tag, changelog notes, and loaded manifest
/// file content.
#[derive(Debug, Default, Clone)]
pub struct UpdaterPackage {
    pub name: String,
    pub path: PathBuf,
    pub release_type: ReleaseType,
    pub tag: Tag,
    pub sub_packages: Vec<UpdaterSubPackage>,
    pub manifest_targets: Vec<ManifestTarget>,
    pub additional_manifest_targets: Vec<(ManifestTarget, Regex)>,
}
