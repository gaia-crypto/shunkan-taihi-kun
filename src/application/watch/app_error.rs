use std::path::PathBuf;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error("watch target must exist (file or directory): {0}")]
    WatchTargetMustExist(PathBuf),

    #[error("watch target is neither a file nor a directory: {0}")]
    InvalidWatchTarget(PathBuf),

    #[error("file has no parent dir: {0}")]
    FileHasNoParentDir(PathBuf),

    #[error("watcher error: {0}")]
    Watcher(String),

    #[error("watcher channel closed")]
    WatcherChannelClosed,

    #[error("copy failed")]
    CopyFailed,
}
