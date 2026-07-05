use crate::mover::move_file_to_category;
use crate::scanner::ScannedFile;
use serde::{Deserialize, Serialize};
use tauri::Emitter;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrganizeSummary {
    pub moved_count: usize,
    pub skipped_count: usize,
    pub total_files: usize,
}

#[derive(Clone, Serialize)]
struct OrganizeProgressPayload {
    moved: usize,
    skipped: usize,
    total: usize,
    current_file: String,
}

/// Moves loose files into category folders and reports real-time progress to Tauri frontend.
pub fn run_organize(
    app: tauri::AppHandle,
    drive_path: String,
    files: Vec<ScannedFile>,
) -> Result<OrganizeSummary, String> {
    let resolved_root = crate::utils::resolve_target_dir(&drive_path);
    let root = resolved_root.as_path();
    if !root.exists() || !root.is_dir() {
        return Err(format!("Target path does not exist or is not a directory: {}", resolved_root.display()));
    }

    let total = files.len();
    let mut moved_count = 0;
    let mut skipped_count = 0;

    for file_item in files {
        let file_name_str = file_item
            .path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        match move_file_to_category(root, &file_item.path, file_item.category) {
            Ok(_) => moved_count += 1,
            Err(e) => {
                eprintln!("Failed to move file {}: {}", file_name_str, e);
                skipped_count += 1;
            }
        }

        let _ = app.emit(
            "organize-progress",
            OrganizeProgressPayload {
                moved: moved_count,
                skipped: skipped_count,
                total,
                current_file: file_name_str,
            },
        );
    }

    Ok(OrganizeSummary {
        moved_count,
        skipped_count,
        total_files: total,
    })
}
