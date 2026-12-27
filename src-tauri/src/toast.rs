//! Windows notifications like other native apps': the app's name and logo once
//! (Windows adds them), the person's avatar beside the text, and a tap that
//! opens the right screen. The notification plugin can't show a picture and
//! signs with a name Windows doesn't know, so the packaged app sends its own.

/// Shows a notification. `picture` is the avatar, a PNG data: URL drawn by the
/// web app (src/lib/notificationAvatar.ts); `href` is the screen a tap opens.
/// Fails when it can't be shown; the web app then uses the plugin.
#[tauri::command]
pub fn show_toast(app: tauri::AppHandle, title: String, body: String, href: String, picture: Option<String>) -> Result<(), String> {
    #[cfg(windows)]
    return windows_toast::show(app, title, body, href, picture);
    #[cfg(not(windows))]
    {
        let _ = (app, title, body, href, picture);
        Err("Windows only".into())
    }
}

/// The PNG inside a data: URL; None for anything else, or too large for an avatar.
#[cfg_attr(not(windows), allow(dead_code))]
fn png(data_url: &str) -> Option<Vec<u8>> {
    let text = data_url.strip_prefix("data:image/png;base64,")?;
    if text.len() > 400_000 {
        return None;
    }
    let mut out = Vec::with_capacity(text.len() / 4 * 3);
    let (mut bits, mut held) = (0u32, 0u8);
    for c in text.trim_end_matches('=').bytes() {
        let six = match c {
            b'A'..=b'Z' => c - b'A',
            b'a'..=b'z' => c - b'a' + 26,
            b'0'..=b'9' => c - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => return None,
        };
        bits = bits << 6 | u32::from(six);
        held += 6;
        if held >= 8 {
            held -= 8;
            out.push((bits >> held) as u8);
        }
    }
    out.starts_with(b"\x89PNG").then_some(out)
}

/// Script that tells the page which screen a tapped notification is for
/// (DESKTOP_OPEN_EVENT in src/lib/desktop.ts).
#[cfg_attr(not(windows), allow(dead_code))]
fn open_script(href: &str) -> Option<String> {
    if !href.starts_with('/') || href.starts_with("//") {
        return None;
    }
    let detail = serde_json::to_string(href).ok()?;
    Some(format!("window.dispatchEvent(new CustomEvent('dovetally-open', {{ detail: {detail} }}))"))
}

#[cfg(windows)]
mod windows_toast {
    use tauri::Manager;
    use tauri_winrt_notification::{IconCrop, Toast};

    /// The installed package's app id; None in a build that isn't installed.
    fn app_id() -> Option<String> {
        use windows_sys::Win32::Storage::Packaging::Appx::GetCurrentApplicationUserModelId;
        let mut length = 256u32;
        let mut id = [0u16; 256];
        let status = unsafe { GetCurrentApplicationUserModelId(&mut length, id.as_mut_ptr()) };
        // The length counts the closing zero.
        (status == 0 && length > 1).then(|| String::from_utf16_lossy(&id[..length as usize - 1]))
    }

    pub fn show(app: tauri::AppHandle, title: String, body: String, href: String, picture: Option<String>) -> Result<(), String> {
        let id = app_id().ok_or("not an installed package")?;
        let mut toast = Toast::new(&id).title(&title).text1(&body).sound(None);
        if let Some(bytes) = picture.as_deref().and_then(super::png) {
            // Windows reads the picture from a file, outside this process: the
            // usual app folders are private views of an installed package, so
            // it goes in the package's own LocalState (family name = id before "!").
            let family = id.split('!').next().unwrap_or_default();
            let folder = app.path().local_data_dir().map_err(|e| e.to_string())?.join("Packages").join(family).join("LocalState");
            let file = folder.join("avatar.png");
            if std::fs::create_dir_all(&folder).and_then(|_| std::fs::write(&file, bytes)).is_ok() {
                toast = toast.icon(&file, IconCrop::Circular, "");
            }
        }
        toast
            .on_activated(move |_| {
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.unminimize();
                    let _ = window.set_focus();
                    if let Some(script) = super::open_script(&href) {
                        let _ = window.eval(script);
                    }
                }
                Ok(())
            })
            .show()
            .map_err(|e| format!("{e:?}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_png_becomes_the_picture() {
        assert_eq!(png("data:image/png;base64,iVBORw0KGgo=").unwrap(), b"\x89PNG\r\n\x1a\n");
        assert!(png("data:image/png;base64,AAAA").is_none());
        assert!(png("data:image/svg+xml;base64,iVBORw0KGgo=").is_none());
        assert!(png("https://example.com/a.png").is_none());
    }

    #[test]
    fn a_tap_only_opens_the_apps_own_screens() {
        assert!(open_script("/tasks").unwrap().contains("\"/tasks\""));
        assert!(open_script("/a\"); alert(1); (\"").unwrap().contains("\\\""));
        assert!(open_script("//evil.example").is_none());
        assert!(open_script("https://evil.example").is_none());
        assert!(open_script("").is_none());
    }
}
