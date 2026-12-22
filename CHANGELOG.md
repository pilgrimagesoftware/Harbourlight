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
