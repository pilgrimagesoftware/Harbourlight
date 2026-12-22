---
id: ADR-0003
title: macOS 14 minimum for per-app storage isolation
status: accepted
date: 2026-12-20
tags: [macos, windows, linux, isolation, security]
---

# ADR-0003: macOS 14 minimum for per-app storage isolation

## Context

Every copy of `harbourlight-shell` shares the same compile-time Tauri
`identifier` (`app.harbourlight.shell`). Without explicit per-app storage
separation, cookies, `localStorage`, and logins would leak across wrapped apps.
On macOS, `data_directory` is ignored by WKWebView; persistent per-app storage
requires `profile_identifier([u8; 16])`, which maps to
`WKWebsiteDataStore(forIdentifier:)` and requires macOS 14+.

## Decision

We set the minimum supported macOS version to **14.0**
(`LSMinimumSystemVersion = 14.0`) and isolate every generated app using
`profile_identifier` derived from a per-app UUID (`profile_id` in
`harbourlight.json`). We do not provide a fallback for macOS 13 or older. On
Windows and Linux, we also set a per-app `data_directory` keyed by `profile_id`
under the OS app-data directory.

## Options considered

- **macOS 14+ with `profile_identifier`, `data_directory` on Windows/Linux** —
  chosen. Gives true persistent per-app isolation using supported Tauri 2.13+
  APIs. Verified on macOS 27.3 with two copied binaries holding separate cookies
  and `localStorage` across restarts.
- **Support macOS 13 and older with `incognito` store** — rejected because
  non-persistent storage breaks staying signed in to daily web apps.
- **Deprecated `data_store_identifier`** — rejected because it was deprecated
  in Tauri 2.13.0.

## Consequences

- macOS 13 and older are out of scope.
- Every generated app receives a stable UUID `profile_id` in
  `harbourlight.json` that must be preserved when updating or regenerating an
  app to keep existing logins intact.
- Two-process isolation on Windows and Linux still requires verification on
  those platforms.
