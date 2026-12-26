//! Harbourlight desktop launcher and web-app creator.

mod commands;
pub mod constants;
pub mod favicon;
pub mod issue_report;
mod lock;
pub mod outdated;
pub mod presets;
pub mod registry;
pub mod updates;

use tauri::menu::{Menu, MenuItem, Submenu};
use tauri::{Emitter, Manager};

fn install_menu(app: &mut tauri::App) -> tauri::Result<()> {
    let menu = Menu::default(app.handle())?;
    let report_item = MenuItem::with_id(app.handle(),
                                        issue_report::REPORT_ISSUE_MENU_ID,
                                        "Report Issue…",
                                        true,
                                        None::<&str>)?;

    let mut attached = false;
    for item in menu.items()? {
        if let Some(submenu) = item.as_submenu()
           && submenu.text()?.eq_ignore_ascii_case("help")
        {
            submenu.append(&report_item)?;
            attached = true;
            break;
        }
    }
    if !attached {
        let help = Submenu::with_items(app.handle(), "Help", true, &[&report_item])?;
        menu.append(&help)?;
    }
    app.set_menu(menu)?;
    Ok(())
}

/// Launch the Harbourlight desktop application window.
pub fn run() {
    tauri::Builder::default().setup(|app| {
                                 install_menu(app)?;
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
                             .on_menu_event(|app, event| {
                                 if event.id() == issue_report::REPORT_ISSUE_MENU_ID
                                    && let Some(window) = app.get_webview_window("main")
                                 {
                                     let _ = window.emit("open-report-issue", ());
                                 }
                             })
                             .manage(lock::RegistryLock::default())
                             .invoke_handler(tauri::generate_handler![commands::default_output_dir,
                                                                      commands::get_theme,
                                                                      commands::set_theme,
                                                                      commands::get_update_preferences,
                                                                      commands::set_update_preferences,
                                                                      commands::list_presets,
                                                                      commands::check_for_updates,
                                                                      commands::open_release_url,
                                                                      commands::get_issue_report_context,
                                                                      commands::submit_issue_report,
                                                                      commands::open_issue_url,
                                                                      commands::list_apps,
                                                                      commands::create_app,
                                                                      commands::update_app,
                                                                      commands::recreate_app,
                                                                      commands::launch_app,
                                                                      commands::delete_app,
                                                                      commands::rebuild_outdated_apps,])
                             .run(tauri::generate_context!())
                             .expect("error while running Harbourlight");
}
