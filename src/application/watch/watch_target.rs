use std::path::{Path, PathBuf};

use super::{AppError, FileStore};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WatchTargetKind {
    Directory,
    File,
}

#[derive(Debug, Clone)]
pub struct WatchTarget {
    pub path: PathBuf,
    pub kind: WatchTargetKind,
}

impl WatchTarget {
    pub fn from_existing_path<S: FileStore>(
        path: PathBuf,
        file_store: &S,
    ) -> Result<Self, AppError> {
        if file_store.is_dir(&path) {
            return Ok(Self {
                path,
                kind: WatchTargetKind::Directory,
            });
        }
        if file_store.is_file(&path) {
            return Ok(Self {
                path,
                kind: WatchTargetKind::File,
            });
        }
        Err(AppError::InvalidWatchTarget(path))
    }

    pub fn base_name(&self) -> String {
        self.path
            .file_name()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "unknown".to_string())
    }

    pub fn root_dir(&self) -> &Path {
        match self.kind {
            WatchTargetKind::Directory => &self.path,
            WatchTargetKind::File => self.path.parent().unwrap_or_else(|| Path::new(".")),
        }
    }
}
