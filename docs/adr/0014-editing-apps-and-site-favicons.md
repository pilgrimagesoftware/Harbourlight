---
id: ADR-0014
title: In-place app editing with preserved profiles and optional site favicon fetching
status: accepted
date: 2026-12-24
tags: [desktop-app, editing, icons, security]
---

# ADR-0014: In-place app editing with preserved profiles and optional site favicon fetching

## Context

Users could create, launch, and remove web apps in `harbourlight-app`, but had
no way to update an app's name, URL, colour scheme, or icon after creation
without deleting the entry and losing its `profile_id` (and signed-in sessions).
At the same time, supplying a custom icon file manually adds friction when a
site already publishes a clean favicon or `apple-touch-icon`.

## Decision

1. **In-place editing (`update_app`):**
   - Look up the existing registry entry by `profile_id` in `apps.json` and
     regenerate the bundle while keeping the original `profile_id` and
     `bundle_id`, preserving cookies, `localStorage`, and WebKit data stores.
   - When the user leaves **Icon path** blank and does not enable **Use site
     favicon as icon**, copy the existing bundle's icon (`AppIcon.icns`,
     `icon.png`/`icon.svg`, or `icon.ico`) into a temporary file before
     regeneration so editing other fields never strips the current icon.
   - When renaming produces a different output path, pass `overwrite: false`
     so another unrelated app cannot be clobbered, and remove the old bundle
     only after the new bundle succeeds.
   - When keeping the same output path, pass `overwrite: true` so
     `harbourlight-gen` replaces the bundle atomically via its staging dir.

2. **Optional site favicon fetching (`favicon.rs`):**
   - Fetch a site's icon **only** when the user explicitly checks **Use site
     favicon as icon** and submits the form (no background requests).
   - Reuse the workspace's `reqwest` 0.13.5 dependency with zero new crates:
     10-second timeout, 512 KiB HTML cap, 2 MiB icon cap, `http`/`https` only
     (blocking HTTPS-to-HTTP downgrades and `data:`/`file:` URLs), and
     magic-byte format detection (PNG, ICO, SVG).
   - Prefer host-compatible formats: PNG on macOS (converting ICO → PNG via
     built-in `sips`), PNG/SVG on Linux, and ICO on Windows.
   - Store downloaded and preserved icons in an RAII `FaviconFile` temporary
     file that deletes itself automatically after `generate_app` finishes.

## Options considered

- **Delete-and-recreate workaround** — rejected because it rotates
  `profile_id`, signing users out of every edited app.
- **Mutating `harbourlight.json` alone inside existing bundles** — rejected
  because renaming, changing icons, or updating `Info.plist`/`.desktop`/`.lnk`
  still requires regeneration and re-signing on macOS.
- **Automatically fetching favicons on URL typing or preset selection** —
  rejected to avoid unexpected outbound requests before explicit user action.
- **Bundling a third-party HTML parser or image-decoding crate** — rejected to
  keep `Cargo.lock` minimal; a bounded `<head>` `<link>` scanner plus macOS
  `sips` handles common sites cleanly.

## Consequences

- Users can safely edit an app's name, URL, colour scheme, or icon without
  losing logins or existing icons.
- Zero new external crates are added to `Cargo.lock`.
- Sites that serve only WebP/JPEG icons, block automated HTTP requests, or
  require JavaScript to inject icon links return a clear error so users can
  supply a local icon file instead.
