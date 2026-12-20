//! Compile and attach `WKContentRuleList` rules to a macOS `WKWebView`
//! before navigating to the target app URL.

use std::time::Instant;

use block2::RcBlock;
use harbourlight_blocker::{CompiledRules, compile_content_blocking};
use objc2::MainThreadMarker;
use objc2_foundation::{NSError, NSString};
use objc2_web_kit::{WKContentRuleList, WKContentRuleListStore, WKWebView};
use tauri::{Url, WebviewWindow};

/// Identifier under which WebKit caches the compiled rule list.
const RULE_LIST_ID: &str = "app.harbourlight.content-blocker";

/// Compile `rules` with `adblock` + WebKit's `WKContentRuleListStore`, attach
/// the resulting rule list to `window`, and navigate to `target_url` once
/// compilation completes (or fails, so the window is never stuck blank).
pub fn attach_and_navigate(window: WebviewWindow, rules: Vec<String>, target_url: Url) {
    let start = Instant::now();
    let compiled: CompiledRules = match compile_content_blocking(&rules) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("harbourlight-blocker: rule conversion failed: {err}");
            let _ = window.navigate(target_url);
            return;
        }
    };
    let convert_ms = start.elapsed().as_secs_f64() * 1000.0;
    let json_text = compiled.json;
    let rule_count = compiled.rule_count;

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

        let identifier = NSString::from_str(RULE_LIST_ID);
        let encoded = NSString::from_str(&json_text);
        let nav_window = window_for_cb.clone();
        let block = RcBlock::new(
            move |rule_list: *mut WKContentRuleList, error: *mut NSError| {
                let total_ms = start.elapsed().as_secs_f64() * 1000.0;
                if !rule_list.is_null() {
                    // SAFETY: WebKit passes a valid `WKContentRuleList*` when non-null.
                    let list = unsafe { &*rule_list };
                    unsafe { user_content_controller.addContentRuleList(list) };
                    eprintln!(
                        "harbourlight-blocker: active ({rule_count} rules, convert {convert_ms:.1} ms, total compile {total_ms:.1} ms)"
                    );
                } else if !error.is_null() {
                    let err_msg = unsafe { (*error).localizedDescription().to_string() };
                    eprintln!("harbourlight-blocker: WebKit compile failed: {err_msg}");
                }
                if let Err(err) = nav_window.navigate(target_url.clone()) {
                    eprintln!("harbourlight-blocker: navigation failed: {err}");
                }
            },
        );
        unsafe {
            store.compileContentRuleListForIdentifier_encodedContentRuleList_completionHandler(
                Some(&identifier),
                Some(&encoded),
                Some(&block),
            );
        }
    }) {
        eprintln!("harbourlight-blocker: with_webview failed: {err}");
    }
}
