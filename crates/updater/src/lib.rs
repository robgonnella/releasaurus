//! Language-specific version file updaters.
//!
//! [`manager::UpdateManager`] is the entry point: it lists the manifests a
//! package of a given release type may have, then loads them and generates
//! the file changes for a release. [`package`] holds the types it takes and
//! returns.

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
