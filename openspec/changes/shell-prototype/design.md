## Context

`harbourlight-shell` runs as a copy of the same prebuilt executable across every generated app, so Tauri's compile-time `identifier` (`app.harbourlight.shell`) is shared. All per-app identity comes from `harbourlight.json` validated by `harbourlight-config`.

## Decisions

- Ship with `app.windows: []` in `tauri.conf.json` and build the `main` window programmatically in `setup` rather than relying on `Context::config_mut()`.
- Look for `harbourlight.json` in `[exe_dir/harbourlight.json, exe_dir/../Resources/harbourlight.json]` so both bare binaries and macOS `.app` bundles work.
- Set `profile_identifier(config.profile_bytes())` unconditionally; on Windows and Linux also set `data_directory(<data_dir>/Harbourlight/<profile_id>)`.
- Ignore `**/gen/schemas/` because `tauri_build::build()` regenerates it on every build.
- Add Linux system dependencies (`libwebkit2gtk-4.1-dev`, `libxdo-dev`, `libssl-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`) to CI for `ubuntu-latest`.

## Risks / Trade-offs

- Two-process isolation on Windows and Linux is wired but not yet verified on those operating systems.
- The source `assets/harbourlight.png` has a faint 1 px dark line at the top edge (carried into `icons/icon.png`), to be cleaned up before release icon generation.
