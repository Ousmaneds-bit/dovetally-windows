//! Files the app makes (receipts, invoices, reports, backups). They go to the
//! person's Downloads folder. A PDF then opens in a Dovetally window of its own,
//! with the web view's PDF viewer: print and save are in its toolbar. Another
//! PDF app would open behind Dovetally, as Windows only lets it blink in the
//! taskbar. An Excel file opens in Excel; anything else is shown in its folder.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use tauri::{webview::DownloadEvent, AppHandle, Manager, Url, WebviewUrl, WebviewWindowBuilder};
use tauri_plugin_opener::OpenerExt;

/// Whether the app itself made the file (blob:, data:), not another site.
fn made_by_app(url: &str) -> bool {
    url.starts_with("blob:https://dovetally.com/") || url.starts_with("data:")
}

/// How a file of the app's own is shown once saved.
#[derive(Debug, PartialEq)]
enum Shown {
    InDovetally,
    InItsApp,
    InItsFolder,
}

fn shown(path: &Path) -> Shown {
    let kind = path.extension().and_then(|e| e.to_str()).unwrap_or_default().to_ascii_lowercase();
    match kind.as_str() {
        "pdf" => Shown::InDovetally,
        "xlsx" => Shown::InItsApp,
        _ => Shown::InItsFolder,
    }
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

/// Opens a saved PDF in a window that belongs to the main one: in front of it,
/// and closed with it. It gets no access to the app or the computer: the
/// permissions (capabilities/default.json) are for the window "main" only.
fn open_pdf(app: &AppHandle, path: &Path) -> Option<()> {
    static COUNT: AtomicUsize = AtomicUsize::new(1);
    let label = format!("document-{}", COUNT.fetch_add(1, Ordering::Relaxed));
    let page = Url::from_file_path(path).ok()?;
    let builder = WebviewWindowBuilder::new(app, label, WebviewUrl::External(page))
        .title(path.file_name()?.to_string_lossy())
        .inner_size(820.0, 680.0)
        .min_inner_size(360.0, 400.0)
        .center();
    #[cfg(windows)]
    let builder = builder.owner(&app.get_webview_window("main")?).ok()?;
    let window = builder.build().ok()?;
    #[cfg(windows)]
    crate::sharp_icon(&window);
    let _ = window.set_focus();
    Some(())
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
            // Not on the window's thread: a window made there would hang.
            std::thread::spawn(move || {
                let shown = shown(&path);
                if shown == Shown::InDovetally && open_pdf(&app, &path).is_some() {
                    return;
                }
                if shown == Shown::InItsFolder || app.opener().open_path(path.to_string_lossy(), None::<&str>).is_err() {
                    let _ = app.opener().reveal_item_in_dir(&path);
                }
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
    fn each_kind_of_file_is_shown_where_it_helps() {
        assert_eq!(shown(Path::new("receipt-12.pdf")), Shown::InDovetally);
        assert_eq!(shown(Path::new("Report.XLSX")), Shown::InItsApp);
        for other in ["dovetally-backup.json", "setup.exe", "pdf"] {
            assert_eq!(shown(Path::new(other)), Shown::InItsFolder);
        }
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
