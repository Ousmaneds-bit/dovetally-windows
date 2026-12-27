//! Files the app makes (receipts, invoices, reports, backups). They go to the
//! person's Downloads folder, then a PDF or Excel file opens in the app Windows
//! uses for it, where it can be printed; any other file is shown in its folder.
//! Left to itself, the web view only shows a small browser bubble.

use std::path::{Path, PathBuf};

use tauri::{webview::DownloadEvent, AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

/// Whether the app itself made the file (blob:, data:), not another site.
fn made_by_app(url: &str) -> bool {
    url.starts_with("blob:https://dovetally.com/") || url.starts_with("data:")
}

/// Whether a file of the app's own opens by itself once saved.
fn opens(path: &Path) -> bool {
    let kind = path.extension().and_then(|e| e.to_str()).unwrap_or_default().to_ascii_lowercase();
    matches!(kind.as_str(), "pdf" | "xlsx")
}

/// A name not taken yet in `folder`: receipt-12.pdf, then receipt-12 (1).pdf...
fn free_name(folder: &Path, name: &Path) -> PathBuf {
    let first = folder.join(name);
    let stem = name.file_stem().and_then(|s| s.to_str()).unwrap_or("dovetally");
    let dot = name.extension().and_then(|s| s.to_str()).map(|e| format!(".{e}")).unwrap_or_default();
    std::iter::once(first)
        .chain((1..).map(|n: u32| folder.join(format!("{stem} ({n}){dot}"))))
        .find(|p| !p.exists())
        .expect("an endless list has a free name")
}

/// Brings the window showing `file` in front of this one. Windows lets an app
/// that was already running only blink in the taskbar, so the receipt would
/// open unseen. PDF apps and Excel put the file's name in the window title.
#[cfg(windows)]
fn show_in_front(file: &Path) {
    use windows_sys::core::BOOL;
    use windows_sys::Win32::Foundation::{HWND, LPARAM};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetForegroundWindow, GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindowVisible, SetForegroundWindow, ShowWindow,
        SW_RESTORE,
    };

    struct Search {
        name: String,
        found: HWND,
    }

    fn ours(window: HWND) -> bool {
        let mut process = 0;
        unsafe { GetWindowThreadProcessId(window, &mut process) };
        process == std::process::id()
    }

    unsafe extern "system" fn look(window: HWND, search: LPARAM) -> BOOL {
        let search = &mut *(search as *mut Search);
        let mut title = [0u16; 400];
        let length = GetWindowTextW(window, title.as_mut_ptr(), title.len() as i32);
        let title = String::from_utf16_lossy(&title[..length.max(0) as usize]);
        if IsWindowVisible(window) == 0 || ours(window) || !title.contains(&search.name) {
            return 1; // keep looking
        }
        search.found = window;
        0
    }

    let Some(name) = file.file_stem().and_then(|s| s.to_str()) else { return };
    let mut search = Search { name: name.to_owned(), found: std::ptr::null_mut() };
    // Ten seconds for the other app to start. Stops as soon as Dovetally is
    // not the window in front: the file is showing, or the person moved on.
    for _ in 0..40 {
        std::thread::sleep(std::time::Duration::from_millis(250));
        unsafe {
            if !ours(GetForegroundWindow()) {
                return;
            }
            EnumWindows(Some(look), &mut search as *mut Search as LPARAM);
            if !search.found.is_null() {
                if IsIconic(search.found) != 0 {
                    ShowWindow(search.found, SW_RESTORE);
                }
                SetForegroundWindow(search.found);
                return;
            }
        }
    }
}

/// Handles a download; true lets it go on.
pub fn on_download(app: &AppHandle, event: DownloadEvent<'_>) -> bool {
    match event {
        DownloadEvent::Requested { destination, .. } => {
            // Windows says where Downloads is: it may be moved, or on OneDrive.
            // The name WebView2 gives is already free in its own folder.
            let name = destination.file_name().map(PathBuf::from);
            if let (Ok(folder), Some(name)) = (app.path().download_dir(), name) {
                *destination = free_name(&folder, &name);
            }
        }
        DownloadEvent::Finished { url, path: Some(path), success: true } if made_by_app(url.as_str()) => {
            let app = app.clone();
            // Not on the window's thread: starting another app can take a second.
            std::thread::spawn(move || {
                if !opens(&path) || app.opener().open_path(path.to_string_lossy(), None::<&str>).is_err() {
                    let _ = app.opener().reveal_item_in_dir(&path);
                    return;
                }
                #[cfg(windows)]
                show_in_front(&path);
            });
        }
        _ => {}
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_apps_own_files_open() {
        assert!(made_by_app("blob:https://dovetally.com/1234"));
        assert!(!made_by_app("blob:https://dovetally.com.evil.example/1234"));
        assert!(!made_by_app("https://checkout.freemius.com/invoice.pdf"));
    }

    #[test]
    fn pdf_and_excel_open_the_rest_is_shown_in_its_folder() {
        assert!(opens(Path::new("receipt-12.pdf")) && opens(Path::new("Report.XLSX")));
        assert!(!opens(Path::new("dovetally-backup.json")) && !opens(Path::new("setup.exe")) && !opens(Path::new("pdf")));
    }

    #[test]
    fn a_second_copy_never_replaces_the_first() {
        let folder = std::env::temp_dir().join(format!("dovetally-files-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let name = Path::new("receipt-12.pdf");
        assert_eq!(free_name(&folder, name), folder.join("receipt-12.pdf"));
        std::fs::write(folder.join("receipt-12.pdf"), b"1").unwrap();
        assert_eq!(free_name(&folder, name), folder.join("receipt-12 (1).pdf"));
        std::fs::remove_dir_all(&folder).unwrap();
    }
}
