use std::path::{Path, PathBuf};
use std::ffi::OsStr;
use crate::file_types::FileCategory;
use crate::errors::{FiloError, Result};

/// Given a destination directory and a desired filename, generates a unique file path.
/// If the file already exists, appends (1), (2), (3), etc. before the extension.
pub fn get_unique_destination(dest_dir: &Path, file_name: &OsStr) -> PathBuf {
    let initial_path = dest_dir.join(file_name);
    if !initial_path.exists() {
        return initial_path;
    }

    let path_ref = Path::new(file_name);
    let stem = path_ref
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("file");
    let ext = path_ref
        .extension()
        .and_then(|e| e.to_str());

    let mut counter = 1;
    loop {
        let new_name = match ext {
            Some(e) => format!("{} ({}).{}", stem, counter, e),
            None => format!("{} ({})", stem, counter),
        };
        let candidate = dest_dir.join(new_name);
        if !candidate.exists() {
            return candidate;
        }
        counter += 1;
    }
}

/// Moves a root-level file into the appropriate category folder within the same drive root.
/// Reuses existing folder if present, creates it otherwise.
/// Automatically renames collisions without overwriting.
pub fn move_file_to_category(
    drive_root: &Path,
    source_file: &Path,
    category: FileCategory,
) -> Result<PathBuf> {
    let dest_dir = drive_root.join(category.folder_name());

    // Create category folder if it does not already exist. Reuses if existing.
    if !dest_dir.exists() {
        std::fs::create_dir_all(&dest_dir).map_err(|e| FiloError::CreateDir {
            path: dest_dir.display().to_string(),
            source: e,
        })?;
    }

    let file_name = source_file
        .file_name()
        .ok_or_else(|| FiloError::MoveFile {
            from: source_file.display().to_string(),
            to: dest_dir.display().to_string(),
            source: std::io::Error::new(std::io::ErrorKind::InvalidInput, "Missing file name"),
        })?;

    let dest_path = get_unique_destination(&dest_dir, file_name);

    // Try rename first (fast atomic move within the same filesystem/drive)
    if let Err(_err) = std::fs::rename(source_file, &dest_path) {
        // Fallback to copy + remove if rename fails
        if let Err(copy_err) = std::fs::copy(source_file, &dest_path) {
            return Err(FiloError::MoveFile {
                from: source_file.display().to_string(),
                to: dest_path.display().to_string(),
                source: copy_err,
            });
        }
        if let Err(remove_err) = std::fs::remove_file(source_file) {
            // If we copied but couldn't remove original, try to clean up the copy so we don't duplicate
            let _ = std::fs::remove_file(&dest_path);
            return Err(FiloError::MoveFile {
                from: source_file.display().to_string(),
                to: dest_path.display().to_string(),
                source: remove_err,
            });
        }
    }

    Ok(dest_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use tempfile::tempdir;

    #[test]
    fn test_unique_destination_no_collision() {
        let dir = tempdir().unwrap();
        let dest = get_unique_destination(dir.path(), OsStr::new("photo.jpg"));
        assert_eq!(dest, dir.path().join("photo.jpg"));
    }

    #[test]
    fn test_unique_destination_with_collision() {
        let dir = tempdir().unwrap();
        let file1 = dir.path().join("photo.jpg");
        File::create(&file1).unwrap();

        let dest = get_unique_destination(dir.path(), OsStr::new("photo.jpg"));
        assert_eq!(dest, dir.path().join("photo (1).jpg"));

        // Create (1) and test (2)
        File::create(&dest).unwrap();
        let dest2 = get_unique_destination(dir.path(), OsStr::new("photo.jpg"));
        assert_eq!(dest2, dir.path().join("photo (2).jpg"));
    }
}
