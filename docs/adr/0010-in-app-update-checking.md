---
id: ADR-0010
title: In-app update checking via GitHub Releases and Homebrew detection
status: accepted
date: 2026-12-24
tags: [desktop-app, updates, homebrew, security]
---

# ADR-0010: In-app update checking via GitHub Releases and Homebrew detection

## Context

Harbourlight ships as a macOS `.dmg` (also distributed through
`pilgrimagesoftware/homebrew-tap`), Linux `.tar.gz` archives, and a Windows
`.zip` archive. Users need to know when a new stable release is available and
how to upgrade cleanly without relying on manual polling. At the same time,
macOS builds are currently ad-hoc signed rather than notarised with a Developer
ID certificate (`ADR-0005`), so automatic in-place binary replacement would
lack a verified signing chain.

## Decision

`harbourlight-app` checks
`https://api.github.com/repos/pilgrimagesoftware/Harbourlight/releases/latest`
directly (reusing the workspace's `reqwest` 0.13.5 dependency with a 15-second
timeout and 1 MiB body limit) and compares stable `MAJOR.MINOR.PATCH` tags
against its compiled-in version (`env!("CARGO_PKG_VERSION")`). Prerelease tags
containing `-` are ignored.

- **User control:** Automatic background checks are enabled by default with a
  configurable frequency (`daily`, `weekly`, or `monthly`) and an enable/disable
  toggle persisted atomically in `<app_data_dir>/Harbourlight/settings.json`.
  Manual checks via **Check for updates** always run on demand even when
  automatic checks are disabled.
- **Upgrade paths:** On macOS, when the running binary resides inside an `.app`
  bundle under `/Applications` or `~/Applications` and a Homebrew Caskroom
  receipt exists (`/opt/homebrew/Caskroom/harbourlight` or
  `/usr/local/Caskroom/harbourlight`), the update banner surfaces a copyable
  `brew upgrade --cask harbourlight` command alongside the release link. All
  other installs (direct DMG, development builds, Linux, Windows) show a
  **View release** button restricted to HTTPS URLs under
  `https://github.com/pilgrimagesoftware/Harbourlight/releases`.

## Options considered

- **Tauri updater plugin (`tauri-plugin-updater`)** — rejected for now because
  it requires a dedicated update-signing key and infrastructure, and macOS
  builds are still ad-hoc signed (`ADR-0005`). Revisit once Developer ID
  signing and notarisation are adopted.
- **Homebrew-only upgrades** — rejected because it misses direct DMG, Linux,
  and Windows users.
- **Unconditional background checks without settings** — rejected because users
  should be able to disable outbound update requests or choose how often they
  run.
- **Executing `brew upgrade --cask harbourlight` directly** — deferred because
  Homebrew 7 trust prompts, sudo/lock contention, or non-interactive GUI
  environments can fail silently; presenting a copyable command is predictable
  and safe.

## Consequences

- Zero new crates are added to `Cargo.lock` (`reqwest` is already bundled by
  `harbourlight-shell`).
- Users stay in control of outbound version checks (`auto_check_updates` and
  `update_check_frequency`).
- Unauthenticated GitHub API requests share the per-IP rate limit (60 req/hr),
  mitigated by persisting `last_update_check` and enforcing the configured
  cooldown.
- Generated web-app bundles are not updated in place by this mechanism;
  refreshing their embedded `harbourlight-shell` without losing custom icons
  remains future work.
