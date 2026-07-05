use crate::file_types::{categorize_file, FileCategory};
use crate::utils::is_hidden_or_system;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use tauri::Emitter;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScannedFile {
    pub path: PathBuf,
    pub category: FileCategory,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanResults {
    pub target_dir: String,
    pub total_files: usize,
    pub counts: HashMap<FileCategory, usize>,
    pub files: Vec<ScannedFile>,
}

#[derive(Clone, Serialize)]
struct ScanProgressPayload {
    scanned_count: usize,
}

/// Scans the root directory of the selected drive.
/// Emits `scan-progress` events to the Tauri frontend.
pub fn run_scan(app: tauri::AppHandle, drive_path: String) -> Result<ScanResults, String> {
    let resolved_path = crate::utils::resolve_target_dir(&drive_path);
    let path = resolved_path.as_path();
    if !path.exists() || !path.is_dir() {
        return Err(format!("Target path does not exist or is not a directory: {}", path.display()));
    }

    let mut files = Vec::new();
    let mut counts = HashMap::new();
    for &cat in &FileCategory::ALL {
        counts.insert(cat, 0);
    }

    let entries = match fs::read_dir(path) {
        Ok(e) => e,
        Err(e) => return Err(format!("Failed to read drive root: {}", e)),
    };

    let mut scanned_count = 0;
    for entry_res in entries {
        if let Ok(entry) = entry_res {
            let entry_path = entry.path();

            // Rule 1: Never reorganize files already inside folders. Ignore all directories!
            if entry_path.is_dir() {
                continue;
            }

            // Rule 2: Ignore hidden, temporary, and system files.
            if is_hidden_or_system(&entry_path) {
                continue;
            }

            let category = categorize_file(&entry_path);
            *counts.entry(category).or_insert(0) += 1;
            files.push(ScannedFile {
                path: entry_path,
                category,
            });

            scanned_count += 1;
            if scanned_count % 5 == 0 {
                let _ = app.emit("scan-progress", ScanProgressPayload { scanned_count });
            }
        }
    }

    let _ = app.emit("scan-progress", ScanProgressPayload { scanned_count });

    Ok(ScanResults {
        target_dir: resolved_path.to_string_lossy().to_string(),
        total_files: scanned_count,
        counts,
        files,
    })
}
