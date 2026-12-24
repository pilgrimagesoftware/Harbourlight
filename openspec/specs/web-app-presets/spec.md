# Web-App Presets Specification

## Purpose

Defines the curated, single-source web-app preset catalogue exposed by
`harbourlight-app` for editable one-click form prefill without bundled
third-party logos.

## Requirements

### Requirement: Single-source curated preset catalogue
`harbourlight-app` SHALL expose a single static preset catalogue from
`crates/harbourlight-app/src/presets.rs` via the `list_presets` IPC command.
Every preset SHALL define a unique non-empty `id`, unique non-empty `name`,
non-empty `category`, and valid `https://` URL with a non-empty host. Third-party
trademarked logos SHALL NOT be bundled in the repository.

#### Scenario: Preset catalogue validation
- **WHEN** `list_presets()` is invoked
- **THEN** it returns all entries in `DEFAULT_PRESETS` with unique IDs and
  names and valid HTTPS URLs

### Requirement: Editable one-click form prefill
The **New web app** form in `harbourlight-app` SHALL group presets by
`category` and, on selection, populate the **Name** and **URL** fields while
leaving both inputs editable before submission. Platform scope is macOS 14+,
Linux, and Windows identically.

#### Scenario: Self-hosted or Workspace domain override
- **WHEN** a user selects a preset (for example **Mastodon** or **Gmail**) and
  edits the URL or name before clicking **Create app**
- **THEN** `create_app` receives the user-edited values and resets the preset
  selector back to its placeholder after creation
