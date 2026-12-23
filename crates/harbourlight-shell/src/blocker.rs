//! Compile (or reuse cached) `WKContentRuleList` entries on macOS `WKWebView`
//! before navigating to the target app URL.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

use block2::RcBlock;
use harbourlight_blocker::{
    CompiledRules, FilterList, compile_content_blocking, rule_list_identifier, stale_identifiers,
};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_foundation::{NSArray, NSError, NSString};
use objc2_web_kit::{WKContentRuleList, WKContentRuleListStore, WKWebView};
use tauri::{Url, WebviewWindow};

/// Decrement the pending rule-list counter and navigate once every list has
/// either loaded from cache, compiled, or failed.
fn finish_one(remaining: &Rc<Cell<usize>>, nav_window: &WebviewWindow, target_url: &Url,
              store: &Retained<WKContentRuleListStore>, active_ids: &Rc<Vec<String>>) {
    let left = remaining.get().saturating_sub(1);
    remaining.set(left);
    if left == 0 {
        if let Err(err) = nav_window.navigate(target_url.clone()) {
            eprintln!("harbourlight-blocker: navigation failed: {err}");
        }
        prune_stale(store, Rc::clone(active_ids));
    }
}

/// Remove stale `app.harbourlight.blocker.*` entries from WebKit's per-app
/// content rule list store without delaying initial navigation.
fn prune_stale(store: &Retained<WKContentRuleListStore>, active_ids: Rc<Vec<String>>) {
    let store_remove = store.clone();
    let list_block = RcBlock::new(move |ids: *mut NSArray<NSString>| {
        if ids.is_null() {
            return;
        }
        // SAFETY: WebKit passes a valid `NSArray<NSString>*` when non-null.
        let existing: Vec<String> = unsafe { &*ids }.iter()
                                                    .map(|item| item.to_string())
                                                    .collect();
        let stale = stale_identifiers(&existing, &active_ids);
        if stale.is_empty() {
            return;
        }
        for stale_id in stale {
            let id_ns = NSString::from_str(&stale_id);
            let id_log = stale_id.clone();
            let remove_block = RcBlock::new(move |error: *mut NSError| {
                if error.is_null() {
                    eprintln!("harbourlight-blocker: pruned stale cache entry {id_log}");
                }
                else {
                    let msg = unsafe { (*error).localizedDescription().to_string() };
                    eprintln!("harbourlight-blocker: failed to prune {id_log}: {msg}");
                }
            });
            unsafe {
                store_remove.removeContentRuleListForIdentifier_completionHandler(
                    Some(&id_ns),
                    Some(&remove_block),
                );
            }
        }
    });
    unsafe {
        store.getAvailableContentRuleListIdentifiers(Some(&list_block));
    }
}

