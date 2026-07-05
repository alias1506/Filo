pub mod errors;
pub mod file_types;
pub mod mover;
pub mod organizer;
pub mod scanner;
pub mod utils;

use organizer::OrganizeSummary;
use scanner::{ScanResults, ScannedFile};

#[tauri::command]
fn get_drives() -> Vec<utils::DriveInfo> {
    utils::get_available_drives()
}

#[tauri::command]
async fn start_scan(app: tauri::AppHandle, drive_path: String) -> Result<ScanResults, String> {
    tauri::async_runtime::spawn_blocking(move || scanner::run_scan(app, drive_path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn start_organize(
    app: tauri::AppHandle,
    drive_path: String,
    files: Vec<ScannedFile>,
) -> Result<OrganizeSummary, String> {
    tauri::async_runtime::spawn_blocking(move || organizer::run_organize(app, drive_path, files))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .invoke_handler(tauri::generate_handler![
            get_drives,
            start_scan,
            start_organize
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
