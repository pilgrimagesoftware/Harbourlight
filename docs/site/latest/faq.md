---
title: FAQ
version: latest
---

# Frequently asked questions

## Which platforms are supported?

Today, the prototypes are implemented and verified on **macOS 14 and newer**.
macOS 13 and older are not supported because persistent per-app WebKit storage
requires macOS 14. Windows and Linux support are planned.

## Why is the app ad-hoc signed?

When `harbourlight-gen` creates a `.app` bundle on your Mac, it modifies
`Info.plist`, the icon, and `harbourlight.json`, then ad-hoc signs the bundle
with `codesign --force --deep --sign -`. This requires no Apple Developer
account and launches locally without a Gatekeeper prompt.

Moving an ad-hoc signed `.app` directly to another Mac may be blocked by
Gatekeeper until you clear the quarantine attribute once (Homebrew installs do
this automatically). Paid Developer ID signing and notarisation are not on the
roadmap unless Apple removes the paywall (`ADR-0012`).

## Does Harbourlight collect telemetry or show ads?

No. Harbourlight has no subscriptions, no ads, and no telemetry. See the
[privacy policy](../privacy/) for full details on local storage and network
requests.

## Does every website work perfectly?

Web apps run inside the operating system's native webview (WebKit on macOS).
Most modern web apps work well, though websites that rely on Chrome-specific
extensions or APIs may behave differently.

## Do passkeys (WebAuthn) work?

Support depends on each platform's embedded webview engine:

- **macOS 14+ (`WKWebView`):** passkeys and Conditional UI autofill are
  currently restricted for arbitrary third-party websites. Apple requires
  Associated Domains (`webcredentials`) tied to an Apple Developer Team ID and
  an `apple-app-site-association` file hosted by each website, which is not
  possible for ad-hoc signed wrappers around third-party services. Use password
  + TOTP/2FA or sign in via a full browser where passkeys are required.
- **Windows (WebView2):** WebView2 supports Windows Hello and FIDO2 passkeys
  for HTTPS sites inside persistent per-app profiles (live verification on a
  Windows host is still pending).
- **Linux (WebKitGTK 4.1):** WebAuthn is not yet implemented upstream in
  WebKitGTK (`WebKit Bug #205350`).

See the project's technical notes in `docs/feasibility.md` for full details.

## Does the 1Password browser extension work?

No — embedded webviews do not ship the Chrome or Safari extension runtime by
default:

- **macOS 14+ (`WKWebView`):** Apple introduced `WKWebExtension` in macOS 15.4
  only (not macOS 14), and 1Password's extension relies on native messaging
  with the desktop app. Use **1Password Quick Access / Universal Autofill** or
  macOS system AutoFill instead.
- **Windows (WebView2):** Chromium extensions must be loaded programmatically
  by the host app and paired with 1Password's native messaging host; this is
  not currently implemented.
- **Linux (WebKitGTK 4.1):** 1Password does not support WebKitGTK-based
  browsers. Use the 1Password desktop app or the `op` CLI.

## How do I report a bug or request a feature?

Open **Help → Report Issue…** in `Harbourlight.app`. Harbourlight uses
[Postillion](https://github.com/pilgrimagesoftware/Postillion) to scrub
diagnostics (version, OS/architecture, and install method) and either file the
issue directly through the GitHub CLI (`gh`) when signed in or open a
prefilled issue page in your browser.
