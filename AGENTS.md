# Harbourlight

Open-source desktop home for web applications. **Your web. Your space.**

## Layout

- `crates/harbourlight-app` — Tauri 2 desktop launcher and web-app creator (`Harbourlight.app` / `.dmg`); bundles `harbourlight-shell` and tracks created apps in `apps.json`.
- `crates/harbourlight-config` — shared `AppConfig` (`harbourlight.json`) schema and validation.
- `crates/harbourlight-shell` — Tauri 2 runtime shell (`app.windows: []`); reads `harbourlight.json` at startup, isolates storage per app, attaches native content blocking, and refreshes shared EasyList/EasyPrivacy lists in the background.
- `crates/harbourlight-gen` — library and CLI generating standalone macOS `.app` bundles, Linux portable folders (`.desktop`), and Windows portable folders (`.exe` + `.lnk`).
- `crates/harbourlight-blocker` — `adblock` 0.13.10 filter parsing, Apple Content Blocking JSON conversion, SHA-256 identifiers, and subscription validation.
- `docs/adr/` — Architecture Decision Records (`0000-template.md`, `README.md`).
- `docs/site/` — Jekyll user documentation site published to GitHub Pages.
- `docs/architecture.md` — crate architecture and runtime data flow.
- `docs/feasibility.md` — Tauri 2 feasibility spike findings and prototype results.
- `openspec/` — OpenSpec configuration, specifications, and change proposals.
- `scripts/` — CI quality-gate scripts (`check-file-size.sh`, `check-declared-modules.sh`, `check-action-pins.sh`).
- `.claude/rules/rust-structure.md` — workspace maintainability and structure rules.

## Branches, Worktrees, and Commits

- **Branching:** git-flow (`CONTRIBUTING.md`). `develop` is integration; `master` is release-only and publishes `docs/site/` to GitHub Pages.
- **Worktrees:** do code changes in a dedicated git worktree under `../Worktrees/` on a feature branch (`feature/<name>`, `fix/<name>`, `docs/<name>`, `chore/<name>`, `refactor/<name>`). Never commit straight to `develop` or `master`.
- **Conventional Commits:** `type(scope): description` (e.g. `feat(gen): ...`, `fix(blocker): ...`, `docs: ...`, `ci(release): ...`). Commits are signed; never bypass signing or hooks.
- **PR preflight:** confirm the PR base is `develop` for normal work (`master` is for `release/*` and `hotfix/*` only). Keep PRs focused and merge with a merge commit.

## Running Checks Locally

```sh
make fmt             # format with pinned nightly rustfmt (run twice internally)
make fmt-check       # verify formatting against rustfmt.toml
make size-check      # fail on any .rs file over 500 lines
make declared-check  # fail on any undeclared .rs file under crates/*/src/
make pins-check      # fail on any unpinned third-party workflow `uses:`
make lint            # cargo clippy --workspace --all-targets -- -D warnings
make test            # cargo test --workspace
make build           # cargo build --workspace
make ci              # full gate (all checks above)
make run-shell       # build and launch harbourlight-shell (override NAME, URL, PROFILE_ID)
make run-gen         # build and run harbourlight-gen
```

`rustfmt.toml` enables unstable options, so formatting is pinned to `RUSTFMT_NIGHTLY` in `Makefile` (`rustup toolchain install $(make -s print-rustfmt-nightly) --profile minimal --component rustfmt`). CI runs the same pin plus `cargo fetch --locked`, `--locked` clippy/test/build, and `cargo audit`.

## Conventions

See `.claude/rules/rust-structure.md` for full details:

- **No `.rs` file over 500 lines** (`make size-check`). Split by concern, not line count.
- **No orphaned files** (`make declared-check`) and **no crate-wide `allow`**.
- **Minimal crate features**; typed `thiserror` errors in library crates; no unnecessary generics on public/inter-crate APIs.
- **All third-party workflow `uses:` pinned to 40-hex commit SHAs** (`make pins-check`).
- **Copy & branding:** follow `docs/brand.md` — British spelling in user-facing docs and copy, calm tone, no claims about unshipped features.
- **ADRs:** start new records as `proposed` from `docs/adr/0000-template.md` and append a row to `docs/adr/README.md`. Accepted ADRs are never edited.
- **Docs site:** follow `docs/site/AGENTS.md`. Update `docs/site/` whenever user-visible behaviour changes.
- **Dependabot:** `.github/dependabot.yaml` opens weekly grouped PRs targeting `develop` for `cargo` and `github-actions`.
