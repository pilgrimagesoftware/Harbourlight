---
id: ADR-0007
title: Shared updatable filter lists outside app bundles
status: accepted
date: 2026-12-21
tags: [adblock, distribution, signing, licensing]
---

# ADR-0007: Shared updatable filter lists outside app bundles

## Context

Harbourlight ships under the MIT licence and previously fell back to a small
six-rule `DEFAULT_RULES` list unless a user manually placed filter files inside
each app bundle. EasyList and EasyPrivacy are dual-licensed GPLv3 / CC BY-SA 3.0
and weigh several megabytes each, and editing files inside a signed macOS
`.app` bundle's `Contents/Resources/` invalidates its code signature.

Users need up-to-date EasyList and EasyPrivacy blocking without committing
third-party list snapshots to the repository, delaying startup navigation, or
breaking per-app bundle signatures.

## Decision

We fetch EasyList (`01-easylist.txt`) and EasyPrivacy (`02-easyprivacy.txt`)
on demand into a shared user-data directory,
`<app_data_dir>/Harbourlight/blocklists/`, outside every generated app bundle.

1. At launch, `harbourlight-shell` resolves filter lists in precedence order:
   per-app `blocklists/*.txt` (beside the executable or in
   `Contents/Resources/blocklists/`) → per-app `blocklist.txt` → shared
   `<app_data_dir>/Harbourlight/blocklists/*.txt` → built-in `DEFAULT_RULES`.
2. When no per-app override is active, `harbourlight-shell` spawns a detached
   background thread after starting navigation to refresh any missing or stale
   (older than 7 days) subscription atomically. Fresh launches perform no
   network request and never construct an HTTP client.
3. Updated lists take effect on the next launch, where existing SHA-256
   `WKContentRuleListStore` caching compiles only the changed list.
4. `harbourlight-gen` gains an optional `--blocklists <DIR>` flag to copy
   local `.txt` filter lists into `Contents/Resources/blocklists/` before
   signing, supporting offline or custom-pinned bundles.

HTTP fetching lives in `harbourlight-shell` using `reqwest` 0.13.5 (already in
`Cargo.lock`) with `blocking` and `native-tls`, keeping `harbourlight-blocker`
free of network dependencies.

## Options considered

- **Shared user-data directory with non-blocking background refresh** — chosen.
  Keeps the MIT repository free of GPLv3/CC BY-SA blobs, preserves `.app`
  signatures, shares downloads across all generated apps, and adds zero startup
  latency.
- **Commit EasyList/EasyPrivacy snapshots into git** — rejected due to
  repository bloat, staleness between releases, and licence mixing with MIT.
- **Update files inside `Contents/Resources/blocklists/`** — rejected because
  mutating bundle resources breaks macOS code signatures and duplicates
  downloads per app.
- **Block startup on first-run download** — rejected because first launch must
  remain usable offline and fast; `DEFAULT_RULES` protects the first session
  until background refresh completes.
- **Per-profile downloaded lists** — rejected as unnecessary duplication;
  per-app overrides already cover apps that need distinct rules.

## Consequences

- First launch falls back to `DEFAULT_RULES` while EasyList and EasyPrivacy
  download in the background; full blocking starts on the second launch.
- Existing `WKContentRuleListStore` cache entries remain scoped per app bundle
  and automatically invalidate only the list whose file changed.
- `harbourlight-shell` enables `blocking` and `native-tls` on `reqwest` 0.13.5.
- Downloaded files are validated (non-empty, non-HTML, at least one rule) and
  written atomically via a sibling temp file + rename so concurrent launches
  cannot read partial files.
- Per-app opt-out configuration in `harbourlight.json` and conditional HTTP
  `ETag`/`If-Modified-Since` caching are left as follow-up enhancements.
