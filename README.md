# bd-search

Rank borrowed text with bounded queries and stable results.

Use Query::parse once per edit. Scan borrows a stable slice, checks cancellation between rows and keeps at most N row IDs. Drop the scan on query changes. Request highlights only for the visible rows. The host bounds each row and decides which sources may be read.

## Try it

Use Rust 1.100.1 on Linux. This crate builds independently and has no Baby Dragon dependencies. The development version is unpublished. For a local application, add this checkout with `cargo add --path ../bd-search`.

```sh
cargo run --locked --example basic
cargo test --locked --all-features
./scripts/check
```

Read the [working example](examples/basic.rs), [architecture](docs/architecture.md) or [current checkpoint](HANDOFF.md). Run `cargo doc --locked --no-deps --all-features` for the public API.

## Contract

Offsets refer to the original UTF-8 string. Lower cost wins, equal costs preserve input order. A similarity percentage has meaning only for an explicit threshold. Invalid input cannot broaden a query.

## Query syntax

| Expression | Meaning |
| --- | --- |
| `dkr cmp` | Both fuzzy terms must match. Letters within a term stay in order. |
| `'reset` | Contiguous substring. The apostrophe is a prefix. Leave it open. |
| `!debug` | Exclude a fuzzy match. Use `!'debug` to exclude a substring. |
| `^sudo`, `.log$`, `^ready$` | Start, end, or entire row. Panels search the label plus any displayed value. |
| `re:^GPU[0-9]+$` | A single regex term. Expressions in this grammar cannot contain literal spaces within a term. |
| `~80 bluetoth` | Require at least 80% edit similarity to one word. |
| `wifi !debug \| btusb` | Either the first group or the second. Exclusions belong to their group. |

Nucleo ranks fuzzy matches. A gap penalty favors compact spans. A ranking score has no percentage meaning. Only an explicit similarity term shows a percentage. The matcher computes the Levenshtein edit distance between words, divides by the longer word length, subtracts that fraction from one, and rounds the percentage down. One missing letter out of nine gives 88%. Word boundaries include punctuation except underscore. Multiple positive similarity terms display the lowest of their best matches. Substring, anchor and similarity comparisons fold ASCII case. Regex matching uses its own flags.


Run `cargo bench --locked --bench filter` to compare the same 100,000 synthetic rows across four query styles.

## Find in a virtual document

`Find::literal(revision, lines, (row, byte_column), needle)` preserves spaces and returns consecutive non-overlapping matches on each line. `Find::query` returns the first highlight per qualifying line, including zero-width anchors for exclusion-only queries. Both use zero-based coordinates.

Call `advance(current_revision, 1024, |i| snapshot.line(i))` between input polls. A turn returns `Pending`, `Found`, `End` or `Stale`. Discard the cursor when the query, document identity or revision changes. A row budget limits calls to the provider. The host also needs a line-length policy to bound worst-case time.
