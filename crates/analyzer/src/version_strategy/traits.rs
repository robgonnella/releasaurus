use releasaurus_forge::request::TagVersion;

use crate::{result::Result, version_strategy::context::Context};

/// Trait for calculating the next version based on commits and current state.
pub trait VersionStrategy {
    /// Calculate the next version given the current context.
    fn calculate_next_version(&self, ctx: &Context) -> Result<TagVersion>;
}
