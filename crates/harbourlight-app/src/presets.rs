//! Curated catalogue of common web-app presets for one-click form prefill.

use serde::Serialize;

/// A common web-app preset exposed by the launcher to prefill name and URL.
///
/// Third-party trademarked logos are intentionally not bundled in the
/// repository; users can optionally supply their own icon file when creating
/// the app.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct AppPreset {
    pub id:       &'static str,
    pub name:     &'static str,
    pub url:      &'static str,
    pub category: &'static str,
}

/// Single source of truth for default web-app presets.
pub const DEFAULT_PRESETS: &[AppPreset] = &[AppPreset { id:       "gmail",
                                                        name:     "Gmail",
                                                        url:      "https://mail.google.com/",
                                                        category: "Mail & Calendar", },
                                            AppPreset { id:       "google-calendar",
                                                        name:     "Google Calendar",
                                                        url:      "https://calendar.google.com/",
                                                        category: "Mail & Calendar", },
                                            AppPreset { id:       "outlook",
                                                        name:     "Outlook",
                                                        url:      "https://outlook.live.com/mail/",
                                                        category: "Mail & Calendar", },
                                            AppPreset { id:       "fastmail",
                                                        name:     "Fastmail",
                                                        url:      "https://app.fastmail.com/",
                                                        category: "Mail & Calendar", },
                                            AppPreset { id:       "slack",
                                                        name:     "Slack",
                                                        url:      "https://app.slack.com/",
                                                        category: "Messaging", },
                                            AppPreset { id:       "discord",
                                                        name:     "Discord",
                                                        url:      "https://discord.com/app",
                                                        category: "Messaging", },
                                            AppPreset { id:       "github",
                                                        name:     "GitHub",
                                                        url:      "https://github.com/",
                                                        category: "Productivity", },
                                            AppPreset { id:       "notion",
                                                        name:     "Notion",
                                                        url:      "https://www.notion.so/",
                                                        category: "Productivity", },
                                            AppPreset { id:       "linear",
                                                        name:     "Linear",
                                                        url:      "https://linear.app/",
                                                        category: "Productivity", },
                                            AppPreset { id:       "youtube",
                                                        name:     "YouTube",
                                                        url:      "https://www.youtube.com/",
                                                        category: "Media", },
                                            AppPreset { id:       "bluesky",
                                                        name:     "Bluesky",
                                                        url:      "https://bsky.app/",
                                                        category: "Social", },
                                            AppPreset { id:       "mastodon",
                                                        name:     "Mastodon",
                                                        url:      "https://mastodon.social/",
                                                        category: "Social", }];

/// Return the curated preset catalogue for the launcher UI.
pub fn list_presets() -> Vec<AppPreset> {
    DEFAULT_PRESETS.to_vec()
}
