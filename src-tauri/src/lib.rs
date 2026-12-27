//! Dovetally for Windows: a window onto the web app at dovetally.com.
//!
//! The app itself is the same web app as the browser's (src/), so every web
//! release reaches Windows users without a Store update. This shell adds what
//! a browser tab can't: its own storage for the books (not Edge's or
//! Chrome's), a Start menu entry, one window, and dovetally:// links, which
//! bring Google sign-in back from the default browser (src/lib/desktop.ts).

use tauri::webview::{PermissionKind, PermissionResponse};
use tauri::{Manager, Url, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

/// The page the window opens.
const APP_URL: &str = "https://dovetally.com/app/";

/// Pages the window may show itself: the app, and the payment pages it
/// sends the user to (card checkout, crypto checkout). Anything else opens
/// in the default browser.
fn shown_in_window(url: &Url) -> bool {
    match url.scheme() {
        "https" => {}
        // Files the app saves (blob:, data:) and the empty first page.
        "blob" | "data" | "about" => return true,
        _ => return false,
    }
    let Some(host) = url.host_str() else { return false };
    let under = |domain: &str| host == domain || host.ends_with(&format!(".{domain}"));
    host == "dovetally.com" || under("freemius.com") || under("nowpayments.io")
}

/// Makes the window feel like a Windows app: no browser right-click menu or
/// browser shortcuts (see the file; tested by native_feel.test.mjs).
const NATIVE_FEEL: &str = include_str!("native_feel.js");

mod files;
mod toast;

pub fn run() {
    tauri::Builder::default()
        // First: a second launch (a dovetally:// link, or the Start menu
        // again) hands over to the open window instead of starting another.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        }))
        .plugin(tauri_plugin_deep_link::init())
        .plugin(tauri_plugin_opener::init())
        // Windows notifications for the web app. They show without a sound
        // of their own: the app plays the Dovetally chime (src/lib/sound.ts).
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![toast::show_toast])
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .setup(|app| {
            if tauri::webview_version().is_err() {
                missing_webview2();
                app.handle().exit(1);
                return Ok(());
            }
            // An installed MSIX registers dovetally:// from its manifest; a
            // development build registers it for the current user.
            #[cfg(debug_assertions)]
            {
                use tauri_plugin_deep_link::DeepLinkExt;
                let _ = app.deep_link().register_all();
            }
            let handle = app.handle().clone();
            let window = WebviewWindowBuilder::new(app, "main", WebviewUrl::External(APP_URL.parse()?))
                .title("Dovetally")
                .inner_size(1280.0, 800.0)
                .min_inner_size(360.0, 560.0)
                .initialization_script(NATIVE_FEEL)
                // No Ctrl+wheel or Ctrl+plus/minus page zoom (WebView2 IsZoomControlEnabled).
                .zoom_hotkeys_enabled(false)
                // Receipts, invoices, reports, backups: saved, then opened.
                .on_download(|webview, event| files::on_download(webview.app_handle(), event))
                // Several receipts in a row: the web view would hold the second
                // back and ask first. Every other permission stays as it was.
                .on_permission_request(|_, kind| match kind {
                    PermissionKind::AutomaticDownloads => PermissionResponse::Allow,
                    _ => PermissionResponse::Default,
                })
                .on_navigation(move |url| {
                    if shown_in_window(url) {
                        return true;
                    }
                    if matches!(url.scheme(), "https" | "http" | "mailto") {
                        let _ = handle.opener().open_url(url.as_str(), None::<&str>);
                    }
                    false
                })
                .build()?;
            #[cfg(windows)]
            {
                sharp_icon(&window);
                // Moved to a screen with another scale: other sizes fit there.
                let same = window.clone();
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::ScaleFactorChanged { .. } = event {
                        sharp_icon(&same);
                    }
                });
            }
            #[cfg(not(windows))]
            let _ = window;
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Dovetally");
}

/// Gives the window the icon drawn for its screen's scale. Tauri sets one
/// 32 px picture, which Windows shrinks for the title bar: blurry. The .ico
/// in the program holds every size (packaging/icons/make.py).
#[cfg(windows)]
fn sharp_icon(window: &tauri::WebviewWindow) {
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        LoadImageW, SendMessageW, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_DEFAULTCOLOR, SM_CXICON, SM_CXSMICON, WM_SETICON,
    };
    /// The number tauri-build gives the program's icon.
    const APP_ICON: usize = 32512;

    let Ok(hwnd) = window.hwnd() else { return };
    let hwnd = hwnd.0 as _;
    unsafe {
        let dpi = GetDpiForWindow(hwnd);
        for (kind, metric) in [(ICON_SMALL, SM_CXSMICON), (ICON_BIG, SM_CXICON)] {
            let size = GetSystemMetricsForDpi(metric, dpi);
            let icon = LoadImageW(GetModuleHandleW(std::ptr::null()), APP_ICON as _, IMAGE_ICON, size, size, LR_DEFAULTCOLOR);
            // Not found: the window keeps the icon it has. The replaced icon is
            // not freed (Tauri owns the first): a few kB per change of screen.
            if !icon.is_null() {
                SendMessageW(hwnd, WM_SETICON, kind as _, icon as _);
            }
        }
    }
}

/// WebView2 comes with Windows 11 and reaches Windows 10 through Windows
/// Update. On the rare PC without it, say what to install instead of failing
/// silently.
fn missing_webview2() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONWARNING, MB_OK};
        let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
        let text = wide(
            "Dovetally needs Microsoft Edge WebView2, which is missing on this PC.\n\n\
             Install it from https://go.microsoft.com/fwlink/p/?LinkId=2124703 \
             (Microsoft's free installer), then open Dovetally again.",
        );
        let title = wide("Dovetally");
        unsafe {
            MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_OK | MB_ICONWARNING);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(url: &str) -> bool {
        shown_in_window(&url.parse().unwrap())
    }

    #[test]
    fn the_app_and_checkout_stay_in_the_window() {
        assert!(shown("https://dovetally.com/app/settings"));
        assert!(shown("https://checkout.freemius.com/plan/1"));
        assert!(shown("https://nowpayments.io/payment/?iid=1"));
        assert!(shown("blob:https://dovetally.com/1234"));
    }

    #[test]
    fn everything_else_goes_to_the_browser() {
        assert!(!shown("https://www.irs.gov/forms"));
        assert!(!shown("http://dovetally.com/app/"));
        assert!(!shown("https://dovetally.com.evil.example/app/"));
        assert!(!shown("https://notfreemius.com/"));
        assert!(!shown("mailto:support@dovetally.com"));
        assert!(!shown("https://accounts.google.com/o/oauth2/auth"));
    }
}
