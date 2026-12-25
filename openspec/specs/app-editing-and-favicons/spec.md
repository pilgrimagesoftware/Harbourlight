# App Editing and Site Favicons Specification

## Purpose

Defines in-place web-app editing (`update_app`) with preserved `profile_id`,
`bundle_id`, and existing icons, plus opt-in bounded site favicon fetching in
`harbourlight-app`.

## Requirements

### Requirement: In-place app editing preserves identity and session storage
`update_app` SHALL update an existing registry entry identified by `profile_id`
by regenerating its bundle or folder with the original `profile_id` and
`bundle_id`. Unknown `profile_id` values SHALL return an error without creating
or mutating files.

#### Scenario: Edit URL or colour scheme without losing logins or icon
- **WHEN** a user edits an app's URL or colour scheme and leaves **Icon path**
  blank with **Use site favicon as icon** unchecked
- **THEN** `update_app` preserves `profile_id`, `bundle_id`, and the existing
  bundle icon (copied to a temporary file prior to regeneration) and updates
  `apps.json`

#### Scenario: Safe rename without clobbering unrelated apps
- **WHEN** a user renames an app to a name whose target path differs from the
  existing bundle path
- **THEN** `update_app` passes `overwrite: false`, creates the new bundle,
  removes the previous bundle only after generation succeeds, and updates
  `apps.json`
- **AND** fails without removing the previous bundle if an unrelated app
  already occupies the target path

### Requirement: Dedicated edit dialog isolated from app creation
The **New web app** sidebar (including its **Preset** dropdown) SHALL remain
dedicated solely to creating new apps. Clicking **Edit** on an app card SHALL
open a dedicated modal dialog identifying the target app by name, omitting the
**Preset** dropdown, and invoking `update_app` on submit.

#### Scenario: Closing the edit dialog leaves creation unaffected
- **WHEN** a user clicks **Cancel**, presses **Escape**, or removes the app
  currently being edited
- **THEN** the edit dialog closes, clears the active `profile_id`, and leaves
  the **New web app** sidebar ready to create a separate app

### Requirement: Opt-in, bounded site favicon fetching
When **Use site favicon as icon** is enabled on create or edit,
`harbourlight-app` SHALL fetch the site's favicon on demand inside a blocking
worker task with a 10-second timeout, 512 KiB HTML limit, 2 MiB icon limit,
`http`/`https` scheme allow-listing (no HTTPS-to-HTTP downgrades), and
magic-byte format detection (`png`, `ico`, `svg`). Temporary files SHALL be
deleted automatically when dropped.

#### Scenario: Platform-compatible icon selection
- **WHEN** fetching a favicon for an `http` or `https` URL
- **THEN** macOS selects PNG (or converts ICO to PNG via `sips`), Linux selects
  PNG or SVG, and Windows selects ICO
- **AND** unsupported schemes (such as `file://` or `data:`) return an error
  without making network requests
