use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FileCategory {
    Images,
    Videos,
    Documents,
    Music,
    Archives,
    Code,
    Apps,
    Others,
}

impl FileCategory {
    pub const ALL: [FileCategory; 8] = [
        FileCategory::Images,
        FileCategory::Videos,
        FileCategory::Documents,
        FileCategory::Music,
        FileCategory::Archives,
        FileCategory::Code,
        FileCategory::Apps,
        FileCategory::Others,
    ];

    /// Returns the exact folder name to be created or reused in the drive root.
    pub fn folder_name(&self) -> &'static str {
        match self {
            FileCategory::Images => "Images",
            FileCategory::Videos => "Videos",
            FileCategory::Documents => "Documents",
            FileCategory::Music => "Music",
            FileCategory::Archives => "Archives",
            FileCategory::Code => "Code",
            FileCategory::Apps => "Apps",
            FileCategory::Others => "Others",
        }
    }

    /// Returns the human-readable display name for UI lists.
    pub fn display_name(&self) -> &'static str {
        self.folder_name()
    }
}

/// Categorizes a file based on its file extension (case-insensitive).
pub fn categorize_file(path: &Path) -> FileCategory {
    let ext = match path.extension().and_then(|e| e.to_str()) {
        Some(e) => e.to_lowercase(),
        None => return FileCategory::Others,
    };

    match ext.as_str() {
        // Images
        "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "svg" | "ico" | "tiff" => {
            FileCategory::Images
        }
        // Videos
        "mp4" | "mkv" | "avi" | "mov" | "wmv" | "webm" | "flv" => FileCategory::Videos,
        // Documents
        "pdf" | "doc" | "docx" | "ppt" | "pptx" | "xls" | "xlsx" | "txt" | "rtf" | "csv" => {
            FileCategory::Documents
        }
        // Music
        "mp3" | "wav" | "aac" | "ogg" | "flac" | "m4a" => FileCategory::Music,
        // Archives
        "zip" | "rar" | "7z" | "tar" | "gz" | "iso" => FileCategory::Archives,
        // Code
        "rs" | "py" | "js" | "ts" | "jsx" | "tsx" | "html" | "css" | "json" | "xml" | "cpp"
        | "c" | "java" | "kt" | "go" | "php" => FileCategory::Code,
        // Apps & Packages
        "apk" | "aab" | "xapk" | "ipa" | "exe" | "msi" | "msix" | "dmg" | "pkg" | "deb" | "rpm" | "appimage" => {
            FileCategory::Apps
        }
        // Others
        _ => FileCategory::Others,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_categorize_images() {
        assert_eq!(categorize_file(&PathBuf::from("photo.jpg")), FileCategory::Images);
        assert_eq!(categorize_file(&PathBuf::from("image.PNG")), FileCategory::Images);
        assert_eq!(categorize_file(&PathBuf::from("icon.ico")), FileCategory::Images);
    }

    #[test]
    fn test_categorize_videos() {
        assert_eq!(categorize_file(&PathBuf::from("movie.mp4")), FileCategory::Videos);
        assert_eq!(categorize_file(&PathBuf::from("clip.MKV")), FileCategory::Videos);
    }

    #[test]
    fn test_categorize_documents() {
        assert_eq!(categorize_file(&PathBuf::from("report.pdf")), FileCategory::Documents);
        assert_eq!(categorize_file(&PathBuf::from("sheet.XLSX")), FileCategory::Documents);
    }

    #[test]
    fn test_categorize_code() {
        assert_eq!(categorize_file(&PathBuf::from("main.rs")), FileCategory::Code);
        assert_eq!(categorize_file(&PathBuf::from("script.py")), FileCategory::Code);
        assert_eq!(categorize_file(&PathBuf::from("index.TSX")), FileCategory::Code);
    }

    #[test]
    fn test_categorize_apps() {
        assert_eq!(categorize_file(&PathBuf::from("app.apk")), FileCategory::Apps);
        assert_eq!(categorize_file(&PathBuf::from("setup.exe")), FileCategory::Apps);
        assert_eq!(categorize_file(&PathBuf::from("bundle.aab")), FileCategory::Apps);
    }

    #[test]
    fn test_categorize_others() {
        assert_eq!(categorize_file(&PathBuf::from("unknown.xyz")), FileCategory::Others);
        assert_eq!(categorize_file(&PathBuf::from("noextension")), FileCategory::Others);
    }
}
