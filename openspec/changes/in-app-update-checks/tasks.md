# Tasks

- [x] Add `updates.rs` with GitHub Releases check, semver comparison, URL allow-list, and Homebrew detection.
- [x] Add `auto_check_updates`, `update_check_frequency`, and `last_update_check` to `AppSettings` in `registry.rs`.
- [x] Wire `get_update_preferences`, `set_update_preferences`, `check_for_updates`, and `open_release_url` IPC commands.
- [x] Add **Check for updates**, collapsible **Update settings** panel, and dismissible update banner to `ui/`.
- [x] Add unit and localhost HTTP round-trip tests in `tests/updates.rs` and backward-compatibility tests in `tests/registry.rs`.
- [x] Write `ADR-0010`, this OpenSpec change, and update `docs/site/latest/{getting-started,configuration}.md`.
