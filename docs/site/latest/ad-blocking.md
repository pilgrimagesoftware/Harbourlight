---
title: Ad and tracker blocking
version: latest
---

# Ad and tracker blocking

On **macOS 14 and newer**, Harbourlight compiles Adblock Plus-compatible
filter rules into a native WebKit `WKContentRuleList` and attaches it before
loading the app's URL. Blocked requests are stopped before they leave your
computer.

## Filter-list subscriptions

When no per-app custom blocklist is present, Harbourlight fetches **EasyList**
(`01-easylist.txt`) and **EasyPrivacy** (`02-easyprivacy.txt`) on demand into
a shared folder inside your OS app-data directory:

- macOS: `~/Library/Application Support/Harbourlight/blocklists/`
- Linux: `$XDG_DATA_HOME/Harbourlight/blocklists/` (or `~/.local/share/Harbourlight/blocklists/`)
- Windows: `%APPDATA%\Harbourlight\blocklists\`

Downloads happen in the background and never delay startup navigation. Missing
or stale lists (older than **7 days**) are refreshed automatically, validated
before replacing existing files, and picked up on the next launch. Storing
subscriptions outside generated app bundles keeps macOS code signatures intact
and avoids duplicate downloads across apps.

## Default starter rules

On a very first launch before EasyList and EasyPrivacy finish downloading (or
when offline), Harbourlight uses a small built-in starter list blocking common
advertising and analytics hosts (`doubleclick.net`, `googlesyndication.com`,
`google-analytics.com`, `googletagmanager.com`, `adservice.google.com`, and
`connect.facebook.net`).

## Custom blocklists

Harbourlight looks for filter lists in this order:

1. A per-app **`blocklists/` directory** beside the executable (or in
   `Contents/Resources/` inside a macOS `.app` bundle) containing one or more
   `.txt` files (sorted by filename). Each file is compiled into its own
   `WKContentRuleList`, keeping large subscriptions safely below Apple's
   per-list rule limit.
2. A per-app **`blocklist.txt`** file in the same location.
3. The shared **`Harbourlight/blocklists/` directory** described above.
4. The built-in starter rules.

When a per-app override is active, background subscription refresh is skipped
so pinned rules stay predictable.

When generating a macOS app with `harbourlight-gen`, you can bundle local `.txt`
lists into `Contents/Resources/blocklists/` before signing:

```sh
harbourlight-gen --name Mail --url https://mail.example.com \
  --shell ./harbourlight-shell --blocklists ./my-lists
```

Blank lines and lines starting with `!` are ignored.

```text
! Custom Harbourlight rules
||doubleclick.net^
||tracker.example.com^
@@||tracker.example.com/allowed.js
```

## Caching

On macOS, each compiled rule list is cached in WebKit's
`WKContentRuleListStore` under a key derived from the list name and a SHA-256
hash of its rules. Subsequent launches reuse cached lists directly and skip
recompilation until a list changes.

When modifying one file inside `blocklists/`, only that list is recompiled;
unchanged lists stay cached.

On macOS, remember to re-sign the bundle after editing files inside
`Contents/Resources/`:

```sh
codesign --force --deep --sign - ~/Applications/Mail.app
```
