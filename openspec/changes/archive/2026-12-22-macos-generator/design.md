## Context

On macOS, modifying an `.app` bundle's `Info.plist`, icon, or resources invalidates its code signature. Staging into a temp directory and signing last avoids leaving broken partial bundles behind.

## Decisions

- Generate XML `Info.plist` with explicit XML escaping (`&`, `<`, `>`, `"`, `'`) to keep dependencies minimal and allow cross-platform unit tests.
- Use `clap` with `default-features = false` and only `["std", "derive", "help", "usage", "error-context"]`.
- Preserve executable mode (`0o755`) on `Contents/MacOS/harbourlight-shell` on Unix.
- Refuse to overwrite an existing `.app` unless `--overwrite` is supplied.
- Clean up staging and temporary `.iconset` directories via a `Drop` guard (`CleanupDir`).
- Derive reverse-DNS bundle IDs as `app.harbourlight.generated.<slug>` when `--bundle-id` is omitted.

## Risks / Trade-offs

- PNG-to-`.icns` conversion and ad-hoc `codesign` are macOS-only and return typed errors on other platforms.
- Generated bundles work locally; moving them to another Mac triggers Gatekeeper without Developer ID signing and notarisation.
