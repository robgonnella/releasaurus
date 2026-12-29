//! Domain types shared by the release pipeline's library crates.
//!
//! Nothing here talks to a forge. Keep it that way: crates that only
//! need these types depend on this crate to avoid the forge clients.

mod commit;
mod file;
mod link;
mod result;
mod tag;

pub use commit::{
    ForgeCommit, ForgeCommitBuilder, ForgeCommitBuilderError, ForgeCommitPR,
};
pub use file::{FileChange, FileLoader, FileUpdateType};
pub use link::LinkStyle;
pub use result::{Error, Result};
pub use tag::{Tag, TagVersion};
