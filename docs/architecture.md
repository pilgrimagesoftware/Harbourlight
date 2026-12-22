# Harbourlight architecture

Harbourlight pairs a single prebuilt **runtime shell** with a **bundle
generator** so users can wrap web applications into standalone desktop apps
without compiling Rust.

## Workspace crates

| Crate | Purpose | Key dependencies |
| --- | --- | --- |
| `harbourlight-config` | Parses and validates `harbourlight.json` (`name`, `url`, `profile_id`). | `serde`, `serde_json`, `thiserror`, `url`, `uuid` |
| `harbourlight-shell` | Runs one Tauri 2 window per generated app with isolated storage, native content blocking, and background filter-list refresh. | `tauri` 2, `reqwest` (`blocking`, `native-tls`), `harbourlight-config`, `harbourlight-blocker` |
| `harbourlight-gen` | Creates a standalone macOS `.app` bundle from a prebuilt shell binary, config, icon, optional filter lists, and `Info.plist`. | `clap`, `harbourlight-config`, `serde_json`, `thiserror`, `url`, `uuid` |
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

## Bundle generation flow (macOS)

1. `harbourlight-gen` validates `name`, `url` (`http`/`https`), `bundle_id`, and
   `shell_bin` path.
2. It stages the `.app` bundle in a sibling temporary directory (cleaned up on
   error):
   - `Contents/MacOS/harbourlight-shell` (mode `0o755` on Unix)
   - `Contents/Resources/harbourlight.json`
   - `Contents/Resources/AppIcon.icns` (copied from `.icns`, or converted from
     `.png` on macOS via `sips` + `iconutil`)
   - `Contents/Resources/blocklists/*.txt` (optional, copied via `--blocklists`)
   - `Contents/Info.plist` (`LSMinimumSystemVersion = 14.0`, XML-escaped)
3. On macOS, it ad-hoc signs the staged bundle last with
   `codesign --force --deep --sign -` (unless `--no-sign` is passed).
4. It moves the staged bundle into place (refusing to replace an existing
   bundle unless `--overwrite` is passed).

## Platform matrix

| Capability | macOS 14+ | Windows | Linux |
| --- | --- | --- | --- |
| Storage isolation | `profile_identifier` (`WKWebsiteDataStore`) — verified | `data_directory` + `profile_identifier` — unverified | `data_directory` — unverified |
| Ad/tracker blocking | `WKContentRuleList` — verified | `WebResourceRequested` + `adblock::Engine` — planned | `WebKitUserContentFilterStore` — planned |
| Bundle generator | `harbourlight-gen` `.app` + ad-hoc sign — verified | Planned | Planned |

See [docs/adr/](adr/README.md) for the recorded architectural decisions and
[docs/feasibility.md](feasibility.md) for spike measurements.
