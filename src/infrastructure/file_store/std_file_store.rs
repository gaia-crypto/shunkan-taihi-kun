use std::{
    fs,
    path::{Path, PathBuf},
    time::SystemTime,
};

use crate::application::watch::{AppError, FileStore};

#[derive(Debug, Default)]
pub struct StdFileStore;

impl StdFileStore {
    pub fn new() -> Self {
        Self
    }
}

impl FileStore for StdFileStore {
    fn canonicalize(&self, path: &Path) -> Result<PathBuf, AppError> {
        Ok(fs::canonicalize(path)?)
    }

    fn exists(&self, path: &Path) -> bool {
        path.exists()
    }

    fn is_file(&self, path: &Path) -> bool {
        fs::metadata(path).is_ok_and(|m| m.is_file())
    }

    fn is_dir(&self, path: &Path) -> bool {
        fs::metadata(path).is_ok_and(|m| m.is_dir())
    }

    fn create_dir_all(&self, path: &Path) -> Result<(), AppError> {
        Ok(fs::create_dir_all(path)?)
    }

    fn modified(&self, path: &Path) -> Result<SystemTime, AppError> {
        Ok(fs::metadata(path)?.modified()?)
    }

    fn copy(&self, from: &Path, to: &Path) -> Result<(), AppError> {
        fs::copy(from, to)?;
        Ok(())
    }
}
