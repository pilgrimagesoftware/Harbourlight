# Content Blocking Specification

## Purpose

Defines Adblock Plus filter-list compilation, native content-blocker caching,
shared subscription updates, and generator filter-list bundling.

## Requirements

### Requirement: Filter list compilation
`harbourlight-blocker` SHALL strip blank lines and `!` comments and convert
Adblock Plus rules into Apple Content Blocking JSON using `adblock` 0.13.10.

#### Scenario: Exception rules
- **WHEN** an exception rule (`@@...`) accompanies a block rule
- **THEN** the compiled JSON includes `ignore-previous-rules`

#### Scenario: Empty list
- **WHEN** no rules are supplied
- **THEN** compilation succeeds and emits `[]` with `rule_count` 0

### Requirement: Race-free macOS attachment
On macOS, `harbourlight-shell` SHALL compile and attach the `WKContentRuleList`
before navigating to `config.url`, and SHALL still navigate if rule compilation
fails.

#### Scenario: Blocked and allowed requests on macOS 14+
- **WHEN** `harbourlight-shell` loads a page referencing an allowed asset and a
  rule-matched asset
- **THEN** the allowed asset loads (`200`) and the blocked asset fails without
  reaching the server

### Requirement: Per-list compilation and content-hash caching
When a `blocklists/` directory contains `.txt` files, `harbourlight-shell`
SHALL load each file as a separate `FilterList` keyed by a SHA-256 content-hash
identifier, look up each entry in `WKContentRuleListStore` before invoking
`adblock`, and compile only on a cache miss.

#### Scenario: Partial list update
- **WHEN** two filter lists are already cached and only one file changes
- **THEN** the unchanged list is attached from cache and only the modified list
  is recompiled under a new hash identifier

### Requirement: Shared filter-list resolution order
`harbourlight-shell` SHALL resolve filter lists in order: per-app
`blocklists/*.txt`, per-app `blocklist.txt`, shared
`<app_data_dir>/Harbourlight/blocklists/*.txt`, and finally built-in
`DEFAULT_RULES`.

#### Scenario: Per-app override takes precedence
- **WHEN** both a per-app `blocklists/` directory (or `blocklist.txt`) and the
  shared `blocklists/` directory contain filter lists
- **THEN** `harbourlight-shell` loads the per-app override and does not start
  background subscription refresh

#### Scenario: Shared fallback when no local override exists
- **WHEN** no per-app override exists and
  `<app_data_dir>/Harbourlight/blocklists/` contains `.txt` files
- **THEN** `harbourlight-shell` loads those files sorted by filename and reports
  source `Shared`

#### Scenario: First-run fallback
- **WHEN** neither per-app nor shared filter lists exist
- **THEN** `harbourlight-shell` loads `DEFAULT_RULES`, reports source `Default`,
  and schedules background subscription refresh without blocking navigation

### Requirement: Safe background subscription refresh
When no per-app override is active, `harbourlight-shell` SHALL spawn a
background thread to download missing or stale (older than 7 days) EasyList
and EasyPrivacy files into `<app_data_dir>/Harbourlight/blocklists/`.

#### Scenario: Reject invalid or oversized payloads
- **WHEN** a downloaded subscription is empty, begins with HTML (`<!doctype`
  or `<html`), contains zero rules, or exceeds 32 MiB
- **THEN** the updater rejects it and leaves any existing cached file intact

#### Scenario: Atomic replacement
- **WHEN** a downloaded subscription passes validation
- **THEN** the updater writes it to a temporary sibling file and renames it
  into place

#### Scenario: Skip HTTP client when all lists are fresh
- **WHEN** every default subscription file exists and is younger than 7 days
- **THEN** `refresh_subscriptions_if_stale` returns `0` without issuing network
  requests

### Requirement: Generator filter-list bundling
`harbourlight-gen` SHALL accept an optional `--blocklists <DIR>` flag and copy
all `.txt` files from `<DIR>` into `Contents/Resources/blocklists/` (or beside
the executable on Linux/Windows) before signing.

#### Scenario: Copy only `.txt` files
- **WHEN** `--blocklists <DIR>` contains `.txt` files and other files (such as
  `README.md`)
- **THEN** only the `.txt` files are copied into the app's `blocklists/`
  directory

#### Scenario: Reject missing or empty directory
- **WHEN** `--blocklists <DIR>` does not exist or contains no `.txt` files
- **THEN** `harbourlight-gen` returns an error without creating the bundle
