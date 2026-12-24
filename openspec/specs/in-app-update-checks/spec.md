# In-App Update Checks Specification

## Purpose

Defines configurable update checking in `harbourlight-app` against GitHub
Releases, strict release URL allow-listing, and macOS Homebrew cask detection.

## Requirements

### Requirement: Configurable automatic update checks
`harbourlight-app` SHALL persist `auto_check_updates` (boolean, default `true`),
`update_check_frequency` (`daily`, `weekly`, or `monthly`, default `daily`),
and `last_update_check` (optional Unix epoch seconds) in
`<app_data_dir>/Harbourlight/settings.json`. Existing files missing the new
fields SHALL load cleanly with those defaults.

#### Scenario: Automatic checks disabled
- **WHEN** `auto_check_updates` is `false`
- **THEN** startup `check_for_updates(force = false)` returns `Ok(None)` without
  issuing an HTTP request, even if `last_update_check` is absent or expired

#### Scenario: Automatic checks respect configured frequency
- **WHEN** `auto_check_updates` is `true` and `last_update_check` is older than
  `daily` (24 h), `weekly` (7 d), or `monthly` (30 d)
- **THEN** `is_check_due` returns `true`; before the interval elapses it returns
  `false`

#### Scenario: Manual check overrides disabled or recent state
- **WHEN** the user triggers **Check for updates** (`force = true`)
- **THEN** `harbourlight-app` queries GitHub Releases regardless of
  `auto_check_updates` or `last_update_check` and reports either the available
  update, up-to-date status, or an error message

#### Scenario: Reject invalid frequency
- **WHEN** `set_update_preferences` receives a frequency other than `daily`,
  `weekly`, or `monthly`
- **THEN** it returns an error without mutating `settings.json`

### Requirement: Safe release checking and URL allow-listing
`harbourlight-app` SHALL query
`https://api.github.com/repos/pilgrimagesoftware/Harbourlight/releases/latest`
with a 15-second timeout and 1 MiB body limit, compare stable
`MAJOR.MINOR.PATCH` versions only (ignoring prerelease tags containing `-`), and
allow `open_release_url` to launch only HTTPS URLs on `github.com` under
`/pilgrimagesoftware/Harbourlight/releases`.

#### Scenario: Prerelease or disallowed URL
- **WHEN** a release tag contains `-` (for example `v0.6.0-rc1`)
- **THEN** `parse_release_json` returns `UpdateError::InvalidVersion`
- **AND** `open_release_url` rejects any URL outside
  `https://github.com/pilgrimagesoftware/Harbourlight/releases`

### Requirement: Platform-aware upgrade guidance
On macOS 14+, when the running executable resides inside an `.app` bundle under
`/Applications` or `~/Applications` and a Homebrew Caskroom receipt exists,
`harbourlight-app` SHALL report `install_method: "homebrew"` and provide the
copyable command `brew upgrade --cask harbourlight`. On development builds,
direct macOS DMG installs, Linux, and Windows, it SHALL report
`install_method: "direct"` and link to the GitHub Releases page.

#### Scenario: Development build ignores Caskroom receipt
- **WHEN** `harbourlight-app` runs from a build directory (for example
  `target/debug/`) on a Mac where `/opt/homebrew/Caskroom/harbourlight` exists
- **THEN** `detect_install_method` returns `InstallMethod::Direct`
