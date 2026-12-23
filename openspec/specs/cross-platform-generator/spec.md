# Cross-Platform Generator Specification

## Purpose

Defines target-platform selection and standalone portable app layouts for Linux
(`.desktop`) and Windows (`.exe` + `.lnk`) in `harbourlight-gen`.

## Requirements

### Requirement: Target platform selection
`harbourlight-gen` SHALL accept an optional `--target` flag accepting
`macos`, `linux`, or `windows`, defaulting to the current host OS.

#### Scenario: Explicit cross-platform target
- **WHEN** `harbourlight-gen` is invoked with `--target linux` or
  `--target windows`
- **THEN** it produces that platform's layout regardless of the host OS

### Requirement: Linux portable directory and desktop entry
When targeting Linux, `harbourlight-gen` SHALL create `<out>/<Name>/`
containing `harbourlight-shell` (executable on Unix), `harbourlight.json`,
optional `blocklists/*.txt`, optional `icon.png` or `icon.svg`, and
`<bundle_id>.desktop` following Desktop Entry 1.5 syntax with escaped `Name=`
and `Exec=` fields referencing the final destination path.

#### Scenario: Linux generation with icon and blocklists
- **WHEN** `generate_linux_app` runs with a `.png` icon and `--blocklists`
- **THEN** the output directory contains `harbourlight-shell`,
  `harbourlight.json`, `icon.png`, `blocklists/*.txt`, and a valid
  `<bundle_id>.desktop` referencing the final `Exec=` and `Icon=` paths

#### Scenario: Unsupported Linux icon format
- **WHEN** `generate_linux_app` is given an `.icns` or `.ico` icon
- **THEN** it returns `GenError::UnsupportedIconFormat` without leaving a
  partial output directory

### Requirement: Windows portable directory and shortcut
When targeting Windows, `harbourlight-gen` SHALL create `<out>/<Name>/`
containing `harbourlight-shell.exe`, `harbourlight.json`, optional
`blocklists/*.txt`, and optional `icon.ico`. When executed on a Windows host,
it SHALL also create `<Name>.lnk` pointing to `harbourlight-shell.exe` using
environment-variable-parameterised PowerShell `WScript.Shell`.

#### Scenario: Windows generation with `.ico` icon
- **WHEN** `generate_windows_app` runs with a `.ico` icon
- **THEN** the output directory contains `harbourlight-shell.exe`,
  `harbourlight.json`, `icon.ico`, and on Windows hosts `<Name>.lnk`

#### Scenario: Unsupported Windows icon format
- **WHEN** `generate_windows_app` is given a `.png` or `.icns` icon
- **THEN** it returns `GenError::UnsupportedIconFormat` without leaving a
  partial output directory
