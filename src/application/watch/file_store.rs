use std::{
    path::{Path, PathBuf},
    time::SystemTime,
};

use super::AppError;

pub trait FileStore {
    fn canonicalize(&self, path: &Path) -> Result<PathBuf, AppError>;
    fn exists(&self, path: &Path) -> bool;
    fn is_file(&self, path: &Path) -> bool;
    fn is_dir(&self, path: &Path) -> bool;
    fn create_dir_all(&self, path: &Path) -> Result<(), AppError>;
    fn modified(&self, path: &Path) -> Result<SystemTime, AppError>;
    fn copy(&self, from: &Path, to: &Path) -> Result<(), AppError>;
}
