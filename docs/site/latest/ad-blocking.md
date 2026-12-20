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

## Custom `blocklist.txt`

Place a `blocklist.txt` file beside `harbourlight.json` (in
`Contents/Resources/blocklist.txt` inside a macOS `.app` bundle) to override
the starter rules. Blank lines and lines starting with `!` are ignored.

```text
! Custom Harbourlight rules
||doubleclick.net^
||tracker.example.com^
@@||tracker.example.com/allowed.js
```

On macOS, remember to re-sign the bundle after editing files inside
`Contents/Resources/`:

```sh
codesign --force --deep --sign - ~/Applications/Mail.app
```
