use std::error::Error;

use harbourlight_config::Theme;
use harbourlight_shell::{
    BlocklistSource, data_directory, load_blocklists_with_source, load_config,
    shared_blocklists_dir,
};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

fn tauri_theme(theme: Theme) -> Option<tauri::Theme> {
    match theme {
        Theme::System => None,
        Theme::Light => Some(tauri::Theme::Light),
        Theme::Dark => Some(tauri::Theme::Dark),
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let exe = std::env::current_exe()?;
    let exe_dir = exe.parent()
                     .ok_or("executable has no parent directory")?
                     .to_path_buf();
    let config = load_config(&exe_dir)?;

    tauri::Builder::default().setup(move |app| {
        let data_dir = app.path().data_dir().ok();
        let shared_dir = data_dir.as_deref().map(shared_blocklists_dir);
        let (lists, source) = load_blocklists_with_source(&exe_dir, shared_dir.as_deref());

        // Start on `about:blank` so the content blocker is attached before
        // the first request leaves the webview.
        let initial_url = WebviewUrl::External("about:blank".parse()?);
        let mut window = WebviewWindowBuilder::new(app, "main", initial_url)
                .title(&config.name)
                .profile_identifier(config.profile_bytes())
                .theme(tauri_theme(config.theme));
        if cfg!(any(windows, target_os = "linux")) {
            let base = app.path().data_dir()?;
            window = window.data_directory(data_directory(&base, &config.profile_id));
        }
        let webview = window.build()?;
        #[cfg(target_os = "macos")]
        harbourlight_shell::blocker::attach_and_navigate(webview, lists, config.url.clone());
        #[cfg(target_os = "linux")]
        harbourlight_shell::blocker_linux::attach_and_navigate(webview, lists, config.url.clone());
        #[cfg(target_os = "windows")]
        harbourlight_shell::blocker_windows::attach_and_navigate(webview,
                                                                 lists,
                                                                 config.url.clone());
        #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
        {
            let _ = lists;
            webview.navigate(config.url.clone())?;
        }

        if source != BlocklistSource::LocalOverride
           && let Some(dir) = shared_dir
        {
            harbourlight_shell::updater::spawn_background_refresh(dir);
        }
        Ok(())
    })
    .run(tauri::generate_context!())?;
    Ok(())
}
