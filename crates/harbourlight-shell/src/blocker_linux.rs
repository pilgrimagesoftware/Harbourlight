//! Compile (or reuse cached) `WebKitUserContentFilterStore` filters on Linux
//! (WebKitGTK 2.24+) before navigating to the target app URL.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use harbourlight_blocker::{FilterList, compile_content_blocking, rule_list_identifier};
use tauri::{Manager, Url, WebviewWindow};
use webkit2gtk::{UserContentFilterStore, UserContentManagerExt, WebViewExt};

/// Subdirectory under the OS cache directory storing compiled WebKitGTK filters.
const FILTER_STORE_DIR: &str = "Harbourlight/content-filters";

/// Decrement the pending filter counter and navigate once every list has
/// either loaded from cache, compiled, or failed.
fn finish_one(remaining: &Rc<Cell<usize>>, nav_window: &WebviewWindow, target_url: &Url) {
    let left = remaining.get().saturating_sub(1);
    remaining.set(left);
    if left == 0
        && let Err(err) = nav_window.navigate(target_url.clone())
    {
        eprintln!("harbourlight-blocker: navigation failed: {err}");
    }
}

/// Look up each `FilterList` in `UserContentFilterStore` by its content-hash
/// identifier, compiling only on a cache miss, attach every resulting filter to
/// `window`, and navigate to `target_url` once all lists settle.
pub fn attach_and_navigate(window: WebviewWindow, lists: Vec<FilterList>, target_url: Url) {
    if lists.is_empty() {
        let _ = window.navigate(target_url);
        return;
    }

    let store_path = match window.path().cache_dir() {
        Ok(dir) => dir.join(FILTER_STORE_DIR),
        Err(err) => {
            eprintln!("harbourlight-blocker: cannot resolve cache dir: {err}");
            let _ = window.navigate(target_url);
            return;
        }
    };
    let Some(store_path_str) = store_path.to_str() else {
        eprintln!("harbourlight-blocker: cache dir is not valid UTF-8");
        let _ = window.navigate(target_url);
        return;
    };
    let store = UserContentFilterStore::new(store_path_str);

    let window_for_cb = window.clone();
    if let Err(err) = window.with_webview(move |platform_webview| {
        let wv = platform_webview.inner();
        let Some(manager) = wv.user_content_manager() else {
            eprintln!("harbourlight-blocker: WebView has no UserContentManager");
            let _ = window_for_cb.navigate(target_url);
            return;
        };

        let remaining = Rc::new(Cell::new(lists.len()));
        for list in lists {
            let start = Instant::now();
            let id = rule_list_identifier(&list);
            let list_name = list.name;
            let rules = list.rules;
            let manager_cb = manager.clone();
            let store_for_miss = store.clone();
            let remaining_cb = Rc::clone(&remaining);
            let nav_window = window_for_cb.clone();
            let nav_url = target_url.clone();
            let id_for_cb = id.clone();

            store.load(&id, gio::Cancellable::NONE, move |load_result| {
                if let Ok(filter) = load_result {
                    manager_cb.add_filter(&filter);
                    let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
                    eprintln!(
                        "harbourlight-blocker: cached {list_name} ({id_for_cb}, lookup {elapsed_ms:.1} ms)"
                    );
                    finish_one(&remaining_cb, &nav_window, &nav_url);
                    return;
                }

                let convert_start = Instant::now();
                let compiled = match compile_content_blocking(&rules) {
                    Ok(c) => c,
                    Err(err) => {
                        eprintln!(
                            "harbourlight-blocker: rule conversion failed for {list_name}: {err}"
                        );
                        finish_one(&remaining_cb, &nav_window, &nav_url);
                        return;
                    }
                };
                let convert_ms = convert_start.elapsed().as_secs_f64() * 1000.0;
                let rule_count = compiled.rule_count;
                let bytes = glib::Bytes::from_owned(compiled.json.into_bytes());
                let manager_save = manager_cb.clone();
                let remaining_save = Rc::clone(&remaining_cb);
                let nav_window_save = nav_window.clone();
                let nav_url_save = nav_url.clone();
                let name_save = list_name.clone();
                let id_save = id_for_cb.clone();

                store_for_miss.save(&id_for_cb, &bytes, gio::Cancellable::NONE, move |save_res| {
                    let total_ms = start.elapsed().as_secs_f64() * 1000.0;
                    match save_res {
                        Ok(filter) => {
                            manager_save.add_filter(&filter);
                            eprintln!(
                                "harbourlight-blocker: compiled {name_save} ({id_save}, {rule_count} rules, convert {convert_ms:.1} ms, total {total_ms:.1} ms)"
                            );
                        }
                        Err(err) => {
                            eprintln!(
                                "harbourlight-blocker: WebKitGTK compile failed for {name_save}: {err}"
                            );
                        }
                    }
                    finish_one(&remaining_save, &nav_window_save, &nav_url_save);
                });
            });
        }
    }) {
        eprintln!("harbourlight-blocker: with_webview failed: {err}");
    }
}
