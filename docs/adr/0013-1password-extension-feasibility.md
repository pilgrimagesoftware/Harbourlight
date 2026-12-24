---
id: ADR-0013
title: 1Password browser extension feasibility and native autofill guidance
status: proposed
date: 2026-12-24
tags: [1password, extensions, webview, feasibility]
---

# ADR-0013: 1Password browser extension feasibility and native autofill guidance

## Context

Users who store logins, TOTP codes, and passkeys in 1Password rely on browser
extensions for inline autofill. Harbourlight wraps web apps inside each
platform's native embedded webview (`WKWebView` on macOS, WebView2 on Windows,
WebKitGTK 4.1 on Linux) rather than bundling Chromium (`ADR-0002`, `ADR-0003`).
Issue #47 evaluates whether the 1Password browser extension can be hosted
inside `harbourlight-shell`.

## Decision

Do **not** bundle a Chromium runtime or promise 1Password browser-extension
support inside `harbourlight-shell` today. Instead, document the per-platform
constraints accurately in `docs/feasibility.md` and `docs/site/latest/faq.md`,
and direct users to each platform's working alternatives:

- **macOS 14+ (`WKWebView`):** `WKWebExtension`, `WKWebExtensionController`,
  and `WKWebExtensionContext` were introduced only in **macOS 15.4** (not
  14.0–15.3), so hosting Web Extensions directly would break Harbourlight's
  macOS 14 minimum (`ADR-0003`). Even on macOS 15.4+:
  - `wry`/Tauri does not wrap `WKWebExtension`, requiring a custom native
    `WKWebExtensionControllerDelegate` implementation (tabs, windows, popups,
    permissions, and native messaging).
  - `1Password for Safari.app` ships as a Mac App Store `.appex`, not a drop-in
    unpacked MV2/MV3 directory.
  - 1Password validates the connecting browser's cryptographic code signature
    and requires it to live in `/Applications` (generated Harbourlight apps
    currently install to `~/Applications`). Its manual **Settings → Browser →
    Add Browser** allowlist would have to be repeated per generated app, and
    whether it accepts ad-hoc signatures (`ADR-0012`) is unverified.
  - Users can rely on **1Password Quick Access / Universal Autofill** (`Cmd+\`
    or system hotkey) and macOS AutoFill instead.
- **Windows (WebView2):** WebView2 exposes
  `CoreWebView2Profile.AddBrowserExtensionAsync` for Chromium extensions, but
  1Password does not work out of the box inside isolated third-party WebView2
  profiles — the extension must be loaded programmatically and paired with the
  desktop app's native messaging host. Revisit once Windows host verification
  (prototype steps 1 and 4) is complete.
- **Linux (WebKitGTK 4.1):** 1Password does not support WebKitGTK-based
  browsers (no matching native messaging bridge, and 1Password restricts its
  extension to vetted Chromium/Gecko browsers). Users should copy credentials
  from the 1Password desktop app or `op` CLI.

## Options considered

- **Bundling Chromium / Electron solely for Chrome Web Store extensions** —
  rejected because it conflicts with Harbourlight's lightweight native-webview
  architecture (`ADR-0002`).
- **Raising macOS minimum to 15.4 for `WKWebExtension`** — rejected for now
  because macOS 14 is our stated baseline (`ADR-0003`), and 1Password's native
  messaging pairing inside third-party `WKWebExtension` hosts is unverified
  without paid Apple provisioning (`ADR-0012`).
- **Implementing WebView2 extension loading immediately** — deferred until
  Windows host verification confirms baseline isolation, blocking, and native
  messaging behaviour.

## Consequences

- Harbourlight avoids misstating extension support on any platform.
- Users get honest, actionable guidance (1Password Quick Access / Universal
  Autofill on macOS, desktop app / `op` CLI on Linux).
- `harbourlight-shell` stays small and dependency-free for password-manager
  integrations.
