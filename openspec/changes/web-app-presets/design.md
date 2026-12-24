# Design: Curated web-app presets

## Architecture

1. **Single source of truth (`presets.rs`)**
   - `AppPreset { id: &'static str, name: &'static str, url: &'static str, category: &'static str }`
   - `DEFAULT_PRESETS: &[AppPreset]` holds 12 HTTPS web apps (Gmail, Google
     Calendar, Outlook, Fastmail, Slack, Discord, GitHub, Notion, Linear,
     YouTube, Bluesky, and Mastodon).
   - `list_presets() -> Vec<AppPreset>` returns a serialisable copy.
2. **IPC (`commands.rs` / `lib.rs`)**
   - `list_presets` is registered in `tauri::generate_handler![]` with no
     filesystem or network side effects.
3. **UI (`ui/index.html`, `ui/app.css`, `ui/app.js`)**
   - Startup invokes `list_presets`, groups entries by `category` into
     `<optgroup>` elements, and hides the control gracefully if IPC fails.
   - Selecting a preset assigns `nameInput.value` and `urlInput.value`, leaves
     both editable, updates status text, and focuses `nameInput`.
   - Submitting the form resets the preset selector back to the placeholder.
4. **Validation (`tests/presets.rs`)**
   - Checks non-empty fields, unique `id` and `name`, valid `https://` URLs
     with non-empty hosts, and presence of expected core presets.
