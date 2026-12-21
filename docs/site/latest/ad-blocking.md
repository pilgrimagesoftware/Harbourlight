---
title: Ad and tracker blocking
version: latest
---

# Ad and tracker blocking

On **macOS 14 and newer**, Harbourlight compiles Adblock Plus-compatible
filter rules into a native WebKit `WKContentRuleList` and attaches it before
loading the app's URL. Blocked requests are stopped before they leave your
computer.

## Default rules

When no custom blocklist is provided, Harbourlight uses a small built-in
starter list blocking common advertising and analytics hosts
(`doubleclick.net`, `googlesyndication.com`, `google-analytics.com`,
`googletagmanager.com`, `adservice.google.com`, and `connect.facebook.net`).

Full EasyList and EasyPrivacy subscription support is not yet bundled.

## Custom blocklists

Harbourlight looks for filter lists beside `harbourlight.json` (in
`Contents/Resources/` inside a macOS `.app` bundle) in this order:

1. A **`blocklists/` directory** containing one or more `.txt` files (sorted by
   filename). Each file is compiled into its own `WKContentRuleList`, keeping
   large subscriptions such as EasyList and EasyPrivacy safely below Apple's
   per-list rule limit.
2. A single **`blocklist.txt`** file.
3. The built-in starter rules.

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
