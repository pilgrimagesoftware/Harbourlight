## 1. Implementation

- [x] 1.1 Add `subscriptions.rs` to `crates/harbourlight-blocker` with `DEFAULT_SUBSCRIPTIONS`, `DEFAULT_REFRESH_INTERVAL`, `is_stale`, and `validate_subscription_text`
- [x] 1.2 Add `shared_blocklists_dir`, `BlocklistSource`, and `load_blocklists_with_source` to `crates/harbourlight-shell`
- [x] 1.3 Add `crates/harbourlight-shell/src/updater.rs` using `reqwest` 0.13.5 (`blocking`, `native-tls`) and wire background refresh into `main.rs`
- [x] 1.4 Add `--blocklists <DIR>` support and validation to `crates/harbourlight-gen`

## 2. Documentation & Verification

- [x] 2.1 Record ADR-0007 (`proposed`) and update `docs/architecture.md` and `docs/site/latest/ad-blocking.md`
- [x] 2.2 Add unit tests for staleness, validation, source precedence, atomic writes, bounded downloads, and generator `--blocklists`
- [x] 2.3 Run `make fmt && make ci`, `openspec validate --all`, and live EasyList/EasyPrivacy download verification
