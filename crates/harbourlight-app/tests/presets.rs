use std::collections::HashSet;

use harbourlight_app::presets::{DEFAULT_PRESETS, list_presets};
use url::Url;

#[test]
fn presets_are_unique_valid_https_urls() {
    let presets = list_presets();
    assert!(!presets.is_empty());
    assert_eq!(presets.len(), DEFAULT_PRESETS.len());

    let mut ids = HashSet::new();
    let mut names = HashSet::new();
    for preset in &presets {
        assert!(!preset.id.trim().is_empty());
        assert!(!preset.name.trim().is_empty());
        assert!(!preset.category.trim().is_empty());
        assert!(ids.insert(preset.id), "duplicate preset id: {}", preset.id);
        assert!(names.insert(preset.name),
                "duplicate preset name: {}",
                preset.name);

        let url =
            Url::parse(preset.url).unwrap_or_else(|e| panic!("invalid URL for {}: {e}", preset.id));
        assert_eq!(url.scheme(), "https", "preset {} must use HTTPS", preset.id);
        assert!(url.host_str().is_some_and(|h| !h.is_empty()),
                "preset {} missing host",
                preset.id);
    }
}

#[test]
fn includes_core_common_presets() {
    let ids: HashSet<&str> = DEFAULT_PRESETS.iter().map(|p| p.id).collect();
    for expected in ["gmail",
                     "google-calendar",
                     "outlook",
                     "slack",
                     "discord",
                     "github",
                     "notion",
                     "linear",
                     "youtube",
                     "bluesky",
                     "mastodon"]
    {
        assert!(ids.contains(expected),
                "missing expected preset: {expected}");
    }
}
