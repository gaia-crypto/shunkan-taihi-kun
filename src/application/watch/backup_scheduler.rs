use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    time::{Duration, Instant, SystemTime},
};

use crate::application::watch::{AppError, BackupService, FileStore};

#[derive(Debug, Clone)]
struct PendingBackup {
    relative_path: PathBuf,
    last_event_at: Instant,
}

#[derive(Debug)]
pub struct BackupScheduler {
    debounce: Duration,
    pending: HashMap<PathBuf, PendingBackup>,
    last_backed_up_modified: HashMap<PathBuf, SystemTime>,
}

impl BackupScheduler {
    pub fn new(debounce: Duration) -> Self {
        Self {
            debounce,
            pending: HashMap::new(),
            last_backed_up_modified: HashMap::new(),
        }
    }

    pub fn poll_interval(&self) -> Duration {
        self.debounce.min(Duration::from_millis(100))
    }

    pub fn record_event(&mut self, src_path: PathBuf, relative_path: PathBuf) {
        self.pending.insert(
            src_path,
            PendingBackup {
                relative_path,
                last_event_at: Instant::now(),
            },
        );
    }

    pub fn flush_due<S, B, F>(
        &mut self,
        store: &S,
        backup: &B,
        output_dir: &Path,
        on_backup: &mut F,
    ) -> Result<(), AppError>
    where
        S: FileStore,
        B: BackupService,
        F: FnMut(&Path, &Path),
    {
        let now = Instant::now();
        let mut due = Vec::new();

        for (src_path, pending) in &self.pending {
            if now.duration_since(pending.last_event_at) >= self.debounce {
                due.push(src_path.clone());
            }
        }

        for src_path in due {
            let Some(pending) = self.pending.remove(&src_path) else {
                continue;
            };

            if !store.is_file(&src_path) {
                continue;
            }

            let modified = match store.modified(&src_path) {
                Ok(t) => t,
                Err(_) => {
                    self.pending.insert(
                        src_path,
                        PendingBackup {
                            relative_path: pending.relative_path,
                            last_event_at: now,
                        },
                    );
                    continue;
                }
            };

            if self
                .last_backed_up_modified
                .get(&src_path)
                .is_some_and(|last| *last == modified)
            {
                continue;
            }

            let dest_path =
                backup.backup_file(store, output_dir, &src_path, &pending.relative_path)?;
            self.last_backed_up_modified
                .insert(src_path.clone(), modified);
            on_backup(&src_path, &dest_path);
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::watch::{AppError, BackupService, FileStore};
    use std::{
        path::{Path, PathBuf},
        sync::{Arc, Mutex},
        time::UNIX_EPOCH,
    };

    #[derive(Clone)]
    struct FixedStore {
        modified: SystemTime,
    }

    impl FileStore for FixedStore {
        fn canonicalize(&self, path: &Path) -> Result<PathBuf, AppError> {
            Ok(path.to_path_buf())
        }

        fn exists(&self, _path: &Path) -> bool {
            true
        }

        fn is_file(&self, _path: &Path) -> bool {
            true
        }

        fn is_dir(&self, _path: &Path) -> bool {
            false
        }

        fn create_dir_all(&self, _path: &Path) -> Result<(), AppError> {
            Ok(())
        }

        fn modified(&self, _path: &Path) -> Result<SystemTime, AppError> {
            Ok(self.modified)
        }

        fn copy(&self, _from: &Path, _to: &Path) -> Result<(), AppError> {
            Ok(())
        }
    }

    #[derive(Default, Clone)]
    struct CountingBackup {
        calls: Arc<Mutex<usize>>,
    }

    impl CountingBackup {
        fn calls(&self) -> usize {
            *self.calls.lock().unwrap()
        }
    }

    impl BackupService for CountingBackup {
        fn backup_file<S: FileStore>(
            &self,
            _file_store: &S,
            output_dir: &Path,
            _src_path: &Path,
            relative_path: &Path,
        ) -> Result<PathBuf, AppError> {
            *self.calls.lock().unwrap() += 1;
            Ok(output_dir.join(relative_path))
        }
    }

    #[test]
    fn does_not_flush_before_debounce() {
        let store = FixedStore {
            modified: UNIX_EPOCH,
        };
        let backup = CountingBackup::default();
        let mut scheduler = BackupScheduler::new(Duration::from_secs(10));

        scheduler.record_event(PathBuf::from("a.txt"), PathBuf::from("a.txt"));
        scheduler
            .flush_due(&store, &backup, Path::new("/out"), &mut |_s, _d| {})
            .unwrap();

        assert_eq!(backup.calls(), 0);
    }

    #[test]
    fn deduplicates_by_modified_time() {
        let store = FixedStore {
            modified: UNIX_EPOCH,
        };
        let backup = CountingBackup::default();
        let mut scheduler = BackupScheduler::new(Duration::from_millis(0));

        scheduler.record_event(PathBuf::from("a.txt"), PathBuf::from("a.txt"));
        scheduler
            .flush_due(&store, &backup, Path::new("/out"), &mut |_s, _d| {})
            .unwrap();
        assert_eq!(backup.calls(), 1);

        scheduler.record_event(PathBuf::from("a.txt"), PathBuf::from("a.txt"));
        scheduler
            .flush_due(&store, &backup, Path::new("/out"), &mut |_s, _d| {})
            .unwrap();
        assert_eq!(backup.calls(), 1);
    }
}
