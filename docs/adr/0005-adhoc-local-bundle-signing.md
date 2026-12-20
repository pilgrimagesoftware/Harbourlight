---
id: ADR-0005
title: Ad-hoc local signing for generated macOS bundles
status: proposed
date: 2026-12-20
tags: [macos, signing, gatekeeper, distribution]
---

# ADR-0005: Ad-hoc local signing for generated macOS bundles

## Context

On Apple Silicon macOS, editing a `.app` bundle's `Info.plist`, icon, or
`Contents/Resources/harbourlight.json` invalidates any existing code signature,
causing the bundle to fail to launch unless re-signed. Distributing generated
bundles to other Macs also triggers Gatekeeper unless they are Developer
ID-signed and notarised, which requires a paid Apple Developer account.

## Decision

For locally generated macOS bundles, `harbourlight-gen` writes all bundle
contents (`Contents/MacOS/harbourlight-shell`, `Contents/Resources/harbourlight.json`,
optional `AppIcon.icns`, and `Contents/Info.plist`) first and then runs
`codesign --force --deep --sign -` as the final step (skippable via `--no-sign`
for cross-platform tests or custom signing pipelines).

Distribution of pre-generated bundles to other machines remains an open
decision pending a Developer ID / notarisation decision.

## Options considered

- **Ad-hoc signing on the user's machine** — chosen for local generation. Costs
  nothing, requires no Apple account, passes `codesign --verify --deep --strict`,
  and launches cleanly via LaunchServices (`open`) with no Gatekeeper prompt
  (verified on macOS 27.3).
- **Shipping unsigned bundles** — rejected because modified bundles fail
  signature verification on Apple Silicon.
- **Requiring Developer ID signing for local generation** — rejected because
  end users should not need a paid Apple Developer account to wrap a website on
  their own Mac.

## Consequences

- Generated apps work locally on the machine that generated them.
- Sharing a generated `.app` directly with another Mac may be blocked by
  Gatekeeper until Developer ID signing and notarisation are decided.
- Any post-generation modification to bundle contents requires re-running
  `codesign`.
