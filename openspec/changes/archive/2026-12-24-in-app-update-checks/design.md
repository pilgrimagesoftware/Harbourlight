# Design: In-app update checking

## Architecture

1. **Settings (`registry.rs`)**
   - `UpdateFrequency` enum (`Daily` = 86,400 s, `Weekly` = 604,800 s,
     `Monthly` = 2,592,000 s) with `Display`, `FromStr`, and `interval_secs()`.
   - `AppSettings` persists `theme`, `auto_check_updates` (default `true`),
     `update_check_frequency` (default `daily`), and `last_update_check`
     (`Option<u64>`) atomically in `<app_data_dir>/Harbourlight/settings.json`.
   - Updating theme, update preferences, or `last_update_check` loads the
     existing file first so fields never clobber one another.
2. **Checker (`updates.rs`)**
   - Queries
     `https://api.github.com/repos/pilgrimagesoftware/Harbourlight/releases/latest`
     with `reqwest::blocking::Client` (15 s timeout, 1 MiB response cap,
     `Accept: application/vnd.github+json`, `User-Agent: Harbourlight/<version>`).
   - `parse_version` accepts `MAJOR.MINOR.PATCH` (optional leading `v`/`V`,
     optional `+build`) and rejects prereleases containing `-`.
   - `is_allowed_release_url` permits only HTTPS URLs on `github.com` (no
     userinfo or custom port) under
     `/pilgrimagesoftware/Harbourlight/releases`.
   - `detect_install_method` returns `Homebrew` on macOS only when the running
     executable is inside an `.app/Contents/MacOS/` bundle under `/Applications`
     or `~/Applications` and `/opt/homebrew/Caskroom/harbourlight` or
     `/usr/local/Caskroom/harbourlight` exists; otherwise `Direct`.
3. **IPC & threading (`commands.rs`)**
   - `check_for_updates(force)` checks `is_check_due` when `force == false` and
     runs the blocking HTTP call via `tauri::async_runtime::spawn_blocking`.
   - `get_update_preferences` / `set_update_preferences` expose and persist
     the toggle and frequency.
   - `open_release_url` validates the URL against `is_allowed_release_url`
     before invoking `open` (macOS), `xdg-open` (Linux), or
     `rundll32 url.dll,FileProtocolHandler` (Windows).
4. **UI (`ui/`)**
   - Top bar adds **Check for updates** and **Update settings**.
   - Collapsible `#update-settings-panel` contains the
     **Automatically check for updates** checkbox and **Frequency** selector
     (disabled when unchecked). Changes save immediately.
   - Dismissible `#update-banner` shows the new vs installed version, a
     copyable `brew upgrade --cask harbourlight` command for Homebrew installs,
     and **View release** for direct downloads and release notes.
