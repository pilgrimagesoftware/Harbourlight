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
Gatekeeper. Shared Developer ID signing and notarisation remain an open
decision.

## Does Harbourlight collect telemetry or show ads?

No. Harbourlight has no subscriptions, no ads, and no telemetry.

## Does every website work perfectly?

Web apps run inside the operating system's native webview (WebKit on macOS).
Most modern web apps work well, though websites that rely on Chrome-specific
extensions or APIs may behave differently.
