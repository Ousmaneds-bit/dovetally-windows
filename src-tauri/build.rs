fn main() {
    // Only commands named here can be allowed to the web app (capabilities/default.json).
    let commands = tauri_build::AppManifest::new().commands(&["show_toast"]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(commands)).expect("tauri build script failed");
}
