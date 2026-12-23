//! Compile (or reuse cached) `WebKitUserContentFilterStore` filters on Linux
//! (WebKitGTK 2.24+) before navigating to the target app URL.
//!
//! Uses `webkit2gtk-sys` directly because `webkit2gtk` 3.1.0 does not expose a
//! high-level wrapper for `WebKitUserContentFilterStore`.

use std::cell::Cell;
use std::ffi::{CStr, CString, c_void};
use std::ptr;
use std::rc::Rc;
use std::time::Instant;

use glib::translate::ToGlibPtr;
use harbourlight_blocker::{FilterList, compile_content_blocking, rule_list_identifier};
use tauri::{Manager, Url, WebviewWindow};
use webkit2gtk::{UserContentManager, WebViewExt};
use webkit2gtk_sys::{
    WebKitUserContentFilterStore, webkit_user_content_filter_store_load,
    webkit_user_content_filter_store_load_finish, webkit_user_content_filter_store_new,
    webkit_user_content_filter_store_save, webkit_user_content_filter_store_save_finish,
    webkit_user_content_filter_unref, webkit_user_content_manager_add_filter,
};

/// Subdirectory under the OS cache directory storing compiled WebKitGTK
/// filters.
const FILTER_STORE_DIR: &str = "Harbourlight/content-filters";

struct LoadCtx {
    store:      *mut WebKitUserContentFilterStore,
    manager:    UserContentManager,
    id:         String,
    id_c:       CString,
    name:       String,
    rules:      Vec<String>,
    start:      Instant,
    remaining:  Rc<Cell<usize>>,
    nav_window: WebviewWindow,
    nav_url:    Url,
}

struct SaveCtx {
    store:      *mut WebKitUserContentFilterStore,
    manager:    UserContentManager,
    id:         String,
    name:       String,
    rule_count: usize,
    convert_ms: f64,
    start:      Instant,
    remaining:  Rc<Cell<usize>>,
    nav_window: WebviewWindow,
    nav_url:    Url,
}

fn finish_one(remaining: &Rc<Cell<usize>>, nav_window: &WebviewWindow, target_url: &Url) {
    let left = remaining.get().saturating_sub(1);
    remaining.set(left);
    if left == 0
       && let Err(err) = nav_window.navigate(target_url.clone())
    {
        eprintln!("harbourlight-blocker: navigation failed: {err}");
    }
}

unsafe fn error_message(err: *mut glib_sys::GError) -> String {
    if err.is_null() {
        return "unknown error".to_owned();
    }
    let msg = unsafe { (*err).message };
    let text = if msg.is_null() {
        "unknown error".to_owned()
    }
    else {
        unsafe { CStr::from_ptr(msg) }.to_string_lossy()
                                      .into_owned()
    };
    unsafe { glib_sys::g_error_free(err) };
    text
}

unsafe extern "C" fn on_save_done(source_object: *mut gobject_sys::GObject,
                                  result: *mut gio_sys::GAsyncResult,
                                  user_data: glib_sys::gpointer) {
    let ctx = unsafe { Box::from_raw(user_data.cast::<SaveCtx>()) };
    let mut err: *mut glib_sys::GError = ptr::null_mut();
    let filter = unsafe {
        webkit_user_content_filter_store_save_finish(
            source_object.cast::<WebKitUserContentFilterStore>(),
            result,
            &mut err,
        )
    };
    let total_ms = ctx.start.elapsed().as_secs_f64() * 1000.0;
    if !filter.is_null() {
        let manager_ptr: *mut webkit2gtk_sys::WebKitUserContentManager =
            ctx.manager.to_glib_none().0;
        unsafe {
            webkit_user_content_manager_add_filter(manager_ptr, filter);
            webkit_user_content_filter_unref(filter);
        }
        eprintln!("harbourlight-blocker: compiled {} ({}, {} rules, convert {:.1} ms, total {:.1} ms)",
                  ctx.name, ctx.id, ctx.rule_count, ctx.convert_ms, total_ms);
    }
    else {
        let msg = unsafe { error_message(err) };
        eprintln!("harbourlight-blocker: WebKitGTK compile failed for {}: {msg}",
                  ctx.name);
    }
    unsafe { gobject_sys::g_object_unref(ctx.store.cast()) };
    finish_one(&ctx.remaining, &ctx.nav_window, &ctx.nav_url);
}

