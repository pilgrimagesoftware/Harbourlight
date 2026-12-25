# Design: Postillion issue reporting in `harbourlight-app`

## Architecture

1. **Menu (`lib.rs`)**
   - Builds from `Menu::default(app.handle())` so standard platform Edit/Window
     submenus (`Cmd+C`, `Cmd+V`, `Cmd+Q`) remain untouched.
   - Appends **Report Issue…** (`report-issue`) to the **Help** submenu (or
     creates a **Help** submenu if absent) and emits `open-report-issue` to the
     main webview window.
2. **Backend (`issue_report.rs`)**
   - `diagnostics_markdown` records `Version`, `OS (arch)`, and `Install`
     method (`homebrew` or `direct`).
   - `resolve_gh_path` appends `/opt/homebrew/bin`, `/usr/local/bin`,
     `/usr/bin`, and `/bin` on Unix so GUI-launched apps locate `gh`.
   - `submit_with` constructs `postillion::Config` and `postillion::Report`,
     delegating scrubbing, body/URL composition, `gh` filing (with label retry),
     and browser fallback to `postillion::submit`.
   - `is_allowed_issue_url` allows only HTTPS URLs on `github.com` (no userinfo
     or custom port) under `/pilgrimagesoftware/Harbourlight/issues`.
3. **IPC (`commands.rs`)**
   - `get_issue_report_context` checks `gh` readiness off the UI thread via
     `spawn_blocking`.
   - `submit_issue_report` validates non-empty subject/description and unknown
     issue types, then runs `submit_issue_report_impl` in `spawn_blocking`.
   - `open_issue_url` validates and opens the URL with the platform opener.
4. **UI (`ui/`)**
   - Dedicated `<dialog id="report-issue-dialog">` opens on
     `open-report-issue`, previews diagnostics, displays whether **Report**
     will file via `gh` or open the browser, prevents closing while submitting,
     and confirms before discarding non-empty drafts.
