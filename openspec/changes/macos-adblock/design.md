## Context

`WKContentRuleListStore::compileContentRuleListForIdentifier:encodedContentRuleList:completionHandler:` is asynchronous. Loading `config.url` before the completion handler fires would race rule compilation and allow initial ad requests through.

## Decisions

- Isolate all `adblock` rule parsing and Apple Content Blocking JSON conversion in `harbourlight-blocker` so future Linux/Windows blockers reuse it.
- Keep `unsafe` Objective-C WebKit calls confined to `crates/harbourlight-shell/src/blocker.rs` with minimal `objc2-web-kit`, `objc2-foundation`, `objc2`, and `block2` feature flags.
- Start the macOS webview on `about:blank` and navigate to `config.url` in the completion handler (even if compilation fails, logging the error so the window never stays blank).
- Record rule count, conversion time, and total WebKit compile time on stderr.

## Risks / Trade-offs

- `adblock` is MPL-2.0; keeping it as an external crate avoids mixing MPL source code into MIT crates.
- `WKContentRuleList` has Apple rule-count limits that have not yet been stress-tested against full EasyList/EasyPrivacy.
