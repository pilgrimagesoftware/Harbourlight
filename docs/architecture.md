# Harbourlight architecture

Harbourlight pairs a single prebuilt **runtime shell** with a **bundle
generator** so users can wrap web applications into standalone desktop apps
without compiling Rust.

## Workspace crates

| Crate | Purpose | Key dependencies |
| --- | --- | --- |
| `harbourlight-app` | Tauri 2 desktop launcher and creator; manages `apps.json` and `settings.json`, exposes curated presets, checks GitHub Releases, invokes `harbourlight-gen`, and bundles `harbourlight-shell`. | `tauri` 2, `reqwest` (`blocking`, `native-tls`), `harbourlight-config`, `harbourlight-gen`, `serde`, `serde_json`, `url`, `uuid` |
| `harbourlight-config` | Parses and validates `harbourlight.json` (`name`, `url`, `profile_id`). | `serde`, `serde_json`, `thiserror`, `url`, `uuid` |
| `harbourlight-shell` | Runs one Tauri 2 window per generated app with isolated storage, native content blocking, and background filter-list refresh. | `tauri` 2, `reqwest` (`blocking`, `native-tls`), `harbourlight-config`, `harbourlight-blocker` |
| `harbourlight-gen` | Creates standalone macOS `.app` bundles, Linux portable folders (`.desktop`), and Windows portable folders (`.exe` + `.lnk`). | `clap`, `harbourlight-config`, `serde_json`, `thiserror`, `url`, `uuid` |
| `harbourlight-blocker` | Parses Adblock Plus filter syntax, converts rules to Apple Content Blocking JSON, and defines subscription metadata/validation. | `adblock` 0.13.10 (`content-blocking`), `serde_json`, `sha2`, `thiserror` |

## Runtime startup flow (macOS)

1. `harbourlight-shell` locates `harbourlight.json` beside the executable or in
   `../Resources/` (standard macOS `.app` bundle layout).
2. `harbourlight-shell` loads filter lists in precedence order: per-app
   `blocklists/*.txt` (beside the executable or in `../Resources/`), per-app
   `blocklist.txt`, shared `<app_data_dir>/Harbourlight/blocklists/*.txt`, and
   finally `harbourlight_blocker::default_filter_list()`.
3. Tauri creates the window initially on `about:blank` with
   `profile_identifier` set from `config.profile_bytes()` (requiring macOS
   14.0+, mapped to `WKWebsiteDataStore(forIdentifier:)`).
4. For each `FilterList`, `harbourlight-shell` computes a stable identifier
   (`app.harbourlight.blocker.<slug>.<sha256[..16]>`) and checks
   `WKContentRuleListStore::lookUpContentRuleListForIdentifier:` first. On a
   cache hit it attaches the cached list without invoking `adblock`; on a miss
   it converts via `harbourlight-blocker`, compiles, and attaches it to
   `WKUserContentController`.
5. Once every list settles (cached, compiled, or failed), the window navigates
   to `config.url` so the first request cannot race rule compilation and the
   window is never left blank.
6. When no per-app override is active, a detached background thread refreshes
   missing or stale (>7 days) EasyList and EasyPrivacy files in
   `<app_data_dir>/Harbourlight/blocklists/` using atomic writes and payload
   validation; updates apply on the next launch.

## Bundle generation flow (`harbourlight-gen`)

`--target` selects `macos`, `linux`, or `windows` (defaulting to the host OS).
All targets share input validation (`AppConfig`, `shell_bin`, optional
`blocklists/`, `bundle_id`, `--overwrite`) and atomic staging in a sibling
temporary directory cleaned up on error.

- **macOS (`<out>/<Name>.app`)**: `Contents/MacOS/harbourlight-shell`
  (`0o755`), `Contents/Resources/harbourlight.json`, optional
  `AppIcon.icns` (copied or converted from `.png` on macOS via
  `sips` + `iconutil`), optional `Contents/Resources/blocklists/*.txt`, and
  `Contents/Info.plist` (`LSMinimumSystemVersion = 14.0`, XML-escaped). Ad-hoc
  signed last with `codesign --force --deep --sign -` unless `--no-sign`.
- **Linux (`<out>/<Name>/`)**: `harbourlight-shell` (`0o755`),
  `harbourlight.json`, optional `icon.png`/`icon.svg`, optional
  `blocklists/*.txt`, and `<bundle_id>.desktop` (Desktop Entry 1.5 with
  escaped `Name=` and quoted `Exec=` pointing at the final absolute path).
- **Windows (`<out>/<Name>/`)**: `harbourlight-shell.exe`,
  `harbourlight.json`, optional `icon.ico`, optional `blocklists/*.txt`, and
  on Windows hosts `<Name>.lnk` created via PowerShell `WScript.Shell` using
  environment variables (skipped with a notice when cross-generating from
  macOS/Linux).

## Platform matrix

| Capability | macOS 14+ | Windows | Linux |
| --- | --- | --- | --- |
| Storage isolation | `profile_identifier` (`WKWebsiteDataStore`) — verified | `data_directory` + `profile_identifier` — unverified | `data_directory` — unverified |
| Ad/tracker blocking | `WKContentRuleList` — verified | `WebResourceRequested` + `adblock::Engine` — unverified | `WebKitUserContentFilterStore` — unverified |
| App generator | `harbourlight-gen` `.app` + ad-hoc sign — verified | `harbourlight-gen --target windows` (`.exe` + `.lnk`) | `harbourlight-gen --target linux` (dir + `.desktop`) |

See [docs/adr/](adr/README.md) for the recorded architectural decisions and
[docs/feasibility.md](feasibility.md) for spike measurements.
