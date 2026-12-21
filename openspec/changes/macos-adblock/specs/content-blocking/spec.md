## ADDED Requirements

### Requirement: Filter list compilation
`harbourlight-blocker` SHALL strip blank lines and `!` comments and convert Adblock Plus rules into Apple Content Blocking JSON using `adblock` 0.13.10.

#### Scenario: Exception rules
- **WHEN** an exception rule (`@@...`) accompanies a block rule
- **THEN** the compiled JSON includes `ignore-previous-rules`

#### Scenario: Empty list
- **WHEN** no rules are supplied
- **THEN** compilation succeeds and emits `[]` with `rule_count` 0

### Requirement: Race-free macOS attachment
On macOS, `harbourlight-shell` SHALL compile and attach the `WKContentRuleList` before navigating to `config.url`, and SHALL still navigate if rule compilation fails.

#### Scenario: Blocked and allowed requests on macOS 14+
- **WHEN** `harbourlight-shell` loads a page referencing an allowed asset and a rule-matched asset
- **THEN** the allowed asset loads (`200`) and the blocked asset fails without reaching the server

### Requirement: Per-list compilation and content-hash caching
When a `blocklists/` directory contains `.txt` files, `harbourlight-shell` SHALL load each file as a separate `FilterList` keyed by a SHA-256 content-hash identifier, look up each entry in `WKContentRuleListStore` before invoking `adblock`, and compile only on a cache miss.

#### Scenario: Partial list update
- **WHEN** two filter lists are already cached and only one file changes
- **THEN** the unchanged list is attached from cache and only the modified list is recompiled under a new hash identifier
