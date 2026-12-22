## Context

ADR-0006 established per-list `blocklists/*.txt` loading and SHA-256 caching on
macOS. This change adds the sourcing and refresh layer without changing the
per-platform blocker modules (`blocker.rs`, `blocker_linux.rs`,
`blocker_windows.rs`).

## Goals / Non-Goals

**Goals:**
- Provide EasyList and EasyPrivacy without committing third-party lists.
- Never block initial navigation on network I/O.
- Keep macOS bundle signatures intact during updates.
- Share downloaded lists across all Harbourlight apps by default while keeping
  per-app overrides authoritative.
- Guard against partial downloads, oversized bodies, and HTML error pages.

**Non-Goals:**
- In-process live reload after background refresh completes.
- User-configurable subscription URLs in `harbourlight.json`.

## Decisions

- **Pure metadata and validation in `harbourlight-blocker`**:
  `DEFAULT_SUBSCRIPTIONS` defines `01-easylist.txt` and `02-easyprivacy.txt`
  from `https://easylist.to/`. `validate_subscription_text` rejects empty
  text, HTML documents (`<!doctype` / `<html`), and payloads with zero parsed
  rules. `is_stale` treats future modification timestamps as fresh to avoid
  thrashing on clock skew.
- **HTTP client in `harbourlight-shell` only**:
  Uses `reqwest` 0.13.5 (`default-features = false`, `blocking`, `native-tls`),
  reusing the version already present in `Cargo.lock` and the system TLS stack
  on macOS (Secure Transport), Windows (Schannel), and Linux (OpenSSL via
  `libssl-dev`). No HTTP client is constructed when every subscription is fresh.
- **Atomic writes**:
  Each download writes to `.<file_name>.tmp-<uuid>` inside the shared
  `blocklists/` directory and renames it into place. A 32 MiB body cap prevents
  unbounded memory growth on misbehaving endpoints.
- **Precedence**:
  1. Per-app `blocklists/*.txt` (beside executable or `Contents/Resources/`)
  2. Per-app `blocklist.txt` (beside executable or `Contents/Resources/`)
  3. Shared `<app_data_dir>/Harbourlight/blocklists/*.txt`
  4. Built-in `DEFAULT_RULES`
  Background refresh only runs when the active source is `Shared` or `Default`.
- **Generator `--blocklists <DIR>`**:
  Validates that `<DIR>` exists and contains at least one `.txt` file before
  staging, copies sorted `.txt` files into `Contents/Resources/blocklists/`,
  and signs the bundle afterwards.

## Risks / Trade-offs

- **Offline first launch** → Uses `DEFAULT_RULES` immediately; refresh errors
  log to `stderr` and retry on the next launch.
- **Concurrent first launches of two generated apps** → Unique temp filenames
  plus atomic rename prevent corrupting the shared target file; last writer
  wins safely.
