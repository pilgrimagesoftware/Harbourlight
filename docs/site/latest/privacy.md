---
title: Privacy policy
version: latest
---

# Privacy policy

*Last updated: 2 January 2027.*

Harbourlight is an open-source desktop home for web applications published by
Pilgrimage Software. Harbourlight has **no accounts, no telemetry, no analytics,
no advertising, and no publisher-operated backend servers**. Pilgrimage Software
does not collect, store, sell, or share your personal information.

## Data stored locally on your device

Harbourlight stores all application data strictly on your own device:

- **Web-app sessions and site storage:** each generated web app persists its
  own authenticated web sessions, cookies, `localStorage`, caches, and other
  site storage in an isolated profile keyed by its `profile_id` UUID. On macOS
  this uses WebKit's `WKWebsiteDataStore(forIdentifier:)`; on Windows and Linux
  this uses the platform webview's per-app data directory (WebView2 on Windows,
  WebKitGTK on Linux).
- **App configuration:** each generated app includes a local
  `harbourlight.json` file containing the app name, URL, `profile_id`, and
  optional colour-scheme preference.
- **Launcher state and preferences:** the desktop launcher stores its registry
  of created apps (`apps.json`), launcher preferences (`settings.json`), and
  shared content-blocking filter lists (`blocklists/`) under your operating
  system's application data directory (`<app_data_dir>/Harbourlight/`).

Removing a generated app or clearing its profile data deletes that local data
from your device. Pilgrimage Software never has access to it.

## Web applications you open

When you launch a web app you added, the embedded webview connects directly to
that website. Your credentials, cookies, and browsing activity are handled under
that website's own privacy policy and terms. Harbourlight does not proxy or
intercept your web traffic.

## Network requests made by Harbourlight

Harbourlight makes outbound network requests only for the following features:

- **Content-blocking filter lists:** on launch, `harbourlight-shell` downloads
  or refreshes the shared **EasyList** and **EasyPrivacy** filter lists from
  `easylist.to` when the local copy is missing or older than 7 days, and saves
  them under `<app_data_dir>/Harbourlight/blocklists/`.
- **Update checks (launcher):** when automatic update checks are enabled (the
  default; you can disable them via `auto_check_updates` in `settings.json`) or
  when you select **Check for updates**, the launcher requests
  `https://api.github.com/repos/pilgrimagesoftware/Harbourlight/releases/latest`
  from GitHub to check the latest release version.
- **Favicon fetching (optional):** when you create an app without supplying a
  custom icon, the launcher fetches the target site's HTML and icon directly
  from that site to save an icon locally.

As with any standard HTTP request, the host serving a requested resource
receives standard request metadata (such as your IP address and user agent) and
handles it under its own privacy policy.

## Issue reporting

If you choose to open **Help → Report Issue…** in `Harbourlight.app`,
Harbourlight uses
[Postillion](https://github.com/pilgrimagesoftware/Postillion) to assemble
basic diagnostics (app version, operating system, architecture, and install
method) with local home-directory paths scrubbed.

Nothing is submitted automatically. A report is sent only when you choose to
file it through the GitHub CLI (`gh`) or your web browser on
`github.com/pilgrimagesoftware/Harbourlight`, at which point GitHub's privacy
policy governs the submitted issue.

## Changes to this policy

Updates to this privacy policy will be published at this URL in the
Harbourlight documentation.

## Contact

If you have questions about this policy, open an issue at
[github.com/pilgrimagesoftware/Harbourlight/issues](https://github.com/pilgrimagesoftware/Harbourlight/issues).
For security vulnerabilities, see
[SECURITY.md](https://github.com/pilgrimagesoftware/Harbourlight/blob/master/SECURITY.md).
