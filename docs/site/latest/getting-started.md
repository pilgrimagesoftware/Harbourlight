---
title: Getting started
version: latest
---

# Getting started

Prebuilt release downloads are not published yet. On **macOS 14 or newer**, you
can build the runtime shell and generator from source today.

## Prerequisites

- macOS 14 or newer (Apple Silicon or Intel).
- `rustup` (the pinned toolchain in `rust-toolchain.toml` installs on first use).
- Xcode Command Line Tools (`sips`, `iconutil`, and `codesign`).

## Build the shell and generator

From the repository root:

```sh
cargo build --release -p harbourlight-shell -p harbourlight-gen
```

## Generate a macOS app bundle

Use `harbourlight-gen` to wrap any `http` or `https` web app into a standalone
`.app` bundle:

```sh
./target/release/harbourlight-gen \
  --name "Mail" \
  --url "https://mail.example.com/" \
  --shell ./target/release/harbourlight-shell \
  --icon ./path/to/icon.png \
  --out ~/Applications
```

Then open it from Finder or the terminal:

```sh
open ~/Applications/Mail.app
```

### Generator options

| Flag | Required | Description |
| --- | --- | --- |
| `--name` | Yes | Display name for the app and `.app` bundle filename. |
| `--url` | Yes | Target `http` or `https` URL. |
| `--shell` | Yes | Path to the prebuilt `harbourlight-shell` binary. |
| `--out` | No | Output directory (defaults to `.`). |
| `--icon` | No | `.icns` or `.png` icon (PNG conversion uses macOS `sips`/`iconutil`). |
| `--bundle-id` | No | Explicit `CFBundleIdentifier` (derived from `--name` when omitted). |
| `--profile-id` | No | Explicit UUID for persistent storage (random UUID v4 when omitted). |
| `--no-sign` | No | Skip ad-hoc codesigning. |
| `--overwrite` | No | Replace an existing `.app` bundle at the destination path. |

> **Tip:** To keep existing logins when regenerating an app, pass the same
> `--profile-id` found in the existing bundle's
> `Contents/Resources/harbourlight.json`.
