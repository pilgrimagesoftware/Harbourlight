//! In-app issue reporting backed by Postillion (`default-features = false`).

use std::process::Command;

use postillion::{Config, ForgeRunner, GhRunner, Outcome, Report, submit};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::updates::{InstallMethod, detect_install_method};

/// GitHub repository slug where Harbourlight issues are filed.
pub const ISSUE_REPO_SLUG: &str = "pilgrimagesoftware/Harbourlight";

/// Menu item identifier registered in the native Help menu.
pub const REPORT_ISSUE_MENU_ID: &str = "report-issue";

/// Category chosen in the Report Issue dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IssueKind {
    Bug,
    Enhancement,
    Other,
}

impl IssueKind {
    /// GitHub label applied when filing this kind of issue.
    pub const fn label(self) -> Option<&'static str> {
        match self {
            Self::Bug => Some("bug"),
            Self::Enhancement => Some("enhancement"),
            Self::Other => None,
        }
    }
}

/// Context returned to the Report Issue dialog when it opens.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IssueReportContext {
    pub repo:        String,
    pub diagnostics: String,
    pub gh_ready:    bool,
}

/// Result of submitting an issue report through Postillion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IssueReportResult {
    pub status:  String,
    pub url:     Option<String>,
    pub message: String,
}

/// Format Harbourlight's scrubbed diagnostic lines as Markdown.
pub fn diagnostics_markdown(version: &str, os: &str, arch: &str, install_method: InstallMethod)
                            -> String {
    let install = match install_method {
        InstallMethod::Homebrew => "homebrew",
        InstallMethod::Direct => "direct",
    };
    format!("- **Version:** {version}\n- **OS:** {os} ({arch})\n- **Install:** {install}\n")
}

/// Collect diagnostics for the currently running Harbourlight executable.
pub fn current_diagnostics() -> String {
    let exe_path = std::env::current_exe().ok();
    let method = detect_install_method(exe_path.as_deref());
    diagnostics_markdown(env!("CARGO_PKG_VERSION"),
                         std::env::consts::OS,
                         std::env::consts::ARCH,
                         method)
}

/// Build a `PATH` string that includes common package-manager binary folders
/// so GUI-launched macOS apps still locate `gh`.
pub fn resolve_gh_path() -> String {
    let existing = std::env::var("PATH").unwrap_or_default();
    if cfg!(target_os = "windows") {
        return existing;
    }
    let extra = ["/opt/homebrew/bin", "/usr/local/bin", "/usr/bin", "/bin"];
    let mut parts: Vec<String> = existing.split(':')
                                         .filter(|p| !p.is_empty())
                                         .map(str::to_owned)
                                         .collect();
    for dir in extra {
        if !parts.iter().any(|p| p == dir) {
            parts.push(dir.to_owned());
        }
    }
    parts.join(":")
}

/// Check whether `gh` is installed and signed in to `github.com`.
pub fn is_gh_ready() -> bool {
    GhRunner::new(resolve_gh_path()).ready()
}

/// Validate that an issue URL points to Harbourlight's GitHub Issues over
/// HTTPS.
pub fn is_allowed_issue_url(raw: &str) -> bool {
    let Ok(url) = Url::parse(raw)
    else {
        return false;
    };
    if url.scheme() != "https"
       || url.host_str() != Some("github.com")
       || !url.username().is_empty()
       || url.password().is_some()
       || url.port().is_some()
    {
        return false;
    }
    let expected = format!("/{ISSUE_REPO_SLUG}/issues");
    let path = url.path();
    path == expected
    || path.strip_prefix(&expected)
           .is_some_and(|rest| rest.starts_with('/'))
}

/// Open a validated Harbourlight GitHub Issues URL in the default browser.
pub fn open_issue_url(raw_url: &str) -> bool {
    if !is_allowed_issue_url(raw_url) {
        return false;
    }
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = Command::new("open");
        c.arg(raw_url);
        c
    };
    #[cfg(target_os = "linux")]
    let mut cmd = {
        let mut c = Command::new("xdg-open");
        c.arg(raw_url);
        c
    };
    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = Command::new("rundll32");
        c.args(["url.dll,FileProtocolHandler", raw_url]);
        c
    };
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    let mut cmd = Command::new("xdg-open");
    cmd.spawn().is_ok()
}

