## 1. Implementation

- [x] 1.1 Add platform constants (`WINDOWS_SHELL_EXECUTABLE_NAME`, `LINUX_ICON_FILE_STEM`, `WINDOWS_ICON_FILE_NAME`, `DESKTOP_ENTRY_VERSION`) to `crates/harbourlight-gen/src/constants.rs`
- [x] 1.2 Add `TargetPlatform`, `generate_linux_app`, `generate_windows_app`, `generate_app`, and desktop-entry/shortcut helpers to `crates/harbourlight-gen/src/lib.rs`
- [x] 1.3 Add `--target` flag (`macos` | `linux` | `windows`) to `crates/harbourlight-gen/src/main.rs`

## 2. Documentation & Verification

- [x] 2.1 Add unit tests for Linux `.desktop` generation/escaping, Windows layout (and `.lnk` on Windows hosts), icon format checks, blocklists copying, and overwrite guards
- [x] 2.2 Record ADR-0008 (`proposed`) and update `docs/architecture.md` and `docs/site/latest/getting-started.md`
- [x] 2.3 Run `make fmt && make ci` and `openspec validate --all`
