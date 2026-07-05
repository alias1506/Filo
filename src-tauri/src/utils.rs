use serde::{Deserialize, Serialize};
use std::path::Path;

#[cfg(windows)]
use std::os::windows::fs::MetadataExt;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DriveInfo {
    pub id: String,
    pub target_path: String,
    pub name: String,
    pub display: String,
}

#[cfg(windows)]
mod win_vol {
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "kernel32")]
    extern "system" {
        pub fn GetVolumeInformationW(
            lpRootPathName: *const u16,
            lpVolumeNameBuffer: *mut u16,
            nVolumeNameSize: u32,
            lpVolumeSerialNumber: *mut u32,
            lpMaximumComponentLength: *mut u32,
            lpFileSystemFlags: *mut u32,
            lpFileSystemNameBuffer: *mut u16,
            nFileSystemNameSize: u32,
        ) -> i32;

        pub fn GetDriveTypeW(lpRootPathName: *const u16) -> u32;
    }

    pub fn get_label(path: &str) -> String {
        let mut path_u16: Vec<u16> = OsStr::new(path).encode_wide().collect();
        if !path.ends_with('\\') {
            path_u16.push('\\' as u16);
        }
        path_u16.push(0);

        let mut buffer = [0u16; 256];
        unsafe {
            let res = GetVolumeInformationW(
                path_u16.as_ptr(),
                buffer.as_mut_ptr(),
                buffer.len() as u32,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                0,
            );
            if res != 0 {
                let len = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
                let label = String::from_utf16_lossy(&buffer[..len]);
                let trimmed = label.trim();
                if !trimmed.is_empty() {
                    return trimmed.to_string();
                }
            }
        }

        let drive_type = unsafe { GetDriveTypeW(path_u16.as_ptr()) };
        match drive_type {
            2 => "Removable Disk".to_string(), // DRIVE_REMOVABLE
            3 => "Local Disk".to_string(),     // DRIVE_FIXED
            4 => "Network Drive".to_string(),  // DRIVE_REMOTE
            5 => "CD Drive".to_string(),       // DRIVE_CDROM
            6 => "RAM Disk".to_string(),       // DRIVE_RAMDISK
            _ => "Local Disk".to_string(),     // Default fallback
        }
    }
}

/// Returns a list of available, accessible drives on the system with labels and target paths.
pub fn get_available_drives() -> Vec<DriveInfo> {
    let mut drives = Vec::new();

    #[cfg(windows)]
    {
        for letter in b'A'..=b'Z' {
            let drive_path = format!("{}:\\", letter as char);
            if std::fs::read_dir(&drive_path).is_ok() {
                let target = resolve_target_dir(&drive_path);
                let target_str = target.to_string_lossy().to_string();
                let name = win_vol::get_label(&drive_path);
                let display = format!("{} [{}]", name, target_str);

                drives.push(DriveInfo {
                    id: drive_path,
                    target_path: target_str,
                    name,
                    display,
                });
            }
        }
    }

    #[cfg(not(windows))]
    {
        if std::fs::read_dir("/").is_ok() {
            let target = resolve_target_dir("/");
            let target_str = target.to_string_lossy().to_string();
            let name = "Root Disk".to_string();
            let display = format!("{} [{}]", name, target_str);
            drives.push(DriveInfo {
                id: "/".to_string(),
                target_path: target_str,
                name,
                display,
            });
        }
        if let Ok(entries) = std::fs::read_dir("/Volumes") {
            for entry in entries.flatten() {
                if let Ok(path) = entry.path().into_os_string().into_string() {
                    let name = Path::new(&path).file_name().and_then(|n| n.to_str()).unwrap_or("Volume").to_string();
                    let display = format!("{} [{}]", name, path);
                    drives.push(DriveInfo {
                        id: path.clone(),
                        target_path: path.clone(),
                        name,
                        display,
                    });
                }
            }
        }
    }

    drives
}

/// Checks if a file or directory is a hidden or system file.
/// Checks file attributes on Windows as well as common reserved/hidden names.
pub fn is_hidden_or_system(path: &Path) -> bool {
    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
        if name.starts_with('.') {
            return true;
        }

        let name_lower = name.to_lowercase();
        let reserved_names = [
            "$recycle.bin",
            "system volume information",
            "pagefile.sys",
            "hiberfil.sys",
            "swapfile.sys",
            "dumpstack.log",
            "bootmgr",
            "bootnxt",
            "recovery",
            "config.msi",
            "ntldr",
            "thumbs.db",
            "desktop.ini",
        ];
        if reserved_names.contains(&name_lower.as_str()) {
            return true;
        }
    }

    #[cfg(windows)]
    {
        const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
        const FILE_ATTRIBUTE_SYSTEM: u32 = 0x4;
        const FILE_ATTRIBUTE_TEMPORARY: u32 = 0x100;

        if let Ok(metadata) = std::fs::symlink_metadata(path) {
            let attrs = metadata.file_attributes();
            if (attrs & (FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM | FILE_ATTRIBUTE_TEMPORARY)) != 0 {
                return true;
            }
        } else if path.exists() {
            return true;
        }
    }

    false
}

/// Resolves the target directory to scan or organize.
/// If the selected drive is the system installed drive (e.g. C:\ on Windows or / on macOS/Linux),
/// we automatically target the user's Downloads folder instead of the root directory.
pub fn resolve_target_dir(drive_path: &str) -> std::path::PathBuf {
    let trimmed = drive_path.trim_end_matches('\\').trim_end_matches('/');
    
    #[cfg(windows)]
    {
        let sys_drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".to_string());
        let sys_trimmed = sys_drive.trim_end_matches('\\').trim_end_matches('/');
        if trimmed.eq_ignore_ascii_case(sys_trimmed) || trimmed.eq_ignore_ascii_case("C:") || trimmed.is_empty() {
            if let Ok(user_profile) = std::env::var("USERPROFILE") {
                let downloads = std::path::PathBuf::from(user_profile).join("Downloads");
                if downloads.exists() && downloads.is_dir() {
                    return downloads;
                }
            }
        }
    }

    #[cfg(not(windows))]
    {
        if trimmed.is_empty() || trimmed == "/" {
            if let Ok(home) = std::env::var("HOME") {
                let downloads = std::path::PathBuf::from(home).join("Downloads");
                if downloads.exists() && downloads.is_dir() {
                    return downloads;
                }
            }
        }
    }

    std::path::PathBuf::from(drive_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn test_hidden_file_names() {
        assert!(is_hidden_or_system(&PathBuf::from("D:\\.gitignore")));
        assert!(is_hidden_or_system(&PathBuf::from("D:\\$RECYCLE.BIN")));
        assert!(is_hidden_or_system(&PathBuf::from("D:\\pagefile.sys")));
        assert!(is_hidden_or_system(&PathBuf::from("D:\\desktop.ini")));
        assert!(!is_hidden_or_system(&PathBuf::from("D:\\photo.jpg")));
        assert!(!is_hidden_or_system(&PathBuf::from("D:\\report.pdf")));
    }
}
