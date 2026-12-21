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
            // On macOS, start on `about:blank` so the content rule list is
            // compiled and attached before the first request leaves the webview.
            let initial_url = if cfg!(target_os = "macos") {
                WebviewUrl::External("about:blank".parse()?)
            } else {
                WebviewUrl::External(config.url.clone())
            };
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
            #[cfg(not(target_os = "macos"))]
            let _ = (webview, lists);
            Ok(())
        })
        .run(tauri::generate_context!())?;
    Ok(())
}
