//! Harbourlight desktop launcher and web-app creator.

mod commands;
pub mod constants;
pub mod registry;

/// Launch the Harbourlight desktop application window.
pub fn run() {
    tauri::Builder::default().invoke_handler(tauri::generate_handler![commands::default_output_dir,
                                                                      commands::list_apps,
                                                                      commands::create_app,
                                                                      commands::launch_app,
                                                                      commands::delete_app,])
                             .run(tauri::generate_context!())
                             .expect("error while running Harbourlight");
}
