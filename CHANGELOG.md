# Change history

## 0.5.0-dev · 2026-12-17 · unreleased

Add Find for cooperative literal and structured document search. Reject stale revisions before reading any lines.

Record the Rust baseline and Cargo package metadata. Verify the archive as the only search dependency of an isolated UI consumer.

## 0.5.0-dev · 2026-12-16 · unreleased

Derived from the tracked Weft source at `9ec77472c43c595b4a873b20128f6551098765f3`. Earlier history remains in the original repository.

Use Query::parse once per edit. Scan borrows a stable slice, checks cancellation between rows and keeps at most N row IDs. Drop the scan on query changes. Request highlights only for the visible rows. The host bounds each row and decides which sources may be read.
