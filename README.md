# Dovetally for Windows

The Windows 10/11 window for [Dovetally](https://dovetally.com): a small
[Tauri 2](https://tauri.app) shell that opens https://dovetally.com/app/,
packaged as MSIX for the Microsoft Store. The app itself is not in this repo.

- `src-tauri/`: the window (which links stay in the app, `dovetally://` sign-in links)
- `packaging/msix/`: MSIX packaging and the install/start smoke test
- `.github/workflows/windows.yml`: builds x64 + arm64, packs, installs, screenshots
