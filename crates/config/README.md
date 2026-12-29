# releasaurus-config

Configuration types for [Releasaurus](https://releasaurus.rgon.io): the
`releasaurus.toml` file, its defaults, and the overrides callers can
apply at runtime.

`Config` is the root type and implements `Deserialize`. This crate
doesn't read files or talk to a forge.
