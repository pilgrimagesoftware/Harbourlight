# Harbourlight

Open-source desktop home for web applications. **Your web. Your space.**

## Layout

- `crates/harbourlight-config` — shared `AppConfig` (`harbourlight.json`) schema and validation.
- `crates/harbourlight-shell` — Tauri 2 runtime shell (`app.windows: []`); reads `harbourlight.json` at startup, isolates storage per app, and attaches native content blocking.
- `crates/harbourlight-gen` — library and CLI generating standalone macOS `.app` bundles from a prebuilt shell binary.
- `crates/harbourlight-blocker` — `adblock` 0.13.10 filter parsing and Apple Content Blocking JSON conversion.
- `docs/adr/` — Architecture Decision Records (`0000-template.md`, `README.md`).
- `docs/site/` — Jekyll user documentation site published to GitHub Pages.
- `docs/architecture.md` — crate architecture and runtime data flow.
- `docs/feasibility.md` — Tauri 2 feasibility spike findings and prototype results.
- `openspec/` — OpenSpec configuration, specifications, and change proposals.

## Workflow

- **Branching:** git-flow (`CONTRIBUTING.md`). Open PRs against `develop`; `master` holds released code and publishes `docs/site/` to GitHub Pages.
- **Formatting, running & checks:**
  ```sh
  make fmt    # nightly rustfmt
  make run    # build and launch harbourlight-shell (override NAME, URL, PROFILE_ID)
  make ci     # fmt-check, clippy -D warnings, cargo test --workspace
  ```
- **Rust conventions:** minimal external crate features, no unnecessary generics on public/inter-crate APIs, typed `thiserror` errors in library crates.
- **Copy & branding:** follow `docs/brand.md` — use British spelling consistently and avoid claiming unshipped features.
- **ADRs:** start new records as `proposed` using `docs/adr/0000-template.md` and append a row to `docs/adr/README.md`.
- **Docs site:** follow `docs/site/AGENTS.md`.
