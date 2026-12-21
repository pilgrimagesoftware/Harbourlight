# Feasibility spike

Date: 2026-12-19. Source: three read-only research passes against Tauri docs, wry docs and source, and vendor docs. Items marked **unverified** were not confirmed from a primary source and need a prototype.

## Decisions

- Platforms: macOS, Linux, Windows.
- Stack: Tauri 2 (latest stable 2.13.1, wry 0.58.2). Pin to 2.x; 3.0 is alpha.
- Form: generator plus standalone app bundles made by copying a prebuilt runtime shell.
- Goals: isolated profiles per app, ad/tracker blocking, free and open source, low memory.

## 1. Per-app storage isolation

| API | macOS | Windows | Linux |
|---|---|---|---|
| `data_directory` | ignored | supported | supported |
| `profile_identifier([u8;16])` (2.13+) | macOS 14+ | WebView2 101+ | unsupported |
| `incognito` | non-persistent store | WebView2 101.0.1210.39+ | ephemeral, drops data dir |

- macOS isolation needs `profile_identifier` and macOS 14+. On macOS 13 and older only the default or an incognito store exists.
- Windows and Linux: a separate `data_directory` per app is the strongest boundary.
- `data_store_identifier` is deprecated since 2.13.0.
- The Tauri `identifier` is baked at build time and `app_data_dir` joins it. Every copy of the shell shares one data dir unless the generator sets `appDirectoriesOverride` or per-app `data_directory` and `profile_identifier`.
- Unverified: two processes on the same data directory; `WebviewWindowBuilder` exposing the same methods; wry-side method name for the identifier.

## 2. Ad and tracker blocking

wry and Tauri expose no request blocking. All three platforms need native code through Tauri `with_webview`.

| Platform | Mechanism | Blocks |
|---|---|---|
| macOS | `WKContentRuleList` from converted filter JSON | network and cosmetic |
| Linux | `WebKitUserContentFilterStore` (WebKitGTK 2.24+) | network, probably cosmetic |
| Windows | `WebResourceRequested` + `AddWebResourceRequestedFilter` | network only |

- `adblock` crate 0.13.10 (MPL-2.0) has a `content-blocking` feature for converting rules to Apple JSON, and an `Engine` for request matching (used on Windows).
- Cross-platform fallback: `with_initialization_script` injects CSS to hide ads. Requests still load.
- Prior art to read: `A5omics/privacy-browser` (Tauri v2 with adblock-rust).
- Unverified: JSON rule limits; `add_filter` call on Linux; whether Windows `controller()` reaches `ICoreWebView2`; wry custom-protocol use of `WebResourceRequested` colliding with a user filter; `adblock` method names (`new_with_filter_set` vs `from_filter_set`).

## 3. Generated bundles

- macOS: edit Info.plist, icon and config first, then ad-hoc sign last (`codesign --force --sign -`). Works locally. A bundle moved to another Mac is blocked by Gatekeeper unless Developer ID-signed and notarized. Re-signing a notarized shell ad-hoc drops the notarization (inference).
- Runtime config: `tauri::Context::config_mut()` exists. Whether window title and URL overrides take effect is unverified. Fallback: the shell builds its own window from a config file at startup and ships with no default window.
- Windows: copy exe plus shortcut. WebView2 ships with Windows 10 (since April 2018) and 11. SmartScreen behavior for unsigned exes is unverified.
- Linux: `.deb` declares `webkit2gtk-4.1`. AppImage needs WebKitGTK 4.1 on the host or bundled (unclear). Hand-written `.desktop` entries are unverified.

## Prototype plan

Each step has a pass or fail result.

1. Shell reads `harbourlight.json` at startup, creates its own window, and sets `profile_identifier` and `data_directory`.
   - **macOS 27.3: PASS (2026-12-20).** Two copied binaries with distinct `profile_id`s held separate cookies and `localStorage` across restarts against a local HTTP server (`alpha` vs `beta`, zero cross-leakage, empty stderr).
   - **Windows / Linux:** Pending verification on target OS.
2. macOS generator: copy `.app`, edit plist, icon and config, ad-hoc sign, launch.
   - **macOS 27.3: PASS (2026-12-20).** Built `Harbourlight Demo.app` with `AppIcon.icns`, custom `Info.plist` (`LSMinimumSystemVersion = 14.0`), and `Contents/Resources/harbourlight.json`; `codesign --force --deep --sign -` passed `codesign --verify --deep --strict`; launched via `open -n` with no Gatekeeper prompt and loaded config from `Contents/Resources/`.
3. Blocking on macOS: `adblock` content-blocking output compiled into a `WKContentRuleList`.
   - **macOS 27.3: PASS (2026-12-20).** `adblock` 0.13.10 (`FilterSet::new(true)` + `add_filter_list` + `into_content_blocking`) attached via `WKContentRuleListStore` before navigating off `about:blank`. Blocked `/blocked-ad.js` (never reached local server) and `https://stats.g.doubleclick.net/dc.js` while allowing `/allowed.js` (`200`). Recorded metrics: **8 rules, `adblock` convert 1.3 ms, total WebKit compile 31.9 ms**.
   - **EasyList / EasyPrivacy stress test (macOS 27.3, release build, 2026-12-20):**
     - EasyList (83,951 lines): **80,494 rules**, convert **57.4 ms**, total compile **2,404.9 ms**, wall **3.13 s** — PASS.
     - EasyPrivacy (57,907 lines): **57,001 rules**, convert **53.0 ms**, total compile **2,123.6 ms**, wall **2.64 s** — PASS.
     - EasyList + EasyPrivacy combined: **137,494 rules**, convert **109.8 ms**, total compile **4,699.3 ms**, wall **5.22 s**, post-compile host process **60 MB `phys_footprint`** (`566,240` KB RSS) — PASS.
     - Takeaways: combined lists sit only ~12.5k rules below Apple's 150k-rule-per-list ceiling, and recompiling on every launch adds ~4.7 s startup latency. Compile one `WKContentRuleList` per subscription list and cache via `lookUpContentRuleListForIdentifier:` keyed by a content hash.
4. Blocking on Windows: `Engine` check in `WebResourceRequested`. Pass: same ad host blocked. *(Pending Windows host.)*
5. Blocking on Linux: filter store attach. Pass: same ad host blocked. *(Pending Linux host.)*
6. Idle memory per app compared with a WebCatalog or Fluid app.
   - **macOS 27.3 debug baseline (host shell process only, 2026-12-20):** ~109 MB RSS (`111616` KB), **38 MB `phys_footprint`** (peak 39 MB). Excludes out-of-process WebKit helpers; release build and competitor comparison pending.

## Decisions made

- Minimum macOS version: 14. Full per-app isolation via `profile_identifier`; no fallback for 13 and older.

## Open decisions

- Distribution of shared bundles: Developer ID and notarization need a paid Apple account. Without it, bundles are generated and signed on the user's machine only.