fn bytes_match(a: &[u8], b: &[u8]) -> bool {
    if cfg!(target_os = "macos") {
        a.eq_ignore_ascii_case(b)
    }
    else {
        a == b
    }
}

/// Replace the home directory in `text` with `~` so rebuild errors pasted into
/// a report do not leak the user's account name.
///
/// Only whole path components match (`/Users/al` leaves `/Users/alice`
/// alone), case-insensitively on macOS. A home with no separator below the
/// root, such as `/` or `/h`, is too broad to scrub safely and is ignored.
pub fn scrub_home(text: &str, home: Option<&str>) -> String {
    let Some(home) = home.map(|h| h.trim_end_matches(['/', '\\']))
    else {
        return text.to_owned();
    };
    if !home.get(1..)
            .is_some_and(|below_root| below_root.contains(['/', '\\']))
    {
        return text.to_owned();
    }
    let (home, bytes) = (home.as_bytes(), text.as_bytes());
    let mut out = String::with_capacity(text.len());
    let (mut copied, mut at) = (0, 0);
    while at + home.len() <= bytes.len() {
        let end = at + home.len();
        // Matching bytes can start or end inside a multi-byte character of
        // `text`.
        let whole = text.is_char_boundary(at)
                    && text.get(end..).is_some_and(|rest| {
                                          rest.chars().next().is_none_or(|c| {
                                                                 !(c.is_alphanumeric()
                                                                   || c == '_'
                                                                   || c == '-')
                                                             })
                                      });
        if whole && bytes_match(&bytes[at..end], home) {
            out.push_str(&text[copied..at]);
            out.push('~');
            (copied, at) = (end, end);
        }
        else {
            at += 1;
        }
    }
    out.push_str(&text[copied..]);
    out
}

/// Submit a report through Postillion using the supplied runner and opener.
pub fn submit_with(title: &str, description: &str, kind: IssueKind, diagnostics: &str,
                   runner: &impl ForgeRunner, open_url: impl Fn(&str) -> bool,
                   home: Option<&str>)
                   -> IssueReportResult {
    let config = Config::new(ISSUE_REPO_SLUG).expect("static repo slug is valid");
    let report = Report { title: scrub_home(title, home),
                          description: scrub_home(description, home),
                          label: kind.label().map(str::to_owned),
                          diagnostics: diagnostics.to_owned(),
                          ..Report::default() };
    match submit(&config, &report, runner, open_url, home) {
        Outcome::Filed(url) => IssueReportResult { status:  "filed".to_owned(),
                                                   message: format!("Filed {url}"),
                                                   url:     Some(url), },
        Outcome::FileFailed(reason) => {
            IssueReportResult { status:  "file_failed".to_owned(),
                                url:     None,
                                message: format!("The GitHub CLI couldn't file it ({reason})."), }
        }
        Outcome::BrowserReady => {
            IssueReportResult { status:  "browser_ready".to_owned(),
                                url:     None,
                                message: "Opened a prefilled issue in your browser.".to_owned(), }
        }
        Outcome::BrowserFailed => {
            IssueReportResult { status:  "browser_failed".to_owned(),
                                url:     None,
                                message: "The browser couldn't be opened. Your report is still here."
                                         .to_owned(), }
        }
        Outcome::Unavailable => {
            IssueReportResult { status:  "unavailable".to_owned(),
                                url:     None,
                                message: "Report needs the GitHub CLI (gh), which is missing or signed out."
                                         .to_owned(), }
        }
    }
}

/// Submit a report using the host `gh` CLI and browser opener.
pub fn submit_issue_report(title: String, description: String, kind: IssueKind)
                           -> Result<IssueReportResult, String> {
    if title.trim().is_empty() {
        return Err("Subject is required.".to_owned());
    }
    if description.trim().is_empty() {
        return Err("Description is required.".to_owned());
    }
    let runner = GhRunner::new(resolve_gh_path());
    let home = std::env::var("HOME").or_else(|_| std::env::var("USERPROFILE"))
                                    .ok();
    let diagnostics = current_diagnostics();
    Ok(submit_with(&title,
                   &description,
                   kind,
                   &diagnostics,
                   &runner,
                   open_issue_url,
                   home.as_deref()))
}
