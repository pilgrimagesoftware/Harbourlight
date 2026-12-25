# Change: In-app Report Issue dialog via Postillion

## Why

Issue #63 requests integrating Postillion for reporting issues directly from
`harbourlight-app`. Postillion previously required `gpui-kit`, so enabling
headless usage (`default-features = false`) lets Harbourlight reuse the shared
scrubbing, body/URL composition, `gh` CLI filing, and browser fallback logic
without duplicating code or pulling in `gpui-kit`.

## What changes

- Depend on `postillion` with `default-features = false` (referencing
  `pilgrimagesoftware/Postillion#26`).
- Add `crates/harbourlight-app/src/issue_report.rs` wrapping Postillion with
  Harbourlight diagnostics, `PATH` augmentation for GUI-launched `gh`, strict
  HTTPS issue URL allow-listing, and typed IPC results.
- Extend `Menu::default` in `crates/harbourlight-app/src/lib.rs` with
  **Help → Report Issue…**, emitting `open-report-issue`.
- Add `get_issue_report_context`, `submit_issue_report`, and `open_issue_url`
  IPC commands in `commands.rs`.
- Add a native `<dialog id="report-issue-dialog">` in `crates/harbourlight-app/ui/`
  with type chooser (`Bug`, `Feature request`, `Other`), subject, description,
  selectable diagnostics preview, `gh` vs browser route indicator, and discard
  confirmation.
- Add tests in `crates/harbourlight-app/tests/issue_report.rs`.
- Add `ADR-0015` and update `docs/site/latest/faq.md`.

## Non-goals

- Log-file or screenshot attachment pickers in the initial Harbourlight dialog
  (Harbourlight does not yet write a persistent app log file).
- Changing Postillion's existing GPUI window behaviour.

## Related ADRs

- `ADR-0009` — Desktop launcher app and macOS DMG packaging.
- `ADR-0015` — In-app issue reporting via headless Postillion and Help menu.
