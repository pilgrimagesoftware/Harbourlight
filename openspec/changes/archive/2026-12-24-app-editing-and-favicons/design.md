# Design: App editing and site favicon fetching

## Architecture

1. **Favicon fetcher (`favicon.rs`)**
   - `extract_icon_candidates(html, base_url)` scans `<head>` `<link>` tags for
     `apple-touch-icon` and `icon` entries, ranks them by format and size
     (preferring PNG on macOS, PNG/SVG on Linux, ICO on Windows), blocks
     non-`http`/`https` schemes and HTTPS-to-HTTP downgrades, and appends
     `/apple-touch-icon.png` (non-Windows) and `/favicon.ico` fallbacks.
   - `detect_icon_format(bytes)` inspects magic bytes strictly (PNG, ICO, SVG).
   - `FaviconFile` wraps temporary downloaded or copied icon files and removes
     them on `Drop`.
   - On macOS, `.ico` downloads are converted to `.png` via `sips -s format png`
     before being handed to `harbourlight-gen`.
2. **Icon preservation (`registry.rs`)**
   - `existing_bundle_icon(app_path)` resolves:
     - macOS: `Contents/Resources/AppIcon.icns`
     - Linux: `icon.png`, then `icon.svg`
     - Windows: `icon.ico`
   - When `update_app` receives no explicit `icon_path` and `use_favicon` is
     `false`, the existing icon is copied to a `FaviconFile` before
     regeneration so atomic replacement never reads from a directory being
     replaced.
3. **App editing (`commands.rs`)**
   - `update_app(profile_id, name, url, icon_path, theme, use_favicon)` looks
     up `existing` in `apps.json` by `profile_id`.
   - `overwrite` is `true` only when `planned_app_path(output_dir, name)`
     equals `existing.app_path`; renaming to another existing path fails safely
     instead of clobbering an unrelated app.
   - On rename success, the previous bundle directory is removed before saving
     the updated entry in `apps.json`.
   - Both `create_app` and `update_app` are `async` and run favicon fetching
     inside `tauri::async_runtime::spawn_blocking`.
4. **UI (`ui/index.html`, `ui/app.css`, `ui/app.js`)**
   - Each app card renders **Launch**, **Edit**, and **Remove**.
   - **Edit** switches the left form into edit mode (`Edit web app`, `Save
     changes`, `Cancel`, preset selector hidden, icon path optional with
     `"Leave blank to keep current icon"` placeholder).
   - Removing the app currently being edited or cancelling exits edit mode and
     resets the form cleanly.
