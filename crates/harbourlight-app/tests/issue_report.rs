use std::cell::RefCell;

use harbourlight_app::issue_report::{
    ISSUE_REPO_SLUG, IssueKind, diagnostics_markdown, is_allowed_issue_url, scrub_home, submit_with,
};
use harbourlight_app::updates::InstallMethod;
use postillion::ForgeRunner;

struct CapturedIssue {
    repo:  String,
    title: String,
    body:  String,
    label: Option<String>,
}

struct FakeForge {
    ready:    bool,
    result:   Result<String, String>,
    captured: RefCell<Option<CapturedIssue>>,
}

impl FakeForge {
    fn new(ready: bool, result: Result<String, String>) -> Self {
        Self { ready,
               result,
               captured: RefCell::new(None) }
    }
}

impl ForgeRunner for FakeForge {
    fn ready(&self) -> bool {
        self.ready
    }

    fn create_issue(&self, repo: &str, title: &str, body: &str, label: Option<&str>)
                    -> Result<String, String> {
        *self.captured.borrow_mut() = Some(CapturedIssue { repo:  repo.to_owned(),
                                                           title: title.to_owned(),
                                                           body:  body.to_owned(),
                                                           label: label.map(str::to_owned), });
        self.result.clone()
    }
}

#[test]
fn formats_diagnostics_and_validates_issue_urls() {
    let md = diagnostics_markdown("0.7.0", "macos", "aarch64", InstallMethod::Homebrew);
    assert!(md.contains("- **Version:** 0.7.0"));
    assert!(md.contains("- **OS:** macos (aarch64)"));
    assert!(md.contains("- **Install:** homebrew"));

    assert!(is_allowed_issue_url(&format!("https://github.com/{ISSUE_REPO_SLUG}/issues/new?title=hi")));
    assert!(is_allowed_issue_url(&format!("https://github.com/{ISSUE_REPO_SLUG}/issues/63")));
    assert!(!is_allowed_issue_url(&format!("http://github.com/{ISSUE_REPO_SLUG}/issues/63")));
    assert!(!is_allowed_issue_url("https://github.com/other/repo/issues/new"));
    assert!(!is_allowed_issue_url(&format!("https://user:pass@github.com/{ISSUE_REPO_SLUG}/issues/new")));
    assert!(!is_allowed_issue_url(&format!("https://github.com/{ISSUE_REPO_SLUG}/issues-evil/1")));
    assert!(!is_allowed_issue_url("file:///tmp/x"));
}

#[test]
fn submits_through_gh_with_scrubbing_and_labels() {
    let forge = FakeForge::new(true,
                               Ok(format!("https://github.com/{ISSUE_REPO_SLUG}/issues/99")));
    let result = submit_with("Broken button",
                             "Clicked and nothing happened",
                             IssueKind::Bug,
                             "- **Path:** /Users/alice/test\n",
                             &forge,
                             |_| panic!("browser opener should not run"),
                             Some("/Users/alice"));
    assert_eq!(result.status, "filed");
    assert_eq!(result.url.as_deref(),
               Some("https://github.com/pilgrimagesoftware/Harbourlight/issues/99"));

    let captured = forge.captured.into_inner().unwrap();
    assert_eq!(captured.repo, ISSUE_REPO_SLUG);
    assert_eq!(captured.title, "Broken button");
    assert!(captured.body.contains("Clicked and nothing happened"));
    assert!(!captured.body.contains("/Users/alice"));
    assert_eq!(captured.label.as_deref(), Some("bug"));
}

#[test]
fn reports_gh_failure_and_browser_fallback() {
    let failing = FakeForge::new(true, Err("auth expired".to_owned()));
    let failed = submit_with("T", "D", IssueKind::Other, "", &failing, |_| false, None);
    assert_eq!(failed.status, "file_failed");
    assert!(failed.message.contains("auth expired"));

    let unavailable = FakeForge::new(false, Ok(String::new()));
    let opened_url = RefCell::new(None);
    let fallback = submit_with("Feature idea",
                               "Add dark mode",
                               IssueKind::Enhancement,
                               "- **Version:** 0.7.0\n",
                               &unavailable,
                               |url| {
                                   *opened_url.borrow_mut() = Some(url.to_owned());
                                   true
                               },
                               None);
    assert_eq!(fallback.status, "browser_ready");
    let url = opened_url.into_inner().unwrap();
    assert!(is_allowed_issue_url(&url));
    assert!(url.contains("labels=enhancement"));

    let browser_fail = submit_with("T", "D", IssueKind::Bug, "", &unavailable, |_| false, None);
    assert_eq!(browser_fail.status, "browser_failed");
}

#[test]
fn scrubs_home_paths_from_rebuild_error_text_in_descriptions() {
    let forge = FakeForge::new(true,
                               Ok(format!("https://github.com/{ISSUE_REPO_SLUG}/issues/1")));
    let description = "Mail (Bundle path /Users/alice/Applications/Mail.app is a symbolic link)";
    submit_with("Update failed",
                description,
                IssueKind::Bug,
                "",
                &forge,
                |_| false,
                Some("/Users/alice"));
    let captured = forge.captured.into_inner().unwrap();
    assert!(!captured.body.contains("/Users/alice"));
}

#[test]
fn scrub_home_ignores_missing_or_root_home() {
    assert_eq!(scrub_home("/a/b", None), "/a/b");
    assert_eq!(scrub_home("/a/b", Some("/")), "/a/b");
    assert_eq!(scrub_home("/Users/x/y", Some("/Users/x/")), "~/y");
}

#[test]
fn scrub_home_ignores_homes_that_trim_to_nothing_or_sit_at_the_root() {
    for home in ["//", "\\\\", "/h"] {
        assert_eq!(scrub_home("/home/x and /h/y", Some(home)),
                   "/home/x and /h/y",
                   "home {home:?}");
    }
}

#[test]
fn scrub_home_matches_whole_path_components_only() {
    assert_eq!(scrub_home("/Users/alice/x", Some("/Users/al")),
               "/Users/alice/x");
    assert_eq!(scrub_home("a /Users/al/x, /Users/al.", Some("/Users/al")),
               "a ~/x, ~.");
    assert_eq!(scrub_home("/Users/al", Some("/Users/al/")), "~");
}

#[test]
fn scrub_home_is_case_insensitive_only_on_macos() {
    let scrubbed = scrub_home("/users/alice/x", Some("/Users/alice"));
    if cfg!(target_os = "macos") {
        assert_eq!(scrubbed, "~/x");
    }
    else {
        assert_eq!(scrubbed, "/users/alice/x");
    }
}

#[test]
fn diagnostics_markdown_has_no_paths_to_scrub() {
    let md = diagnostics_markdown("0.8.2", "macos", "aarch64", InstallMethod::Direct);
    assert_eq!(scrub_home(&md, Some("/Users/alice")), md);
    assert!(!md.contains('/'));
}

#[test]
fn scrub_home_handles_multibyte_text_around_the_home_path() {
    let home = Some("/Users/alice");
    assert_eq!(scrub_home("Crash in café menu, path /Users/alice/x", home),
               "Crash in café menu, path ~/x");
    assert_eq!(scrub_home("🦀 /Users/alice/🦀", home), "🦀 ~/🦀");
    assert_eq!(scrub_home("é/Users/al x", Some("/Users/al")), "é~ x");
    assert_eq!(scrub_home("/Users/alicé", home), "/Users/alicé");
}
