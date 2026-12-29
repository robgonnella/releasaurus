# releasaurus-orchestrator

The [Releasaurus](https://releasaurus.rgon.io) release pipeline.
`Orchestrator` reads commits, opens release pull requests, tags merged
releases, and publishes them.

To run the whole pipeline, depend on `releasaurus-core` instead: it
includes this crate and everything needed to set it up.
