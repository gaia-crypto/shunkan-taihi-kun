use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::mpsc::RecvTimeoutError,
    time::{Duration, Instant, SystemTime},
};

use super::{
    AppError, BackupService, FileEvent, FileStore, FileWatcher, WatchTarget, WatchTargetKind,
};

#[derive(Debug, Clone)]
struct PendingBackup {
    relative_path: PathBuf,
    last_event_at: Instant,
}

pub struct WatchUseCase<W, S, B>
where
    W: FileWatcher,
    S: FileStore,
    B: BackupService,
{
    watcher: W,
    store: S,
    backup: B,
    debounce: Duration,
    pending: HashMap<PathBuf, PendingBackup>,
    last_backed_up_modified: HashMap<PathBuf, SystemTime>,
}

impl<W, S, B> WatchUseCase<W, S, B>
where
    W: FileWatcher,
    S: FileStore,
    B: BackupService,
{
    pub fn new(watcher: W, store: S, backup: B) -> Self {
        Self {
            watcher,
            store,
            backup,
            debounce: Duration::from_millis(250),
            pending: HashMap::new(),
            last_backed_up_modified: HashMap::new(),
        }
    }

    pub fn run<F>(
        &mut self,
        target: WatchTarget,
        output_dir: PathBuf,
        mut on_backup: F,
    ) -> Result<(), AppError>
    where
        F: FnMut(&Path, &Path),
    {
        self.store.create_dir_all(&output_dir)?;
        let output_dir = self.store.canonicalize(&output_dir)?;

        let receiver = self.watcher.start(&target)?;
        let poll_interval = self.debounce.min(Duration::from_millis(100));

        loop {
            match receiver.recv_timeout(poll_interval) {
                Ok(event) => self.on_event(&target, &output_dir, event),
                Err(RecvTimeoutError::Timeout) => Ok(()),
                Err(RecvTimeoutError::Disconnected) => Err(AppError::WatcherChannelClosed),
            }?;

            self.flush_pending(&output_dir, &mut on_backup)?;
        }
    }

    fn on_event(
        &mut self,
        target: &WatchTarget,
        output_dir: &Path,
        event: FileEvent,
    ) -> Result<(), AppError> {
        if event.path.starts_with(output_dir) {
            return Ok(());
        }

        let (src_path, relative_path) = match target.kind {
            WatchTargetKind::Directory => {
                let src_path = event.path;
                let relative_path = match src_path.strip_prefix(&target.path) {
                    Ok(rel) => rel.to_path_buf(),
                    Err(_) => return Ok(()),
                };
                (src_path, relative_path)
            }
            WatchTargetKind::File => {
                if event.path != target.path {
                    return Ok(());
                }
                let relative_path = match target.path.file_name() {
                    Some(name) => PathBuf::from(name),
                    None => return Ok(()),
                };
                (target.path.clone(), relative_path)
            }
        };

        if self.is_temporary_path(&relative_path) {
            return Ok(());
        }

        self.pending.insert(
            src_path,
            PendingBackup {
                relative_path,
                last_event_at: Instant::now(),
            },
        );
        Ok(())
    }

    fn flush_pending<F>(&mut self, output_dir: &Path, on_backup: &mut F) -> Result<(), AppError>
    where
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

            if !self.store.is_file(&src_path) {
                continue;
            }

            let modified = match self.store.modified(&src_path) {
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

            let dest_path = self.backup.backup_file(
                &self.store,
                output_dir,
                &src_path,
                &pending.relative_path,
            )?;
            self.last_backed_up_modified
                .insert(src_path.clone(), modified);
            on_backup(&src_path, &dest_path);
        }

        Ok(())
    }

    fn is_temporary_path(&self, relative_path: &Path) -> bool {
        let Some(name) = relative_path.file_name().and_then(|s| s.to_str()) else {
            return false;
        };

        if name == ".DS_Store" || name == "4913" {
            return true;
        }

        if name.starts_with("~$") || name.starts_with(".~") || name.starts_with(".#") {
            return true;
        }

        if name.starts_with(".goutputstream-") {
            return true;
        }

        if name.ends_with('~') {
            return true;
        }

        if name.starts_with('#') && name.ends_with('#') && name.len() >= 2 {
            return true;
        }

        let ext = relative_path
            .extension()
            .and_then(|s| s.to_str())
            .unwrap_or("");
        matches!(
            ext,
            "swp" | "swo" | "swx" | "tmp" | "temp" | "bak" | "part" | "crdownload"
        )
    }
}
