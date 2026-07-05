use thiserror::Error;

#[allow(dead_code)]
#[derive(Error, Debug)]
pub enum FiloError {
    #[error("Failed to access drive or directory: {0}")]
    Io(#[from] std::io::Error),

    #[error("Failed to create directory {path}: {source}")]
    CreateDir {
        path: String,
        source: std::io::Error,
    },

    #[error("Failed to move file from {from} to {to}: {source}")]
    MoveFile {
        from: String,
        to: String,
        source: std::io::Error,
    },

    #[error("No drive selected")]
    NoDriveSelected,

    #[error("Nothing to organize")]
    NothingToOrganize,
}

pub type Result<T> = std::result::Result<T, FiloError>;
