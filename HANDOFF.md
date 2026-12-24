# bd-search checkpoint · 2026-12-17

Add Find for cooperative literal and structured document search. Reject stale revisions before reading any lines.

The package boundary is the borrowed query and scan API. The isolated consumer receives the same implementation through bd-ui. Search has no display, shell or provider dependency.

**Development branch.** Rank borrowed text with bounded queries and stable results.

Read [src/query.rs](src/query.rs) and [tests/scan.rs](tests/scan.rs) for the current contract. Use `./scripts/check` for formatting, type checks, Clippy, tests, Rustdoc and the example. The ecosystem checkpoint tracks the separate archive consumer test.

**Next investigation.** Compare chunk sizes on long multilingual histories. Measure p95 and p99 input-to-result latency, cancellation delay and retained capacity before changing the matcher.
