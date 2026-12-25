# Architecture Decision Records

Each ADR captures one architectural decision, the options weighed, and the
consequences. New records start `proposed` and flip to `accepted` once the
decision survives contact with the code. A reversed decision is a new ADR that
supersedes the old one; accepted records are not edited.

Copy `0000-template.md`, pick the next four-digit number, and add a row below.

| ADR | Title | Status | Decision | Date |
| --- | ----- | ------ | -------- | ---- |
| [0001](0001-git-flow.md) | Git-flow branching model | accepted | `develop` integration branch, `master` release-only, PRs against `develop` | 2026-12-20 |
| [0002](0002-tauri-2-shell-and-generator.md) | Prebuilt Tauri 2 shell and per-app bundle generator | accepted | Copy a prebuilt Tauri 2 shell that reads `harbourlight.json` at startup with no default window | 2026-12-20 |
| [0003](0003-macos-14-profile-isolation.md) | macOS 14 minimum for per-app storage isolation | accepted | Use `profile_identifier` on macOS 14+ (no fallback for 13 or older) and `data_directory` on Windows/Linux | 2026-12-20 |
| [0004](0004-adblock-native-content-blocking.md) | Native per-platform ad and tracker blocking via `adblock` | accepted | Compile rules with `adblock` 0.13.10 into `WKContentRuleList` on macOS, filter store on Linux, and `WebResourceRequested` on Windows | 2026-12-20 |
| [0005](0005-adhoc-local-bundle-signing.md) | Ad-hoc local signing for generated macOS bundles | accepted | Ad-hoc sign generated `.app` bundles locally last; keep Developer ID/notarisation open for shared distribution | 2026-12-20 |
| [0006](0006-per-list-cached-content-blockers.md) | Compile one cached `WKContentRuleList` per filter list | accepted | Load `blocklists/*.txt` separately and cache each under a SHA-256 content-hash identifier | 2026-12-21 |
| [0007](0007-shared-updatable-filter-lists.md) | Shared updatable filter lists outside app bundles | accepted | Fetch EasyList/EasyPrivacy on demand into `<app_data_dir>/Harbourlight/blocklists/` in background (>7 days); support `--blocklists` in generator | 2026-12-21 |
| [0008](0008-cross-platform-bundle-generator.md) | Cross-platform app generation for Windows and Linux | accepted | Add `--target macos\|linux\|windows` producing `.app` (macOS), portable dir + `.desktop` (Linux), and portable dir + `.lnk` (Windows) | 2026-12-21 |
| [0009](0009-desktop-app-and-dmg-packaging.md) | Desktop launcher app and macOS DMG packaging | accepted | Add Tauri 2 `harbourlight-app` bundling `harbourlight-shell` and package macOS `.app` + `.dmg` via `cargo-packager` | 2026-12-22 |
| [0010](0010-in-app-update-checking.md) | In-app update checking via GitHub Releases and Homebrew detection | accepted | Query GitHub `releases/latest` with configurable enable/frequency settings and surface Homebrew command or release link | 2026-12-24 |
| [0011](0011-curated-web-app-presets.md) | Curated web-app presets served from Rust without bundled logos | accepted | Store `DEFAULT_PRESETS` once in `harbourlight-app/src/presets.rs` and serve via `list_presets` IPC without third-party logos | 2026-12-24 |
| [0012](0012-no-paid-developer-id-signing.md) | Ad-hoc macOS signing without paid Developer ID or notarisation | accepted | Keep ad-hoc signing permanently unless Apple removes the paywall; resolves open decision in ADR-0005 | 2026-12-24 |
| [0013](0013-1password-extension-feasibility.md) | 1Password browser extension feasibility and native autofill guidance | accepted | Do not promise extension hosting today; document platform limits and Quick Access / `op` CLI alternatives | 2026-12-24 |
| [0014](0014-editing-apps-and-site-favicons.md) | In-place app editing with preserved profiles and optional site favicon fetching | accepted | Regenerate bundles via `update_app` keeping `profile_id`/`bundle_id`/existing icon; opt-in bounded favicon fetch via `favicon.rs` | 2026-12-24 |
| [0015](0015-postillion-issue-reporting.md) | In-app issue reporting via headless Postillion and Help menu | accepted | Reuse Postillion (`default-features = false`) behind **Help → Report Issue…** and native `<dialog>` | 2026-12-24 |
