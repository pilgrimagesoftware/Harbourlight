## Why

Harbourlight previously shipped only six starter rules unless users manually
copied filter lists into each `.app` bundle. Committing EasyList and
EasyPrivacy directly into the MIT repository would mix licences and bloat git
history, and modifying `Contents/Resources/` at runtime would break macOS code
signatures.

Related ADRs: ADR-0004, ADR-0006, ADR-0007.

## What Changes

- Add subscription metadata (`FilterSubscription`, `DEFAULT_SUBSCRIPTIONS` for
  EasyList and EasyPrivacy), `DEFAULT_REFRESH_INTERVAL` (7 days), `is_stale`,
  and `validate_subscription_text` in `crates/harbourlight-blocker`.
- Add `shared_blocklists_dir`, `BlocklistSource`, and
  `load_blocklists_with_source` to `crates/harbourlight-shell`, giving per-app
  overrides precedence over `<app_data_dir>/Harbourlight/blocklists/` and
  `DEFAULT_RULES`.
- Add `crates/harbourlight-shell/src/updater.rs` using `reqwest` 0.13.5
  (`blocking`, `native-tls`) to fetch missing or stale subscriptions on a
  background thread with bounded response size, payload validation, and atomic
  temp-file replacement.
- Add optional `--blocklists <DIR>` to `crates/harbourlight-gen` to bundle
  local `.txt` filter lists into `Contents/Resources/blocklists/` before
  signing.
- Update `docs/architecture.md` and `docs/site/latest/ad-blocking.md`.

## Capabilities

### Modified Capabilities
- `content-blocking`: Adds shared on-demand EasyList/EasyPrivacy subscription
  management with non-blocking 7-day background refresh and generator bundling
  support.

## Non-Goals

- Committing third-party filter-list snapshots into the repository.
- Per-app subscription opt-out or custom subscription URLs in
  `harbourlight.json`.
- Conditional HTTP `ETag`/`If-Modified-Since` caching.
- Reloading newly downloaded filter lists into an already-running webview
  (updates take effect on the next launch).
