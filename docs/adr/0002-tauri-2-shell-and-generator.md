---
id: ADR-0002
title: Prebuilt Tauri 2 shell and per-app bundle generator
status: proposed
date: 2026-12-20
tags: [architecture, tauri, shell, generator]
---

# ADR-0002: Prebuilt Tauri 2 shell and per-app bundle generator

## Context

Harbourlight wraps web applications as standalone desktop apps across macOS,
Linux, and Windows with low idle memory and isolated per-app storage. We need a
runtime stack and packaging strategy that does not require a Rust toolchain on
every end user's machine when creating a new wrapped app.

## Decision

We use Tauri 2 (pinned to `2.x`; 3.0 is alpha) as a single prebuilt runtime
shell (`harbourlight-shell`) paired with a generator (`harbourlight-gen`). The
shell ships with no default window (`app.windows: []`), reads
`harbourlight.json` at startup (beside the executable or in macOS
`Contents/Resources/`), and constructs its own window programmatically from that
configuration. Each generated app copies the prebuilt shell and supplies its
own configuration, metadata, and icon.

## Options considered

- **Tauri 2 prebuilt shell + generator** — chosen. Uses the OS webview
  (WebKit / WebView2 / WebKitGTK) for small bundles and low memory, avoids
  recompiling per app, and avoids relying on `Context::config_mut()` for title
  and URL overrides.
- **Recompile a Tauri app per wrapped website** — rejected because requiring
  users to install Rust and compile per app is slow and fragile.
- **Electron / Chromium per app** — rejected due to high disk and idle memory
  overhead per wrapped app.
- **Tauri 3** — rejected for now because it is still alpha.

## Consequences

- End users generate new apps quickly without compiling Rust.
- The Tauri `identifier` baked into `harbourlight-shell` is identical across
  copied apps, so per-app storage isolation must be configured explicitly per
  window (see ADR-0003).
- Runtime configuration (`harbourlight.json`) is shared via the
  `harbourlight-config` crate so the shell and generator validate the same
  schema.
