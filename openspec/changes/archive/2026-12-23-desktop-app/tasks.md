## 1. Implementation

- [x] 1.1 Create `crates/harbourlight-app` (`Cargo.toml`, `build.rs`, `tauri.conf.json`, icons including `icon.icns`)
- [x] 1.2 Implement `constants.rs`, `registry.rs`, `commands.rs`, `lib.rs`, and `main.rs`
- [x] 1.3 Build minimal Harbourlight-branded UI (`ui/index.html`, `ui/app.css`, `ui/app.js`)
- [x] 1.4 Add `tests/registry.rs` covering atomic persistence, bundled shell lookup, and create/delete lifecycle

## 2. Packaging & Verification

- [x] 2.1 Update `.github/workflows/package.yml` to build `Harbourlight.app` + `.dmg` via `cargo-packager` on macOS and include `harbourlight-app` in Linux/Windows archives
- [x] 2.2 Record ADR-0009 (`proposed`) and update `AGENTS.md`, `docs/architecture.md`
- [x] 2.3 Verify `make fmt && make ci`, `openspec validate --all`, `actionlint`, and local `cargo packager` `.app` layout + `codesign --verify --deep --strict` (DMG Finder AppleScript step timed out headless here; runs on `macos-latest` CI)
