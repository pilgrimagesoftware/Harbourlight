//! Harbourlight desktop launcher and web-app creator.

mod commands;
pub mod constants;
pub mod favicon;
pub mod presets;
pub mod registry;
pub mod updates;

use tauri::Manager;

/// Launch the Harbourlight desktop application window.
pub fn run() {
    tauri::Builder::default().setup(|app| {
                                 if let Ok(data_dir) = app.path().data_dir()
                                    && let Ok(settings) =
                                        registry::load_settings(&registry::settings_path(&data_dir))
                                    && let Some(window) = app.get_webview_window("main")
                                 {
                                     let _ =
                                         window.set_theme(commands::to_tauri_theme(settings.theme));
                                 }
                                 Ok(())
                             })
                             .invoke_handler(tauri::generate_handler![commands::default_output_dir,
                                                                      commands::get_theme,
                                                                      commands::set_theme,
                                                                      commands::get_update_preferences,
                                                                      commands::set_update_preferences,
                                                                      commands::list_presets,
                                                                      commands::check_for_updates,
                                                                      commands::open_release_url,
                                                                      commands::list_apps,
                                                                      commands::create_app,
                                                                      commands::update_app,
                                                                      commands::launch_app,
                                                                      commands::delete_app,])
                             .run(tauri::generate_context!())
                             .expect("error while running Harbourlight");
}
