## Why

Harbourlight aims to block ads and trackers natively without downloading blocked requests. Neither Tauri nor wry exposes cross-platform request blocking, so macOS needs `WKContentRuleList` compiled from Adblock Plus filter rules.

Related ADRs: ADR-0004.

## What Changes

- Add `crates/harbourlight-blocker` using `adblock` 0.13.10's `content-blocking` feature (`FilterSet::new(true)` + `add_filter_list` + `into_content_blocking`).
- Provide `DEFAULT_RULES` starter list and support optional `blocklist.txt` beside `harbourlight.json` or in macOS `Contents/Resources/`.
- Wire `WKContentRuleListStore` into `crates/harbourlight-shell` on macOS via `with_webview`.
- Start the macOS webview on `about:blank` and navigate to `config.url` inside the WebKit compile completion handler.

## Capabilities

### New Capabilities
- `content-blocking`: Compiles Adblock Plus rules to native WebKit content rules and attaches them before initial navigation on macOS.

### Modified Capabilities
- `runtime-shell`: Loads optional `blocklist.txt` and defers macOS initial navigation until the content blocker compiles.

## Non-Goals

- Windows `WebResourceRequested` blocking and Linux `WebKitUserContentFilterStore` integration (follow-up changes).
- Bundling full EasyList/EasyPrivacy lists or auto-updating subscriptions.
- Per-site allowlist UI.
