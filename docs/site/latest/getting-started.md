---
title: Getting started
version: latest
---

# Getting started

Download Harbourlight from
[GitHub Releases](https://github.com/pilgrimagesoftware/Harbourlight/releases/latest),
or build it from source.

## Install with Homebrew (macOS)

On **macOS 14 or newer (Apple Silicon)**, install via the Pilgrimage Software
Homebrew tap:

```sh
brew tap pilgrimagesoftware/tap
brew trust pilgrimagesoftware/tap
brew install --cask harbourlight
```

Homebrew 7 refuses to load a cask from a third-party tap until you trust it
(`Refusing to load cask ... from untrusted tap`), so the `brew trust` step is
required. It records the tap in `~/.homebrew/trust.json` (or
`$XDG_CONFIG_HOME/homebrew/trust.json`).

The cask installs `Harbourlight.app` to `/Applications` and clears the
Gatekeeper quarantine attribute automatically, so the manual `xattr` step below
is not needed. Update with:

```sh
brew upgrade --cask harbourlight
```

There is no Linux formula yet; use the release archive below.

## Download and install

| Platform | Download | Contents |
| --- | --- | --- |
| macOS 14+ (Apple Silicon) | `Harbourlight_<version>_aarch64.dmg` | `Harbourlight.app` (bundles `harbourlight-shell`) |
| Linux (`x86_64`) | `Harbourlight_<version>_x86_64-unknown-linux-gnu.tar.gz` | `harbourlight-app`, `harbourlight-shell`, `harbourlight-gen` |
| Linux (`arm64`) | `Harbourlight_<version>_aarch64-unknown-linux-gnu.tar.gz` | `harbourlight-app`, `harbourlight-shell`, `harbourlight-gen` |
| Windows (`x86_64`) | `Harbourlight_<version>_x86_64-pc-windows-msvc.zip` | `harbourlight-app.exe`, `harbourlight-shell.exe`, `harbourlight-gen.exe` |

### macOS

1. Open `Harbourlight_<version>_aarch64.dmg` and drag **Harbourlight.app** to
   **Applications**.
2. Prebuilt macOS builds are ad-hoc signed rather than notarised with a
   Developer ID certificate. If Gatekeeper blocks a copy downloaded through a
   browser, clear the quarantine attribute once:

   ```sh
   xattr -d com.apple.quarantine /Applications/Harbourlight.app
   ```

3. Open **Harbourlight** from Applications or Spotlight to create, launch, and
   remove web apps without using the terminal.

### Updates

The desktop app queries
`https://api.github.com/repos/pilgrimagesoftware/Harbourlight/releases/latest`
(15-second timeout, 1 MiB response cap) and compares stable `MAJOR.MINOR.PATCH`
release tags against the installed version. Prerelease tags are ignored.

- **Automatic checks:** enabled by default on a **Daily** schedule. Open
  **Update settings** in the top bar to turn automatic checks off or switch the
  frequency between **Daily**, **Weekly**, and **Monthly**. Preferences are
  saved immediately in `<app_data_dir>/Harbourlight/settings.json`.
- **Manual checks:** click **Check for updates** in the top bar at any time —
  this runs even if automatic checks are disabled.
- **Upgrade guidance:** when a newer release is available, a dismissible banner
  appears with a **View release** button opening the GitHub Release page. On
  macOS, if Harbourlight detects a Homebrew cask installation under
  `/Applications` or `~/Applications`, the banner also displays a copyable
  `brew upgrade --cask harbourlight` command.

See [Configuration](../configuration/#launcher-settings) for the full
`settings.json` schema.

### Verify checksums

Every release attaches a `SHA256SUMS` file covering all downloads:

```sh
shasum -a 256 -c SHA256SUMS   # macOS
sha256sum -c SHA256SUMS       # Linux
```

## Quick presets

The desktop app includes a curated **Preset** dropdown (Gmail, Google
Calendar, Outlook, Fastmail, Slack, Discord, GitHub, Notion, Linear, YouTube,
Bluesky, and Mastodon) that prefills the name and URL in one click. Both fields
remain editable before creation for Workspace domains or self-hosted instances,
and third-party logos are intentionally omitted so you can supply your own icon
file — or tick **Use site favicon as icon** in the **New web app** form to
fetch the site's favicon (such as `apple-touch-icon.png` or `favicon.ico`) when
creating the app. If neither is provided, Harbourlight uses its own default
lighthouse icon.

## Editing existing apps

In `Harbourlight.app`, click **Edit** on any app card to open the edit dialog
and change its name, URL, colour scheme, or icon (the **New web app** sidebar
and its preset dropdown are always dedicated to creating new apps):

- Your existing `profile_id` and `bundle_id` are kept intact, so cookies,
  `localStorage`, and signed-in sessions are preserved.
- Leave **Icon path** blank (and **Use site favicon as icon** unchecked) to
  keep the app's current icon.
- Renaming an app creates the new bundle first, removes the previous bundle
  only after generation succeeds, and refuses to overwrite a different app
  already using the target name.
- Click **Cancel** or press **Escape** at any time to close the dialog without
  changes.

## Updating outdated apps

Each app you create carries its own copy of the Harbourlight runtime. When a new
launcher ships a newer runtime, apps built with the old one show **Out of date**
in **Your apps**, and an update bar appears above the list. Tick the apps you
want and choose **Update selected**, or choose **Update all** and confirm. Harbourlight
rebuilds each app in place, keeping its name, URL, colour scheme, icon and
profile, so saved logins and session data are preserved. Apps created before
this feature appear as out of date once, until they are rebuilt.

If some apps fail to update, the status below the bar lists the first few with
the reason, and the rest stay marked as out of date so you can try again.

Harbourlight compares only the runtime inside each app, so a launcher release
that does not change the runtime does not flag your apps.

On macOS, rebuilt apps are signed again with an ad-hoc signature. macOS may
therefore ask you to grant permissions again (camera, microphone, location) and
may prompt for keychain access the first time each rebuilt app runs. Try
updating a few apps first with **Update selected** before choosing **Update all**.

## Missing bundles and removing apps

- **Recreate a missing bundle:** if an app bundle or folder is deleted or moved
  outside Harbourlight, its card shows **Bundle not found on disk** with a
  **Recreate** button in place of **Launch**. Clicking **Recreate** regenerates
  the app in its original parent folder (falling back to the default apps
  folder if needed) with the same `profile_id`, `bundle_id`, name, URL, and
  colour scheme, so saved logins and session data are preserved. Because the
  previous bundle is missing, it starts with Harbourlight's default icon; use
  **Edit** afterwards if you want to set a custom icon or fetch the site's
  favicon.
- **Confirm removal:** clicking **Remove** opens a confirmation dialog showing
  the app name (and its path on disk when present) before removing the entry
  from `apps.json` and deleting the bundle. Saved logins in the app's profile
  directory are not deleted. **Cancel** is focused by default, and pressing
  **Escape** cancels without making changes.

## Build from source

### Prerequisites

- macOS 14 or newer (Apple Silicon or Intel), Linux, or Windows.
- `rustup` (the pinned toolchain in `rust-toolchain.toml` installs on first use).
- On macOS: Xcode Command Line Tools (`sips`, `iconutil`, and `codesign`).
- On Linux: WebKitGTK / GTK development headers (`libwebkit2gtk-4.1-dev`,
  `libxdo-dev`, `libssl-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`).

### Build the desktop app, shell, and generator

From the repository root:

```sh
cargo build --release -p harbourlight-app -p harbourlight-shell -p harbourlight-gen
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
