## [0.9.0] - 2026-12-27

### 🚀 Features

- *(app)* Detect and rebuild outdated generated apps

### 🐛 Bug Fixes

- *(app)* Guard rebuild path, dedupe ids, merge registry on save
- *(app)* Improve update bar accessibility, layout and busy state
- *(app,shell)* Use transparent squircle app icon for macOS Dock
- *(app)* Serialize registry-mutating IPC commands
- *(app)* Guard rebuild overwrite against symlinks, foreign paths and collisions
- *(app)* Cache bundled shell hash and list apps off the main thread
- *(app)* Address PR #90 review findings
- *(release)* Strip v from winget version, pass release-tag, scope token

### 🚜 Refactor

- *(app)* Address PR #79 review follow-ups and code smells
- *(app)* Address PR #88 low-severity and UX follow-ups

### 🧪 Testing

- *(app)* Use host-appropriate icon fixture in rebuild test

### ⚙️ Miscellaneous Tasks

- *(release)* Merge master into develop after v0.8.2
- *(release)* Add WinGet manifest templates and gated winget job
## [0.8.2] - 2026-12-26

### 🐛 Bug Fixes

- *(app,gen)* Enable Report Issue ACL and default bundle icons

### ⚙️ Miscellaneous Tasks

- *(release)* Merge master into develop after v0.8.1
## [0.8.1] - 2026-12-26

### 🐛 Bug Fixes

- *(app)* Confirm removal and recreate missing bundles

### ⚙️ Miscellaneous Tasks

- *(release)* Merge master into develop after v0.8.0
## [0.8.0] - 2026-12-25

### 🚀 Features

- *(app)* Add Help -> Report Issue dialog backed by Postillion (#63)

### 🐛 Bug Fixes

- *(app)* Use dedicated edit dialog and enlarge window (#62, #64)

### 📚 Documentation

- *(specs)* Document dedicated edit dialog and window sizing (#62, #64)

### ⚙️ Miscellaneous Tasks

- *(release)* Merge master into develop after v0.7.0
- Accept ADR-0015 and archive postillion-issue-reporting
## [0.7.0] - 2026-12-24

### 🚀 Features

- *(app)* Add option to use site favicon as app icon
- *(app)* Add in-place app editing, ADR-0014, OpenSpec, and docs

### 🐛 Bug Fixes

- *(docs)* Resolve CodeQL js/xss-through-dom in version selector

### 📚 Documentation

- *(adr)* Accept ADR-0013 (#47)

### ⚙️ Miscellaneous Tasks

- *(release)* Merge master into develop after v0.6.0
- Accept ADR-0014, archive spec, and clean up release metadata
## [0.6.0] - 2026-12-24

### 🚀 Features

- *(homebrew)* Add tap template, release job, and install docs
- *(theme)* Support light, dark, and system colour scheme (#48)
- *(presets)* Add curated common web-app presets (#49)
- *(updates)* Check GitHub Releases and detect Homebrew installs (#45)
- *(updates)* Add enable/frequency settings, ADR-0010, OpenSpec, and docs

### 📚 Documentation

- *(passkeys)* Document WebAuthn support and constraints (#46)
- *(presets)* Add ADR-0011, OpenSpec change, and architecture update
- Accept ADRs 10-11, archive specs, resolve signing, and record #47
- *(1password)* Detail macOS 15.4 WKWebExtension and signature hurdles

### ⚙️ Miscellaneous Tasks

- *(release)* Merge master into develop after v0.5.0
## [0.5.0] - 2026-12-24

### 🚀 Features

- *(app)* Add Tauri 2 desktop launcher and macOS DMG packaging

### 🐛 Bug Fixes

- *(ci)* Pass --repo when uploading SHA256SUMS to release

### 📚 Documentation

- *(site)* Add prebuilt release download links and checksum steps
- Accept ADR-0009, archive desktop-app, and document DMG install

### ⚙️ Miscellaneous Tasks

- *(release)* Merge master into develop after v0.4.0
## [0.4.0] - 2026-12-23

### 🚀 Features

- *(updater)* Support ETag and If-Modified-Since conditional GET

### 🐛 Bug Fixes

- Name

### 📚 Documentation

- *(openspec)* Archive completed changes and sync specs

### 🚜 Refactor

- *(gen)* Split lib.rs into platform modules

### 🎨 Styling

- Apply pinned rustfmt configuration

### ⚙️ Miscellaneous Tasks

- *(release)* Merge master into develop after v0.3.0
- *(release)* Package release archives and checksums per platform
- *(conventions)* Add check scripts, rustfmt pin, audit, and docs
## [0.3.0] - 2026-12-22

### 🚀 Features

- *(blocker)* Add shared updatable EasyList/EasyPrivacy subscriptions
- *(blocker)* Prune stale WKContentRuleListStore cache entries
- *(gen)* Add Windows and Linux app generation targets

### 🐛 Bug Fixes

- *(gen)* Show full help and examples when invoked without args

### 📚 Documentation

- Mark ADR-0001 through ADR-0006 accepted
- Accept ADR-0007 and include --blocklists in CLI example
- Mark ADR-0008 accepted

### ⚙️ Miscellaneous Tasks

- *(release)* Merge master into develop after v0.2.0
- *(make)* Add run target for harbourlight-shell
- Expand run-* targets
- Rename license file
## [0.2.0] - 2026-12-22

### 🚀 Features

- Add Linux WebKitGTK and Windows WebView2 content blockers

### 🐛 Bug Fixes

- Make FilterEngine Send+Sync and use webkit2gtk-sys filter store
- Pin ruby-version 3.4 in docs-pages workflow
- Set explicit read-only permissions in ci workflow
- Wrap WebView2 Request/Uri/Method calls in unsafe

### ⚙️ Miscellaneous Tasks

- Trigger tag-release on push to master and pin 945accd
# Changelog

All notable changes to Harbourlight will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-21

### Added
- `harbourlight-config` crate for shared `harbourlight.json` schema and validation.
- `harbourlight-shell` Tauri 2 runtime shell loading `harbourlight.json` at startup with per-app storage isolation (`profile_identifier` on macOS 14+, `data_directory` on Windows/Linux).
- `harbourlight-gen` library and CLI for generating and ad-hoc signing standalone macOS `.app` bundles.
- `harbourlight-blocker` crate powered by `adblock` 0.13.10 with macOS `WKContentRuleList` support, `blocklists/*.txt` per-list compilation, and SHA-256 `WKContentRuleListStore` caching.
- ADRs (`docs/adr/0001`–`0006`), OpenSpec changes (`openspec/`), architecture and feasibility docs, and Jekyll user documentation site (`docs/site/`) with GitHub Pages Actions workflow.
- GitHub Actions CI (fmt, clippy, tests across macOS/Ubuntu/Windows) and isolated `release` environment release workflows.

### Fixed
- Removed 1 px black border artifact from `assets/harbourlight.png`, saved as real RGBA PNG, and regenerated `icon.png` and 6-size `icon.ico`.
