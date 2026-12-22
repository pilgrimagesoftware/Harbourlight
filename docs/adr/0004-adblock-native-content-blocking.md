---
id: ADR-0004
title: Native per-platform ad and tracker blocking via adblock
status: accepted
date: 2026-12-20
tags: [adblock, webview, macos, linux, windows]
---

# ADR-0004: Native per-platform ad and tracker blocking via `adblock`

## Context

One of Harbourlight's core principles is "No ads. No nonsense." Neither Tauri nor
wry exposes a cross-platform request-blocking API, so blocking network requests
requires native hooks via `with_webview` on each platform.

## Decision

We centralise filter parsing and rule conversion in a shared
`harbourlight-blocker` crate powered by `adblock` 0.13.10 (MPL-2.0) and attach
native platform blockers in `harbourlight-shell`:

- **macOS**: Compile rules with `adblock`'s `content-blocking` feature into
  Apple Content Blocking JSON, compile via `WKContentRuleListStore`, and attach
  via `WKUserContentController`. Start the webview on `about:blank` and
  navigate only inside the compile completion handler so initial requests
  cannot race rule compilation.
- **Linux** (planned): `WebKitUserContentFilterStore` (WebKitGTK 2.24+).
- **Windows** (planned): `Engine` matching inside `WebResourceRequested` with
  `AddWebResourceRequestedFilter`.

When a `blocklist.txt` file is present beside `harbourlight.json` (or in macOS
`Contents/Resources/`), it overrides the built-in starter rules.

## Options considered

- **`adblock` + native platform hooks** — chosen. Shares filter parsing across
  platforms, blocks network requests natively before they hit the server, and
  was verified live on macOS 27.3 (8 rules, 1.3 ms conversion, 31.9 ms total
  WebKit compile time; blocked local and `doubleclick.net` fetches while
  allowing normal requests).
- **CSS-only cosmetic hiding via `with_initialization_script`** — rejected as
  the primary mechanism because blocked resources still download and execute.
- **Local HTTP proxy** — rejected due to TLS interception complexity, certificate
  management, and higher maintenance burden.

## Consequences

- `adblock` is licensed under MPL-2.0 (file-level copyleft); keep Harbourlight
  modifications clearly separated inside `harbourlight-blocker` as an external
  dependency rather than copying MPL source files into MIT crates.
- macOS uses `unsafe` Objective-C bindings (`objc2-web-kit`, `objc2-foundation`,
  `block2`) isolated inside `crates/harbourlight-shell/src/blocker.rs`.
- Linux and Windows blockers remain to be implemented and verified on their
  target operating systems.
