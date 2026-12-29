use regex::Regex;
use releasaurus_analyzer::release::Release;
use releasaurus_config::release_type::ReleaseType;
use releasaurus_forge::request::Tag;
use releasaurus_updater::package::{
    ManifestTarget, UpdaterPackage, UpdaterSubPackage,
};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// A sub-package sharing its parent's release tag and changelog but
/// receiving its own independent manifest updates.
#[derive(Debug, Default, Clone, Serialize)]
pub struct ReleasableSubPackage {
    pub name: String,
    /// Normalized, repo-relative directory. Manifest ownership is
    /// derived from it.
    pub path: PathBuf,
    pub release_type: ReleaseType,
    pub manifest_targets: Vec<ManifestTarget>,
}

impl From<&ReleasableSubPackage> for UpdaterSubPackage {
    fn from(value: &ReleasableSubPackage) -> Self {
        Self {
            name: value.name.clone(),
            path: value.path.clone(),
            release_type: value.release_type,
            manifest_targets: value.manifest_targets.clone(),
        }
    }
}

/// Package ready for manifest updates and PR creation, with a
/// computed next-version tag, changelog notes, and loaded manifest
/// file content.
#[derive(Debug, Default, Clone)]
pub struct ReleasablePackage {
    pub name: String,
    /// Normalized, repo-relative directory. Manifest ownership is
    /// derived from it.
    pub path: PathBuf,
    pub release_type: ReleaseType,
    pub tag: Tag,
    pub notes: String,
    pub tag_compare_link: String,
    pub sha_compare_link: String,
    pub sub_packages: Vec<ReleasableSubPackage>,
    pub manifest_targets: Vec<ManifestTarget>,
    pub additional_manifest_targets: Vec<(ManifestTarget, Regex)>,
}

impl From<&ReleasablePackage> for UpdaterPackage {
    fn from(value: &ReleasablePackage) -> Self {
        Self {
            name: value.name.clone(),
            path: value.path.clone(),
            release_type: value.release_type,
            tag: value.tag.clone(),
            sub_packages: value.sub_packages.iter().map(From::from).collect(),
            manifest_targets: value.manifest_targets.clone(),
            additional_manifest_targets: value
                .additional_manifest_targets
                .clone(),
        }
    }
}

/// Serializable form of a releasable package including full commit
/// history. Used for the `get next-release` command and for writing
/// release metadata to a file.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct SerializableReleasablePackage {
    /// The name of this package
    pub name: String,
    pub path: PathBuf,
    pub release_type: ReleaseType,
    pub release: Release,
    #[serde(skip)]
    pub sub_packages: Vec<ReleasableSubPackage>,
    #[serde(skip)]
    pub manifest_targets: Vec<ManifestTarget>,
    #[serde(skip)]
    pub additional_manifest_targets: Vec<(ManifestTarget, Regex)>,
}
