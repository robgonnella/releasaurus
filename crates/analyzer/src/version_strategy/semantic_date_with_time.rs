use crate::{
    result::Result,
    version_strategy::{
        context::Context, semantic_date::DateParts, traits::VersionStrategy,
    },
};
use releasaurus_forge::request::TagVersion;
use semver::{BuildMetadata, Version};

#[derive(Default)]
pub struct DateWithTimeVersionStrategy;

impl VersionStrategy for DateWithTimeVersionStrategy {
    fn calculate_next_version(&self, _ctx: &Context) -> Result<TagVersion> {
        let parts = DateParts::now();
        let mut version = Version::new(parts.year, parts.month, parts.day);
        version.build = BuildMetadata::new(&parts.time_build_metadata())?;
        Ok(TagVersion::Semantic(version))
    }
}
