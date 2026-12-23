## 1. Implementation

- [x] 1.1 Create `crates/harbourlight-blocker` with `parse_filter_list`, `default_rules`, and `compile_content_blocking`
- [x] 1.2 Add `load_blocklist` helper to `harbourlight-shell` supporting `blocklist.txt` override
- [x] 1.3 Wire `WKContentRuleListStore` in `crates/harbourlight-shell/src/blocker.rs` and defer navigation from `about:blank`

## 2. Verification

- [x] 2.1 Pass `make ci` locally (11 tests across workspace)
- [x] 2.2 Live-test blocking on macOS 27.3 and record rule count / compile time (8 rules, 1.3 ms convert, 31.9 ms total)
- [x] 2.3 Open PR #6 (stacked on PR #4; retarget to `develop` after PR #4 merges)
- [x] 2.4 Stress-test rule count and compile time with full EasyList/EasyPrivacy (macOS 27.3 release: 80,494 / 57,001 / 137,494 rules; 2.4 s / 2.1 s / 4.7 s compile; all pass)
- [x] 2.5 Implement `blocklists/*.txt` per-list loading and SHA-256 `WKContentRuleListStore` caching (PR #13; verified cold, warm hit, and partial invalidation on macOS 27.3)
