//! Language-specific version file updaters.
//!
//! [`manager::UpdateManager`] orchestrates manifest loading and
//! file change generation. [`traits::FileUpdater`] is the trait
//! implemented by each language module. [`dispatch::Updater`]
//! selects the right updater at runtime using static dispatch.

mod composite;
pub mod dispatch;
pub mod generic;
pub mod go;
pub mod helm;
pub mod java;
pub mod manager;
pub mod manifests;
pub mod node;
pub mod package;
pub mod php;
pub mod python;
pub mod result;
pub mod ruby;
pub mod rust;
pub mod traits;

pub use result::{Error, Result};
