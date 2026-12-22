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

### Linux portable app and `.desktop` launcher

```sh
./target/release/harbourlight-gen \
  --target linux \
  --name "Mail" \
  --url "https://mail.example.com/" \
  --shell ./target/release/harbourlight-shell \
  --icon ./path/to/icon.png \
  --out ~/Apps
```

To show the app in your desktop launcher, copy the generated `.desktop` file:

```sh
cp ~/Apps/Mail/app.harbourlight.generated.mail.desktop ~/.local/share/applications/
```

Because `Exec=` and `Icon=` store absolute paths, regenerate with `--overwrite`
if you move the app folder later.

### Windows portable app and shortcut

```powershell
.\target\release\harbourlight-gen.exe `
  --target windows `
  --name "Mail" `
  --url "https://mail.example.com/" `
  --shell .\target\release\harbourlight-shell.exe `
  --icon .\path\to\icon.ico `
  --out "$env:LOCALAPPDATA\Programs\Harbourlight"
```

When run on Windows, `harbourlight-gen` creates `Mail.lnk` beside
`harbourlight-shell.exe`. When cross-generating with `--target windows` from
macOS or Linux, `.lnk` creation is skipped and the portable folder is still
ready to run.

### Generator options

| Flag | Required | Description |
| --- | --- | --- |
| `--name` | Yes | Display name for the app and bundle/folder filename. |
| `--url` | Yes | Target `http` or `https` URL. |
| `--shell` | Yes | Path to the prebuilt `harbourlight-shell` binary. |
| `--target` | No | Output layout: `macos`, `linux`, or `windows` (defaults to host OS). |
| `--out` | No | Output directory (defaults to `.`). |
| `--icon` | No | `.icns`/`.png` on macOS, `.png`/`.svg` on Linux, `.ico` on Windows. |
| `--blocklists` | No | Directory of `.txt` filter lists to bundle with the app. |
| `--bundle-id` | No | Explicit reverse-DNS identifier (derived from `--name` when omitted). |
| `--profile-id` | No | Explicit UUID for persistent storage (random UUID v4 when omitted). |
| `--no-sign` | No | Skip ad-hoc codesigning (macOS only). |
| `--overwrite` | No | Replace an existing app bundle or folder at the destination path. |

> **Tip:** To keep existing logins when regenerating an app, pass the same
> `--profile-id` found in the existing bundle's
> `Contents/Resources/harbourlight.json`.
