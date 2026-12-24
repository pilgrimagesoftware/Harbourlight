---
id: ADR-0011
title: Curated web-app presets served from Rust without bundled logos
status: proposed
date: 2026-12-24
tags: [desktop-app, presets, licensing, ux]
---

# ADR-0011: Curated web-app presets served from Rust without bundled logos

## Context

Creating a new web app in `harbourlight-app` initially required typing the
display name and exact URL from scratch every time, even for widely used
services such as Gmail, GitHub, YouTube, and Slack. Duplicating a preset list
between the Rust backend and the vanilla JS frontend would risk drift, and
bundling third-party trademarked logos into an MIT-licensed repository would
create licensing and brand-guideline exposure.

## Decision

Store a single static catalogue of curated web-app presets
(`DEFAULT_PRESETS`) in `crates/harbourlight-app/src/presets.rs` and expose it
to the launcher UI through the `list_presets` Tauri IPC command.

- Each preset carries `id`, `name`, `url` (HTTPS only), and `category` (used to
  group `<optgroup>` entries in the UI).
- Selecting a preset prefills the **Name** and **URL** inputs while keeping
  both fields fully editable before creation (supporting Google Workspace
  domains, self-hosted Mastodon instances, or custom labels).
- Third-party trademarked logos are intentionally omitted; users may optionally
  supply their own `.png`, `.icns`, or `.ico` file when creating an app.

## Options considered

- **Hard-coded JavaScript array in `ui/app.js`** — rejected because it cannot
  be tested with `cargo test` alongside the rest of the workspace and would
  duplicate data if CLI or other frontends ever consume presets.
- **Bundling third-party app icons in the repository** — rejected due to
  trademark and copyright constraints in an MIT-licensed open-source project.
- **Fetching icons automatically from third-party favicons at preset
  selection time** — deferred to avoid surprising outbound network requests
  and inconsistent icon resolutions before the user chooses to create an app.
- **Blank form only** — rejected because it adds avoidable friction for common
  everyday web apps.

## Consequences

- Preset definitions live in one place and are validated automatically by
  `crates/harbourlight-app/tests/presets.rs` (uniqueness, non-empty fields,
  HTTPS scheme, and core entries).
- No third-party trademarked artwork enters the repository or release bundles.
- Adding a new preset is a single-struct edit in `presets.rs` with no frontend
  changes required.
- Users who want custom icons for preset apps still supply an icon path
  manually until an optional icon generator (such as monogram icons) is added.
