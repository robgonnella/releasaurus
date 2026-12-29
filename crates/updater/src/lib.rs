//! Language-specific version file updaters.
//!
//! [`manager::UpdateManager`] is the entry point. Its `manifest_targets`
//! lists the manifests a package of a given release type may have. Set those
//! on each [`package::UpdaterPackage`], then pass the packages to
//! `get_file_changes_for_packages` to load the files and get the changes for
//! a release.

mod composite;
mod dispatch;
mod generic;
mod go;
mod helm;
mod java;
pub mod manager;
mod manifests;
mod node;
pub mod package;
mod php;
mod python;
mod result;
mod ruby;
mod rust;
mod traits;

pub use result::{Error, Result};
