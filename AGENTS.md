# Working on bd-search

Rank borrowed text with bounded queries and stable results.

1. Check `git status -sb`, recent commits and [HANDOFF.md](HANDOFF.md). Preserve local work.
2. Start in [src/query.rs](src/query.rs) and [tests/scan.rs](tests/scan.rs). Read [ownership](docs/architecture.md) when the change touches another subsystem. Keep requests narrow and examples synthetic.
3. Offsets refer to the original UTF-8 string. Lower cost wins, equal costs preserve input order. A similarity percentage has meaning only for an explicit threshold. Invalid input cannot broaden a query.
4. Keep modules focused. Use a `//!` ownership header, Rustdoc for public APIs, blank lines between decisions and comments explaining constraints or unusual behavior. Format with Rustfmt.
5. Run `./scripts/check`. Check callers for changed behavior and document any missed coverage. Never collect credentials, personal logs or session material as test data.
6. Review the staged diff. Include `Agent:` and `Requested-by:` trailers on each commit. Keep commits local unless publishing is explicitly requested.

Next design question — Compare chunk sizes on long multilingual histories. Measure p95 and p99 input-to-result latency, cancellation delay and retained capacity before changing the matcher.
