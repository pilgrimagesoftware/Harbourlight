use std::error::Error;

use harbourlight_shell::{data_directory, load_config};
use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};

fn main() -> Result<(), Box<dyn Error>> {
    let exe = std::env::current_exe()?;
    let exe_dir = exe.parent().ok_or("executable has no parent directory")?;
    let config = load_config(exe_dir)?;

    tauri::Builder::default()
        .setup(move |app| {
            let url = WebviewUrl::External(config.url.clone());
            let mut window = WebviewWindowBuilder::new(app, "main", url)
                .title(&config.name)
                .profile_identifier(config.profile_bytes());
            if cfg!(any(windows, target_os = "linux")) {
                let base = app.path().data_dir()?;
                window = window.data_directory(data_directory(&base, &config.profile_id));
            }
            window.build()?;
            Ok(())
        })
        .run(tauri::generate_context!())?;
    Ok(())
}
