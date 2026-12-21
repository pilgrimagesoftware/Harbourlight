use std::error::Error;

use harbourlight_shell::{data_directory, load_blocklists, load_config};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

fn main() -> Result<(), Box<dyn Error>> {
    let exe = std::env::current_exe()?;
    let exe_dir = exe.parent().ok_or("executable has no parent directory")?;
    let config = load_config(exe_dir)?;
    let lists = load_blocklists(exe_dir);

    tauri::Builder::default()
        .setup(move |app| {
            // Start on `about:blank` so the content blocker is attached before
            // the first request leaves the webview.
            let initial_url = WebviewUrl::External("about:blank".parse()?);
            let mut window = WebviewWindowBuilder::new(app, "main", initial_url)
                .title(&config.name)
                .profile_identifier(config.profile_bytes());
            if cfg!(any(windows, target_os = "linux")) {
                let base = app.path().data_dir()?;
                window = window.data_directory(data_directory(&base, &config.profile_id));
            }
            let webview = window.build()?;
            #[cfg(target_os = "macos")]
            harbourlight_shell::blocker::attach_and_navigate(webview, lists, config.url.clone());
            #[cfg(target_os = "linux")]
            harbourlight_shell::blocker_linux::attach_and_navigate(
                webview,
                lists,
                config.url.clone(),
            );
            #[cfg(target_os = "windows")]
            harbourlight_shell::blocker_windows::attach_and_navigate(
                webview,
                lists,
                config.url.clone(),
            );
            #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
            {
                let _ = lists;
                webview.navigate(config.url.clone())?;
            }
            Ok(())
        })
        .run(tauri::generate_context!())?;
    Ok(())
}
