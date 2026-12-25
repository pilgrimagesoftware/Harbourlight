---
id: ADR-0015
title: In-app issue reporting via headless Postillion and Help menu
status: accepted
date: 2026-12-24
tags: [desktop-app, postillion, support, security]
---

# ADR-0015: In-app issue reporting via headless Postillion and Help menu

## Context

Pilgrimage Software shares issue-reporting logic (secret/home-directory
scrubbing, body/URL composition, `gh` CLI filing with label retry, and browser
fallback) across desktop apps through `pilgrimagesoftware/Postillion`.
Previously, Postillion unconditionally depended on `gpui-kit`, which prevented
Tauri-based apps like `harbourlight-app` from reusing it.

## Decision

1. Make `gpui-kit` an optional feature (`gpui`, enabled by default) in
   `pilgrimagesoftware/Postillion` (`Postillion#26`) and move `src/ui/text.rs`
   to `src/text.rs`, preserving full compatibility for existing GPUI apps.
2. Consume `postillion` in `harbourlight-app` with `default-features = false`
   (pinned to an exact git revision; update to a tagged release once published).
3. Register **Help → Report Issue…** on top of `Menu::default(app.handle())`
   so standard macOS/Windows/Linux submenus (including `Cmd+C`/`Cmd+V`/`Cmd+Q`)
   remain intact, emitting `open-report-issue` to open a native HTML `<dialog>`
   in `harbourlight-app`.
4. Include scrubbed diagnostics (`Version`, `OS (arch)`, `Install` method) and
   restrict browser/issue links strictly to HTTPS URLs under
   `https://github.com/pilgrimagesoftware/Harbourlight/issues`.

## Options considered

- **Re-implementing issue filing and scrubbing directly in Harbourlight** —
  rejected because it duplicates Postillion and misses shared scrubbing rules
  and `gh` label-retry fixes.
- **Opening a raw GitHub new-issue URL directly from the menu item** —
  rejected because it loses `gh` CLI filing, diagnostics scrubbing, and the
  in-app preview/confirmation flow.
- **Pulling `gpui-kit` into `harbourlight-app`** — rejected because it would
  bloat build times and binary size for an unused UI toolkit.

## Consequences

- `harbourlight-app` reuses Postillion's exact scrubbing, composition, and
  submission pipeline with only `libc`, `percent-encoding`, `regex`, and
  `tempfile` added.
- GUI-launched macOS apps prepend `/opt/homebrew/bin` and `/usr/local/bin` to
  `PATH` so `gh` is discovered reliably.
- Pinning to a git commit requires updating to the merged commit/tag once
  `Postillion#26` lands.
