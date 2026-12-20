## ADDED Requirements

### Requirement: Config discovery
The runtime shell SHALL look for `harbourlight.json` beside the executable first and then in `../Resources/harbourlight.json` (macOS bundle layout).

#### Scenario: Missing config
- **WHEN** neither candidate path exists
- **THEN** the shell returns `ShellError::ConfigNotFound` and exits without opening a window

#### Scenario: Bundle config
- **WHEN** `harbourlight.json` exists in `Contents/Resources/` beside `Contents/MacOS/harbourlight-shell`
- **THEN** the shell parses and validates it using `harbourlight-config`

### Requirement: Isolated per-app storage
The runtime shell SHALL configure every window with `profile_identifier` derived from `config.profile_id`. On Windows and Linux, it SHALL also set `data_directory` to `<data_dir>/Harbourlight/<profile_id>`.

#### Scenario: Separate logins on macOS 14+
- **WHEN** two copies of `harbourlight-shell` run with distinct `profile_id` values on macOS 14+
- **THEN** cookies and `localStorage` persist independently across restarts with no cross-leakage
