use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use crate::application::watch::{AppError, FileStore};

pub trait BackupService {
    fn backup_file<S: FileStore>(
        &self,
        file_store: &S,
        output_dir: &Path,
        src_path: &Path,
        relative_path: &Path,
    ) -> Result<PathBuf, AppError> {
        let dest_dir = relative_path
            .parent()
            .map(|parent| output_dir.join(parent))
            .unwrap_or_else(|| output_dir.to_path_buf());
        file_store.create_dir_all(&dest_dir)?;

        let modified_at = file_store
            .modified(src_path)
            .unwrap_or_else(|_| SystemTime::now());
        let suffix = self.timestamp_suffix(modified_at);

        let dest_file_name = self.suffixed_file_name(relative_path.file_name(), &suffix);
        let dest_path = dest_dir.join(dest_file_name);
        let dest_path = self.resolve_name_collision(file_store, dest_path);

        self.copy_with_retry(file_store, src_path, &dest_path)?;
        Ok(dest_path)
    }

    fn copy_with_retry<S: FileStore>(
        &self,
        file_store: &S,
        from: &Path,
        to: &Path,
    ) -> Result<(), AppError> {
        let mut last_error: Option<AppError> = None;
        for wait in [
            Duration::from_millis(10),
            Duration::from_millis(50),
            Duration::from_millis(200),
        ] {
            match file_store.copy(from, to) {
                Ok(()) => return Ok(()),
                Err(err) => {
                    last_error = Some(err);
                    thread::sleep(wait);
                }
            }
        }
        Err(last_error.unwrap_or(AppError::CopyFailed))
    }

    fn resolve_name_collision<S: FileStore>(&self, file_store: &S, mut path: PathBuf) -> PathBuf {
        if !file_store.exists(&path) {
            return path;
        }

        let original_file_name = match path.file_name().map(|s| s.to_string_lossy().to_string()) {
            Some(name) => name,
            None => return path,
        };

        let (stem, ext) = match original_file_name.rsplit_once('.') {
            Some((stem, ext)) if !stem.is_empty() && !ext.is_empty() => {
                (stem.to_string(), Some(ext.to_string()))
            }
            _ => (original_file_name, None),
        };

        let now_suffix = self.timestamp_suffix(SystemTime::now());
        let first_candidate = match &ext {
            Some(ext) => format!("{stem}_{now_suffix}.{ext}"),
            None => format!("{stem}_{now_suffix}"),
        };
        path.set_file_name(first_candidate);
        if !file_store.exists(&path) {
            return path;
        }

        for i in 1_u32.. {
            let candidate_name = match &ext {
                Some(ext) => format!("{stem}_{now_suffix}_{i}.{ext}"),
                None => format!("{stem}_{now_suffix}_{i}"),
            };
            path.set_file_name(candidate_name);
            if !file_store.exists(&path) {
                return path;
            }
        }

        path
    }

    fn suffixed_file_name(&self, original: Option<&OsStr>, suffix: &str) -> String {
        let Some(original) = original else {
            return format!("unknown_{suffix}");
        };
        let original = original.to_string_lossy();

        let (stem, ext) = match original.rsplit_once('.') {
            Some((stem, ext)) if !stem.is_empty() && !ext.is_empty() => (stem, Some(ext)),
            _ => (original.as_ref(), None),
        };

        match ext {
            Some(ext) => format!("{stem}_{suffix}.{ext}"),
            None => format!("{stem}_{suffix}"),
        }
    }

    fn timestamp_suffix(&self, time: SystemTime) -> String {
        let duration = time.duration_since(UNIX_EPOCH).unwrap_or(Duration::ZERO);
        format!("{}_{:09}", duration.as_secs(), duration.subsec_nanos())
    }
}

#[derive(Debug, Default)]
pub struct DefaultBackupService;

impl DefaultBackupService {
    pub fn new() -> Self {
        Self
    }
}

impl BackupService for DefaultBackupService {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::StdFileStore;
    use std::{
        fs,
        path::{Path, PathBuf},
        time::{SystemTime, UNIX_EPOCH},
    };

    struct TempDir {
        path: PathBuf,
    }

    impl TempDir {
        fn new(prefix: &str) -> Self {
            let mut path = std::env::temp_dir();
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            path.push(format!("{prefix}_{}_{}", std::process::id(), nanos));
            fs::create_dir_all(&path).unwrap();
            Self { path }
        }

        fn path(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    #[derive(Debug, Default)]
    struct FixedSuffixBackup;

    impl BackupService for FixedSuffixBackup {
        fn timestamp_suffix(&self, _time: SystemTime) -> String {
            "T".to_string()
        }
    }

    #[test]
    fn backs_up_with_suffix_and_preserves_contents() {
        let tmp = TempDir::new("stk_backup_service");
        let store = StdFileStore::new();
        let backup = FixedSuffixBackup::default();

        let src_path = tmp.path().join("a.txt");
        fs::write(&src_path, "hello").unwrap();

        let output_dir = tmp.path().join("out");
        let dest = backup
            .backup_file(&store, &output_dir, &src_path, Path::new("a.txt"))
            .unwrap();

        assert!(dest.ends_with("a_T.txt"));
        assert_eq!(fs::read_to_string(dest).unwrap(), "hello");
    }

    #[test]
    fn avoids_overwrite_on_collision() {
        let tmp = TempDir::new("stk_backup_service_collision");
        let store = StdFileStore::new();
        let backup = FixedSuffixBackup::default();

        let src_path = tmp.path().join("a.txt");
        fs::write(&src_path, "hello").unwrap();

        let output_dir = tmp.path().join("out");
        fs::create_dir_all(&output_dir).unwrap();
        fs::write(output_dir.join("a_T.txt"), "old").unwrap();

        let dest = backup
            .backup_file(&store, &output_dir, &src_path, Path::new("a.txt"))
            .unwrap();

        assert_ne!(dest, output_dir.join("a_T.txt"));
        assert_eq!(
            fs::read_to_string(output_dir.join("a_T.txt")).unwrap(),
            "old"
        );
        assert_eq!(fs::read_to_string(dest).unwrap(), "hello");
    }
}
