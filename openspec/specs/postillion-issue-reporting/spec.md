# Postillion Issue Reporting Specification

## Purpose

Defines the in-app **Help → Report Issue…** menu item and native dialog backed
by headless `postillion` (`default-features = false`) in `harbourlight-app`.

## Requirements

### Requirement: Help menu Report Issue item
`harbourlight-app` SHALL preserve `Menu::default` submenus (including standard
Edit and Quit shortcuts) and expose **Help → Report Issue…**, which opens the
in-app Report Issue dialog on macOS 14+, Linux, and Windows.

#### Scenario: Menu item opens dialog without replacing standard menus
- **WHEN** the user selects **Help → Report Issue…**
- **THEN** the main window emits `open-report-issue` and displays the Report
  Issue dialog while standard `Copy`/`Paste`/`Quit` shortcuts remain active
- **AND** `crates/harbourlight-app/capabilities/default.json` grants
  `core:event:allow-listen` and `core:event:allow-unlisten` to the `main`
  window so the frontend listener receives the menu event under Tauri v2 ACLs

### Requirement: Shared Postillion submission and scrubbing
`harbourlight-app` SHALL submit reports through `postillion::submit`
(`default-features = false`), scrubbing diagnostics and home directories,
filing through `gh` when authenticated, and falling back to a prefilled HTTPS
GitHub compose URL otherwise. `open_issue_url` SHALL permit only HTTPS URLs on
`github.com` under `/pilgrimagesoftware/Harbourlight/issues`.

#### Scenario: Authenticated gh files issue with scrubbed diagnostics
- **WHEN** `gh` is ready and the user submits a Bug report
- **THEN** `submit_with` invokes `ForgeRunner::create_issue` with label `bug`
  and scrubbed diagnostics omitting the user's home directory path

#### Scenario: Unauthenticated gh falls back to browser compose URL
- **WHEN** `gh` is not ready and the user submits a Feature request
- **THEN** `submit_with` opens a validated
  `https://github.com/pilgrimagesoftware/Harbourlight/issues/new` URL with
  `labels=enhancement`