unsafe extern "C" fn on_load_done(source_object: *mut gobject_sys::GObject,
                                  result: *mut gio_sys::GAsyncResult,
                                  user_data: glib_sys::gpointer) {
    let ctx = unsafe { Box::from_raw(user_data.cast::<LoadCtx>()) };
    let mut err: *mut glib_sys::GError = ptr::null_mut();
    let filter = unsafe {
        webkit_user_content_filter_store_load_finish(
            source_object.cast::<WebKitUserContentFilterStore>(),
            result,
            &mut err,
        )
    };
    if !filter.is_null() {
        let manager_ptr: *mut webkit2gtk_sys::WebKitUserContentManager =
            ctx.manager.to_glib_none().0;
        unsafe {
            webkit_user_content_manager_add_filter(manager_ptr, filter);
            webkit_user_content_filter_unref(filter);
            gobject_sys::g_object_unref(ctx.store.cast());
        }
        let elapsed_ms = ctx.start.elapsed().as_secs_f64() * 1000.0;
        eprintln!("harbourlight-blocker: cached {} ({}, lookup {elapsed_ms:.1} ms)",
                  ctx.name, ctx.id);
        finish_one(&ctx.remaining, &ctx.nav_window, &ctx.nav_url);
        return;
    }
    if !err.is_null() {
        unsafe { glib_sys::g_error_free(err) };
    }

    let convert_start = Instant::now();
    let compiled = match compile_content_blocking(&ctx.rules) {
        Ok(c) => c,
        Err(err) => {
            eprintln!("harbourlight-blocker: rule conversion failed for {}: {err}",
                      ctx.name);
            unsafe { gobject_sys::g_object_unref(ctx.store.cast()) };
            finish_one(&ctx.remaining, &ctx.nav_window, &ctx.nav_url);
            return;
        }
    };
    let convert_ms = convert_start.elapsed().as_secs_f64() * 1000.0;
    let json_bytes = compiled.json.into_bytes();
    let gbytes = unsafe { glib_sys::g_bytes_new(json_bytes.as_ptr().cast(), json_bytes.len()) };
    let id_c = ctx.id_c.clone();
    let store = ctx.store;
    let save_ctx = Box::into_raw(Box::new(SaveCtx { store,
                                                    manager: ctx.manager,
                                                    id: ctx.id,
                                                    name: ctx.name,
                                                    rule_count: compiled.rule_count,
                                                    convert_ms,
                                                    start: ctx.start,
                                                    remaining: ctx.remaining,
                                                    nav_window: ctx.nav_window,
                                                    nav_url: ctx.nav_url }));
    unsafe {
        webkit_user_content_filter_store_save(store,
                                              id_c.as_ptr(),
                                              gbytes,
                                              ptr::null_mut(),
                                              Some(on_save_done),
                                              save_ctx.cast::<c_void>());
        glib_sys::g_bytes_unref(gbytes);
    }
}

/// Look up each `FilterList` in `WebKitUserContentFilterStore` by its
/// content-hash identifier, compiling only on a cache miss, attach every
/// resulting filter to `window`, and navigate to `target_url` once all lists
/// settle.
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
    let Some(store_path_str) = store_path.to_str()
    else {
        eprintln!("harbourlight-blocker: cache dir is not valid UTF-8");
        let _ = window.navigate(target_url);
        return;
    };
    let Ok(store_path_c) = CString::new(store_path_str)
    else {
        eprintln!("harbourlight-blocker: cache dir contains NUL byte");
        let _ = window.navigate(target_url);
        return;
    };

    let window_for_cb = window.clone();
    if let Err(err) = window.with_webview(move |platform_webview| {
        let wv = platform_webview.inner();
        let Some(manager) = wv.user_content_manager() else {
            eprintln!("harbourlight-blocker: WebView has no UserContentManager");
            let _ = window_for_cb.navigate(target_url);
            return;
        };

        let store = unsafe { webkit_user_content_filter_store_new(store_path_c.as_ptr()) };
        if store.is_null() {
            eprintln!("harbourlight-blocker: webkit_user_content_filter_store_new returned null");
            let _ = window_for_cb.navigate(target_url);
            return;
        }

        let remaining = Rc::new(Cell::new(lists.len()));
        for list in lists {
            let id = rule_list_identifier(&list);
            let Ok(id_c) = CString::new(id.as_str()) else {
                finish_one(&remaining, &window_for_cb, &target_url);
                continue;
            };
            unsafe { gobject_sys::g_object_ref(store.cast()) };
            let ctx = Box::into_raw(Box::new(LoadCtx {
                store,
                manager: manager.clone(),
                id,
                id_c,
                name: list.name,
                rules: list.rules,
                start: Instant::now(),
                remaining: Rc::clone(&remaining),
                nav_window: window_for_cb.clone(),
                nav_url: target_url.clone(),
            }));
            let id_ptr = unsafe { (*ctx).id_c.as_ptr() };
            unsafe {
                webkit_user_content_filter_store_load(
                    store,
                    id_ptr,
                    ptr::null_mut(),
                    Some(on_load_done),
                    ctx.cast::<c_void>(),
                );
            }
        }
        unsafe { gobject_sys::g_object_unref(store.cast()) };
    }) {
        eprintln!("harbourlight-blocker: with_webview failed: {err}");
    }
}
