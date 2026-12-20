## 1. Implementation

- [x] 1.1 Create `crates/harbourlight-gen` library and CLI reusing `harbourlight-config`
- [x] 1.2 Implement XML-escaped `Info.plist`, safe bundle ID/filename derivation, and staging cleanup
- [x] 1.3 Support `.icns` copy, macOS PNG → `.icns` conversion, and final ad-hoc `codesign`

## 2. Verification

- [x] 2.1 Pass `make ci` locally (6 tests in `harbourlight-gen`)
- [x] 2.2 Smoke-test generated `.app` against `harbourlight-shell` with `codesign --verify --deep --strict`
- [x] 2.3 Open PR #5 against `develop`
