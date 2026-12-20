## 1. Implementation

- [x] 1.1 Create `crates/harbourlight-shell` with `app.windows: []` and `load_config` / `data_directory` helpers
- [x] 1.2 Replace mislabeled JPEG `icons/icon.png` with valid 512×512 8-bit RGBA PNG
- [x] 1.3 Add Tauri v2 Linux system dependencies to `.github/workflows/ci.yml` and ignore `**/gen/schemas/`

## 2. Verification

- [x] 2.1 Pass `make ci` locally (fmt, clippy, unit/integration tests)
- [x] 2.2 Verify two-copy cookie and `localStorage` isolation on macOS 27.3
- [x] 2.3 Open PR #4 against `develop`
- [ ] 2.4 Verify two-process isolation on Windows and Linux
