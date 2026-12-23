---
paths:
  - "crates/**"
---

# Structure and maintainability rules for the Rust workspace

Rules adopted from our sister Rust desktop apps (`Knot`, `Fernrohr`, `Libri`)
and enforced in CI where possible.

## File size: 500 lines, enforced

`make size-check` fails above 500 lines per `.rs` file under `crates/`, and CI
runs it. Do not raise `RUST_FILE_LINE_LIMIT` to make a change fit.

When a file approaches the limit, split it **by concern, not by line count**:

- Group related items that answer one question (e.g. per-platform modules).
- Give each new module a doc comment describing what it owns.
- Re-export from the parent so the public surface stays unchanged.
- Move colocated `#[cfg(test)] mod tests` to a sibling `tests.rs` before
  splitting clean production code.

## Visibility: widen only as far as needed

When moving items between sibling modules, widen visibility to `pub(super)` or
`pub(crate)` — never `pub` unless it belongs in the crate's public API.

## No crate-wide `allow`

Do not add `#![allow(dead_code)]` or similar crate-wide suppressions. If an
item genuinely needs an `allow`, place it on that item with a comment explaining
why. Gate platform-specific helpers with `#[cfg(...)]` rather than suppressing
dead-code warnings.

## Orphaned files

Rust silently ignores `.rs` files that no `mod` declares. `make declared-check`
catches any undeclared file under `crates/*/src/`. Keep `mod` declarations
sorted and preserve every entry from both sides when resolving merge conflicts.

## `mod.rs` declares; it does not implement

If a module uses a `mod.rs`, keep it to module docs, declarations, and
re-exports. Put implementation in sibling files named for what they do.

## Constants live in `constants.rs`

Decision values (timeouts, refresh intervals, path/file names, bundle version
defaults, rule-list prefixes) belong in a crate's `constants.rs` (or a single
named module), not repeated inline across files.

## Dependencies and errors

- Only enable required features on external crates.
- Prefer typed `thiserror` error enums in library crates over stringly errors.
- Avoid unnecessary generics on public or inter-crate APIs.
- Keep `harbourlight-blocker` free of HTTP/TLS dependencies; network fetching
  belongs in `harbourlight-shell`.
- Keep `Cargo.lock` current — CI runs `cargo fetch --locked` and `--locked`
  builds/tests, plus `cargo audit`.

## Startup latency and signing

- Never block initial navigation on network requests (filter-list updates run
  on a background thread and take effect on the next launch).
- Never mutate files inside a signed macOS `.app` bundle's `Contents/Resources/`
  at runtime; mutable state belongs under `<app_data_dir>/Harbourlight/`.

## Workflow pins and formatting

- Pin every third-party GitHub Action and reusable workflow to a full 40-hex
  commit SHA with a trailing version comment (`# vX.Y.Z`). Enforced by
  `make pins-check`.
- Format with the pinned nightly rustfmt (`RUSTFMT_NIGHTLY` in `Makefile`) and
  `rustfmt.toml`. Run `make fmt` before committing.
