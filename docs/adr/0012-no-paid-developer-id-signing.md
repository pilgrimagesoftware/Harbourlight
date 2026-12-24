---
id: ADR-0012
title: Ad-hoc macOS signing without paid Developer ID or notarisation
status: accepted
date: 2026-12-24
tags: [macos, signing, distribution, roadmap]
---

# ADR-0012: Ad-hoc macOS signing without paid Developer ID or notarisation

## Context

`ADR-0005` adopted ad-hoc local signing (`codesign --force --deep --sign -`)
for generated macOS `.app` bundles while keeping paid Apple Developer ID
signing and notarisation open as a potential future decision for shared
distribution.

Because Harbourlight is a free, open-source project with no revenue model,
maintaining an annual paid Apple Developer Program subscription solely to
satisfy Gatekeeper and Apple's notarisation gate is not planned unless Apple
removes the paywall.

## Decision

Ad-hoc signing (`signing-identity = "-"`) is Harbourlight's permanent macOS
signing strategy for both local generated bundles and published release DMGs.
Paid Developer ID signing and notarisation are **removed from the roadmap**.

- Homebrew cask installations (`pilgrimagesoftware/homebrew-tap`) clear the
  quarantine attribute automatically in `postflight_steps`.
- Direct DMG users run `xattr -d com.apple.quarantine /Applications/Harbourlight.app`
  once if Gatekeeper blocks a browser-downloaded copy.
- `ADR-0005` remains immutable as historical record; this ADR resolves the open
  decision left in `ADR-0005`.

## Options considered

- **Paying for an Apple Developer ID certificate and notarisation** — rejected
  unless Apple makes signing and notarisation available without a paid
  subscription.
- **Keeping Developer ID as an open roadmap item** — rejected because it sets
  inaccurate expectations for contributors and users (for example, around
  `tauri-plugin-updater` and macOS `WKWebView` Associated Domains).

## Consequences

- macOS `WKWebView` features that require paid Apple provisioning profiles or
  Team ID entitlements (such as Associated Domains for WebAuthn passkeys on
  third-party sites, or `tauri-plugin-updater` notarised binary replacement)
  remain out of scope unless Apple lifts the paywall.
- Existing optional `APPLE_SIGNING_IDENTITY` plumbing in `package.yml` is
  harmless and stays dormant while unset.
- Revisit this ADR only if Apple offers free code signing/notarisation for
  open-source macOS apps.
