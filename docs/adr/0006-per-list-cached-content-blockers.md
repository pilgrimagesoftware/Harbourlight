---
id: ADR-0006
title: Compile one cached WKContentRuleList per filter list
status: accepted
date: 2026-12-21
tags: [adblock, macos, performance, caching]
---

# ADR-0006: Compile one cached `WKContentRuleList` per filter list

## Context

Stress-testing full EasyList (80,494 rules) and EasyPrivacy (57,001 rules) on
macOS 27.3 revealed two constraints:

- Combined lists reach **137,494 rules**, leaving only ~12.5k rules (~8%) of
  headroom below Apple's 150,000-rule-per-list ceiling.
- Recompiling combined lists on every launch adds **~4.7 s** of startup delay
  before navigating off `about:blank`.

## Decision

We compile each `.txt` file under `blocklists/` into its own independent
`WKContentRuleList`, keeping each subscription's exception rules (`@@...`)
together inside its own list. Each list is keyed in `WKContentRuleListStore` by
`app.harbourlight.blocker.<slug>.<sha256[..16]>`. At startup,
`harbourlight-shell` calls `lookUpContentRuleListForIdentifier:` first and
skips both `adblock` conversion and WebKit compilation on a cache hit.

Single-file `blocklist.txt` and `DEFAULT_RULES` remain supported as fallbacks.

## Options considered

- **One cached `WKContentRuleList` per file (`blocklists/*.txt`)** — chosen.
  Preserves exception-rule semantics inside each list, avoids the 150k cap per
  list, and skips conversion/compilation for unchanged lists on warm launches.
- **Concatenate all lists into one rule list** — rejected because combined
  EasyList + EasyPrivacy already approaches 150k rules and slows cold compiles.
- **Chunk a single rule list arbitrarily by line count** — rejected because
  splitting raw rules can separate `@@` exceptions from the rules they except.
- **Recompile on every launch** — rejected due to multi-second startup latency.

## Consequences

- Adding or updating one filter list only invalidates and recompiles that
  single list's cache entry.
- Old hash-keyed entries remain in `WKContentRuleListStore` until pruned in a
  future housekeeping pass.
- `harbourlight-blocker` adds `sha2` 0.11.3 (already present in `Cargo.lock`).
