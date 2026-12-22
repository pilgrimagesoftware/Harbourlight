//! Intercept and block network requests on Windows (WebView2) using
//! `adblock`'s matching engine inside `WebResourceRequested`.

use std::sync::Arc;
use std::time::Instant;

use harbourlight_blocker::{FilterEngine, FilterList};
use tauri::{Url, WebviewWindow};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET,
    COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST,
};
use webview2_com::{WebResourceRequestedEventHandler, take_pwstr};
use windows_core::{HSTRING, PWSTR, w};

/// Map WebView2's resource context enum to Adblock's request type string.
fn resource_type(ctx: COREWEBVIEW2_WEB_RESOURCE_CONTEXT) -> &'static str {
    match ctx {
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_DOCUMENT => "document",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_STYLESHEET => "stylesheet",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE => "image",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_MEDIA => "media",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT => "font",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT => "script",
        COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST => "xmlhttprequest",
        _ => "other",
    }
}

/// Build an `adblock` matching engine, register a `WebResourceRequested`
/// handler on the WebView2 instance, and navigate to `target_url`.
pub fn attach_and_navigate(window: WebviewWindow, lists: Vec<FilterList>, target_url: Url) {
    let start = Instant::now();
    let list_count = lists.len();
    let engine = Arc::new(FilterEngine::from_lists(&lists));
    let build_ms = start.elapsed().as_secs_f64() * 1000.0;
    let source_url = target_url.to_string();

    let window_for_cb = window.clone();
    if let Err(err) = window.with_webview(move |platform_webview| {
        let controller = platform_webview.controller();
        let env = platform_webview.environment();
        let webview = match unsafe { controller.CoreWebView2() } {
            Ok(wv) => wv,
            Err(err) => {
                eprintln!("harbourlight-blocker: CoreWebView2 failed: {err}");
                let _ = window_for_cb.navigate(target_url);
                return;
            }
        };

        if let Err(err) = unsafe {
            webview.AddWebResourceRequestedFilter(w!("*"), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL)
        } {
            eprintln!("harbourlight-blocker: AddWebResourceRequestedFilter failed: {err}");
            let _ = window_for_cb.navigate(target_url);
            return;
        }

        let engine_cb = Arc::clone(&engine);
        let source_cb = source_url.clone();
        let mut token: i64 = 0;
        let handler = WebResourceRequestedEventHandler::create(Box::new(move |_, args| {
            let Some(args) = args else {
                return Ok(());
            };
            let request = unsafe { args.Request() }?;
            let uri = {
                let mut raw = PWSTR::null();
                unsafe { request.Uri(&mut raw) }?;
                take_pwstr(raw)
            };
            // Never intercept wry/Tauri custom-protocol or non-HTTP(S) requests.
            if !(uri.starts_with("http://") || uri.starts_with("https://"))
                || uri.starts_with("http://tauri.localhost/")
                || uri.starts_with("https://tauri.localhost/")
            {
                return Ok(());
            }
            let method = {
                let mut raw = PWSTR::null();
                unsafe { request.Method(&mut raw) }?;
                take_pwstr(raw)
            };
            let mut ctx = COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL;
            let _ = unsafe { args.ResourceContext(&mut ctx) };

            if engine_cb.should_block(&uri, &source_cb, resource_type(ctx), &method) {
                let status = HSTRING::from("Blocked");
                let headers = HSTRING::from("");
                let response = unsafe { env.CreateWebResourceResponse(None, 403, &status, &headers) }?;
                unsafe { args.SetResponse(&response) }?;
            }
            Ok(())
        }));

        if let Err(err) = unsafe { webview.add_WebResourceRequested(&handler, &mut token) } {
            eprintln!("harbourlight-blocker: add_WebResourceRequested failed: {err}");
        } else {
            eprintln!(
                "harbourlight-blocker: WebView2 engine active ({list_count} lists, build {build_ms:.1} ms)"
            );
        }

        if let Err(err) = window_for_cb.navigate(target_url) {
            eprintln!("harbourlight-blocker: navigation failed: {err}");
        }
    }) {
        eprintln!("harbourlight-blocker: with_webview failed: {err}");
    }
}
