# Search ownership

Use Query::parse once per edit. Scan borrows a stable slice, checks cancellation between rows and keeps at most N row IDs. Drop the scan on query changes. Request highlights only for the visible rows. The host bounds each row and decides which sources may be read.

## Invariant

Offsets refer to the original UTF-8 string. Lower cost wins, equal costs preserve input order. A similarity percentage has meaning only for an explicit threshold. Invalid input cannot broaden a query.

## Change one behavior

Start with [src/query.rs](../src/query.rs). Reproduce it in [tests/scan.rs](../tests/scan.rs) before changing the implementation. Run `cargo run --locked --example basic` for a small working example.

Direct sibling dependencies in the manifest — None. Other packages resolve through Cargo.lock.

## Current integration

The package boundary is the borrowed query and scan API. The isolated consumer receives the same implementation through bd-ui. Search has no display, shell or provider dependency.
