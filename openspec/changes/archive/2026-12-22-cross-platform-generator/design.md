## Context

`harbourlight-gen` already validates `AppConfig`, `shell_bin`, `bundle_id`,
and optional `blocklists/` before staging into a sibling temporary directory
guarded by `CleanupDir`. This change generalizes the staging pipeline across
macOS, Linux, and Windows with no new external crate dependencies.

## Decisions

- **Shared preflight helper (`prepare_bundle`)**: validates config, shell
  binary, optional blocklists directory, bundle identifier, sanitized app
  name, and `--overwrite` guard once for every platform.
- **Linux `.desktop` escaping**:
  - `Name=` escapes `\`, `\n`, `\r`, `\t` per the Desktop Entry spec.
  - `Exec=` double-quotes the final executable path and escapes `"`, `` ` ``,
    `$`, `\`, and `%` (as `%%`).
  - `Icon=` stores the final absolute icon path when an icon is copied.
- **Windows shortcut safety**:
  - Runs PowerShell `WScript.Shell` `CreateShortcut` on Windows hosts only,
    passing every path and description via environment variables
    (`HL_LNK_PATH`, `HL_TARGET_PATH`, `HL_WORK_DIR`, `HL_DESC`,
    `HL_ICON_PATH`) so special characters cannot inject commands.
  - On non-Windows hosts, skips `.lnk` creation with a concise `stderr` note.
- **Per-platform icon formats**:
  - macOS: `.icns` or `.png` (macOS-only conversion).
  - Linux: `.png` (`icon.png`) or `.svg` (`icon.svg`).
  - Windows: `.ico` (`icon.ico`).
- **Keep `--out` self-contained**: no files are written outside `--out`.

## Risks / Trade-offs

- **Moving a generated Linux folder invalidates absolute `Exec=`/`Icon=`
  paths** → Documented in `docs/site/latest/getting-started.md`; users can
  pass `--overwrite` to regenerate at the final destination.
- **Cross-generating Windows from macOS/Linux omits `.lnk`** → Portable folder
  still runs `harbourlight-shell.exe` directly; `.lnk` is created when run on
  Windows.
