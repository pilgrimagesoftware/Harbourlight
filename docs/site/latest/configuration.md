---
title: Configuration
version: latest
---

# Configuration

Each generated app reads a small JSON file named `harbourlight.json` at
startup.

## Location

`harbourlight-shell` searches two paths in order:

1. `harbourlight.json` beside the executable.
2. `../Resources/harbourlight.json` (used inside macOS `.app` bundles at
   `Contents/Resources/harbourlight.json`).

If neither file exists, the shell exits without opening a window.

## Schema

```json
{
  "name": "Mail",
  "url": "https://mail.example.com/",
  "profile_id": "6f0c1d2e-3a4b-4c5d-8e9f-0a1b2c3d4e5f",
  "theme": "system"
}
```

| Field | Type | Rules |
| --- | --- | --- |
| `name` | string | Required, non-empty after trimming whitespace. Used as the window title. |
| `url` | string | Required `http` or `https` URL. |
| `profile_id` | UUID | Required UUID selecting the app's isolated storage profile. |
| `theme` | string | Optional colour scheme (`system`, `light`, or `dark`; defaults to `system`). |

You can also pass `--theme system|light|dark` to `harbourlight-gen` or pick a
colour scheme when creating an app in `Harbourlight.app`. The launcher's own
appearance preference is stored in `<app_data_dir>/Harbourlight/settings.json`.

## Storage isolation

Every generated app carries its own `profile_id`, so cookies, `localStorage`,
and sessions stay separate between apps:

- **macOS 14+**: uses WebKit's persistent `WKWebsiteDataStore(forIdentifier:)`.
- **Windows and Linux** *(planned)*: pairs `profile_identifier` with a per-app
  data directory keyed by `profile_id`.

Keep the same `profile_id` if you regenerate or update an app and want to stay
signed in.