/// Look up each `FilterList` in `WKContentRuleListStore` by its content-hash
/// identifier, compiling only on a cache miss, attach every resulting rule list
/// to `window`, and navigate to `target_url` once all lists settle.
pub fn attach_and_navigate(window: WebviewWindow, lists: Vec<FilterList>, target_url: Url) {
    if lists.is_empty() {
        let _ = window.navigate(target_url);
        return;
    }

    let window_for_cb = window.clone();
    if let Err(err) = window.with_webview(move |platform_webview| {
        let Some(mtm) = MainThreadMarker::new() else {
            eprintln!("harbourlight-blocker: not on main thread; skipping content blocker");
            let _ = window_for_cb.navigate(target_url);
            return;
        };
        // SAFETY: `with_webview` runs on the main thread and returns a live `WKWebView*`.
        let wv: &WKWebView = unsafe { &*(platform_webview.inner().cast::<WKWebView>()) };
        let user_content_controller = unsafe { wv.configuration().userContentController() };
        let Some(store) = (unsafe { WKContentRuleListStore::defaultStore(mtm) }) else {
            eprintln!("harbourlight-blocker: WKContentRuleListStore::defaultStore returned nil");
            let _ = window_for_cb.navigate(target_url);
            return;
        };

        let active_ids = Rc::new(
            lists
                .iter()
                .map(rule_list_identifier)
                .collect::<Vec<String>>(),
        );
        let remaining = Rc::new(Cell::new(lists.len()));
        for (list, id) in lists.into_iter().zip(active_ids.iter().cloned()) {
            let start = Instant::now();
            let identifier = NSString::from_str(&id);
            let list_name = list.name;
            let rules = list.rules;
            let controller = user_content_controller.clone();
            let store_for_miss = store.clone();
            let store_for_finish = store.clone();
            let active_for_finish = Rc::clone(&active_ids);
            let remaining_cb = Rc::clone(&remaining);
            let nav_window = window_for_cb.clone();
            let nav_url = target_url.clone();
            let id_for_log = id.clone();

            let lookup_block = RcBlock::new(
                move |rule_list: *mut WKContentRuleList, _error: *mut NSError| {
                    if !rule_list.is_null() {
                        // SAFETY: WebKit passes a valid `WKContentRuleList*` when non-null.
                        let cached = unsafe { &*rule_list };
                        unsafe { controller.addContentRuleList(cached) };
                        let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
                        eprintln!(
                            "harbourlight-blocker: cached {list_name} ({id_for_log}, lookup {elapsed_ms:.1} ms)"
                        );
                        finish_one(
                            &remaining_cb,
                            &nav_window,
                            &nav_url,
                            &store_for_finish,
                            &active_for_finish,
                        );
                        return;
                    }

                    // Cache miss: convert and compile this list now.
                    let convert_start = Instant::now();
                    let compiled: CompiledRules = match compile_content_blocking(&rules) {
                        Ok(c) => c,
                        Err(err) => {
                            eprintln!(
                                "harbourlight-blocker: rule conversion failed for {list_name}: {err}"
                            );
                            finish_one(
                                &remaining_cb,
                                &nav_window,
                                &nav_url,
                                &store_for_finish,
                                &active_for_finish,
                            );
                            return;
                        }
                    };
                    let convert_ms = convert_start.elapsed().as_secs_f64() * 1000.0;
                    let rule_count = compiled.rule_count;
                    let encoded = NSString::from_str(&compiled.json);
                    let id_ns = NSString::from_str(&id_for_log);
                    let controller_compile = controller.clone();
                    let store_compile = store_for_finish.clone();
                    let active_compile = Rc::clone(&active_for_finish);
                    let remaining_compile = Rc::clone(&remaining_cb);
                    let nav_window_compile = nav_window.clone();
                    let nav_url_compile = nav_url.clone();
                    let name_compile = list_name.clone();
                    let id_compile = id_for_log.clone();

                    let compile_block = RcBlock::new(
                        move |compiled_list: *mut WKContentRuleList, error: *mut NSError| {
                            let total_ms = start.elapsed().as_secs_f64() * 1000.0;
                            if !compiled_list.is_null() {
                                // SAFETY: WebKit passes a valid `WKContentRuleList*` when non-null.
                                let list_ref = unsafe { &*compiled_list };
                                unsafe { controller_compile.addContentRuleList(list_ref) };
                                eprintln!(
                                    "harbourlight-blocker: compiled {name_compile} ({id_compile}, {rule_count} rules, convert {convert_ms:.1} ms, total {total_ms:.1} ms)"
                                );
                            } else if !error.is_null() {
                                let err_msg =
                                    unsafe { (*error).localizedDescription().to_string() };
                                eprintln!(
                                    "harbourlight-blocker: WebKit compile failed for {name_compile}: {err_msg}"
                                );
                            }
                            finish_one(
                                &remaining_compile,
                                &nav_window_compile,
                                &nav_url_compile,
                                &store_compile,
                                &active_compile,
                            );
                        },
                    );
                    unsafe {
                        store_for_miss
                            .compileContentRuleListForIdentifier_encodedContentRuleList_completionHandler(
                                Some(&id_ns),
                                Some(&encoded),
                                Some(&compile_block),
                            );
                    }
                },
            );
            unsafe {
                store.lookUpContentRuleListForIdentifier_completionHandler(
                    Some(&identifier),
                    Some(&lookup_block),
                );
            }
        }
    }) {
        eprintln!("harbourlight-blocker: with_webview failed: {err}");
    }
}
