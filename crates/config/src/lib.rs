//! TOML configuration types and runtime overrides.
//!
//! The root TOML config is [`Config`]. Callers layer runtime
//! overrides from [`overrides`] on top of it.

pub mod changelog;
pub mod defaults;
pub mod merge;
pub mod overrides;
pub mod package;
pub mod prerelease;
pub mod release_type;
pub mod repository;
mod result;
mod toml;
pub mod versioning;

pub use result::{Error, Result};
pub use toml::{
    Config, ConfigBuilder, ConfigBuilderError, DEFAULT_CONFIG_FILE,
};
