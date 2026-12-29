# releasaurus-analyzer

Commit analysis for [Releasaurus](https://releasaurus.rgon.io). Given a list
of commits and the current tag, `Analyzer` works out the next version
from conventional commits and writes the release notes.

It needs no forge client: you supply the commits. Set `body` on
`AnalyzerConfig` to a [Tera](https://docs.rs/tera) template, such as
`DEFAULT_BODY` from `releasaurus-config`. It is empty by default, which
gives empty release notes.
