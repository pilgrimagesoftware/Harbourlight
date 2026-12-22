---
id: ADR-0008
title: Cross-platform app generation for Windows and Linux
status: proposed
date: 2026-12-21
tags: [generator, windows, linux, macos, packaging]
---

# ADR-0008: Cross-platform app generation for Windows and Linux

## Context

`harbourlight-gen` originally generated only macOS `.app` bundles. Meanwhile,
`harbourlight-shell` already compiles and resolves `harbourlight.json` and
`blocklists/*.txt` beside the executable on Windows and Linux. Users on Windows
and Linux need a supported generator output layout with desktop launcher
metadata and no extra runtime dependencies.

## Decision

We extend `harbourlight-gen` with a `TargetPlatform` enum (`macos`, `linux`,
`windows`) exposed via `--target` (defaulting to the host OS), alongside
`generate_linux_app`, `generate_windows_app`, and `generate_app`.

- **Linux (`<out>/<Name>/`)**: copies `harbourlight-shell` (mode `0o755`),
  writes `harbourlight.json`, copies optional `blocklists/*.txt` and `.png`/`.svg`
  icon (`icon.png` / `icon.svg`), and generates a freedesktop Desktop Entry
  1.5 file (`<bundle_id>.desktop`) with properly escaped `Name=` and `Exec=`
  fields pointing to the final absolute executable path.
- **Windows (`<out>/<Name>/`)**: copies `harbourlight-shell.exe`, writes
  `harbourlight.json`, copies optional `blocklists/*.txt` and `.ico` icon
  (`icon.ico`), and on Windows hosts creates `<Name>.lnk` via PowerShell's
  `WScript.Shell` COM API using environment variables (avoiding script
  injection from app names or paths). On non-Windows hosts, `.lnk` creation is
  skipped with a stderr notice so portable folder layouts can still be
  generated and tested anywhere.
- **macOS (`<out>/<Name>.app`)**: unchanged.

All three targets share input validation, `blocklists/*.txt` collection, and
atomic sibling staging via `CleanupDir`.

## Options considered

- **Portable directory + native launcher metadata (`.desktop` / `.lnk`)** —
  chosen. Zero extra crate dependencies, testable across hosts via `--target`,
  and matches `harbourlight-shell`'s beside-executable lookup.
- **Hand-roll binary MS-SHLLINK (`.lnk`) files on non-Windows hosts** —
  rejected due to format complexity and fragility compared to Windows' native
  `WScript.Shell` API.
- **Generate full `.deb`/`.rpm`/`.msi` installers now** — rejected as
  premature while the Windows and Linux shells are still awaiting native
  runtime verification.
- **Write `.desktop` straight into `~/.local/share/applications/`** — rejected
  to keep generator output strictly inside `--out` with no hidden side effects.

## Consequences

- `harbourlight-gen` compiles with no new dependencies.
- Linux users copy `<out>/<Name>/<bundle_id>.desktop` into
  `~/.local/share/applications/` to add the app to their launcher.
- Windows CI can directly verify `.lnk` shortcut creation, while macOS/Linux
  hosts can still generate and inspect Windows portable folders with
  `--target windows`.
- `harbourlight-shell` requires no code changes because it already checks
  beside the executable before `../Resources/`.
